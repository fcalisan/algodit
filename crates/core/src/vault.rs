//! Kasanın şifrelemesi ve kayıtları. Veritabanını ve ekranı bilmez.
//!
//! Kayıtları rastgele bir kasa anahtarı kapatır. O anahtar da iki kez kapatılıp
//! saklanır: ana parolayla ve kurtarma koduyla. Böylece parola değişince
//! kayıtlar yeniden şifrelenmez.

mod record;

use std::time::{Duration, SystemTime};

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, Generate, Key, KeyInit, Payload},
};
use unicode_normalization::UnicodeNormalization as _;
use zeroize::Zeroizing;

pub use record::{Line, Record, Template, Text, new_id};

pub const SHORTEST_PASSWORD: usize = 10;
/// Kasaya bu kadar süre dokunulmazsa kilitlenir.
pub const LOCK_AFTER: Duration = Duration::from_secs(5 * 60);
/// Kasadan kopyalanan yazı bu kadar sonra panodan silinir.
pub const CLEAR_AFTER: Duration = Duration::from_secs(30);

/// Kasa anahtarının kendisi bu numarayla kapatılır; kayıtların numarası sıfırdan büyüktür.
const KEY_ID: i64 = 0;
const NONCE: usize = 24;

/// Kurtarma kodunun harfleri: birbirine benzeyen I, L, O ve U yoktur.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const CODE_LENGTH: usize = 32;
const CODE_GROUP: usize = 4;

/// Bir parolayı denemenin bedeli. Kilitle birlikte saklanır, sonra yükseltilebilir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    pub memory_kib: u32,
    pub passes: u32,
}

impl Cost {
    /// 2026'da bir Mac'te yarım saniyeye yakın sürer.
    pub const CURRENT: Self = Self {
        memory_kib: 256 * 1024,
        passes: 3,
    };
}

/// `since` anından beri `limit` kadar geçti mi? Uyku da sayılsın diye duvar saati
/// kullanılır. Saat geri alındıysa aradaki fark geçmiş sayılır: yoksa kasa, saat
/// yeniden yetişene kadar açık kalırdı.
pub fn is_over(since: SystemTime, limit: Duration, now: SystemTime) -> bool {
    let passed = now
        .duration_since(since)
        .unwrap_or_else(|error| error.duration());
    passed >= limit
}

/// Kilidi açan yazı: ana parola ya da kurtarma kodu.
#[derive(Clone)]
pub struct Secret(Zeroizing<String>);

impl Secret {
    /// Aynı görünen iki `ş` aynı parola sayılır.
    pub fn password(text: &str) -> Self {
        Self(Zeroizing::new(text.nfc().collect()))
    }

    /// Boşluk, tire, büyük küçük harf ve benzeyen harfler ayrılmaz. Kod eksikse
    /// ya da içinde olmayan bir harf varsa boştur.
    pub fn code(text: &str) -> Option<Self> {
        let mut code = Zeroizing::new(String::with_capacity(CODE_LENGTH));
        for letter in text.chars() {
            let letter = match letter.to_ascii_uppercase() {
                '-' | '–' | '—' => continue,
                space if space.is_whitespace() => continue,
                'O' => '0',
                'I' | 'İ' | 'ı' | 'L' => '1',
                other => other,
            };
            if code.len() == CODE_LENGTH || !LETTERS.contains(&u8::try_from(letter).ok()?) {
                return None;
            }
            code.push(letter);
        }
        (code.len() == CODE_LENGTH).then_some(Self(code))
    }
}

/// Kasayı sıfırlamadan önce yazdırılan sözcük.
pub const RESET_WORD: &str = "sıfırla";

/// Onay sözcüğü mü? Büyük küçük harf ve `ı` ile `i` ayrılmaz.
pub fn confirms_reset(text: &str) -> bool {
    let plain = |text: &str| text.trim().to_lowercase().replace('ı', "i");
    plain(text) == plain(RESET_WORD)
}

/// Ekranda gösterilen kurtarma kodu. Bırakılınca bellekten silinir.
pub type Code = Zeroizing<String>;

/// Yeni kurtarma kodu, dörtlü gruplar hâlinde.
pub fn new_code() -> Code {
    let bytes = Zeroizing::new(<[u8; CODE_LENGTH]>::generate());
    // Bir baytın son beş biti bir harf seçer.
    let letters: Zeroizing<Vec<char>> = Zeroizing::new(
        bytes
            .iter()
            .map(|byte| char::from(LETTERS[usize::from(byte % 32)]))
            .collect(),
    );
    let mut code = Zeroizing::new(String::with_capacity(CODE_LENGTH * 2));
    for (index, letter) in letters.iter().enumerate() {
        if index > 0 && index % CODE_GROUP == 0 {
            code.push('-');
        }
        code.push(*letter);
    }
    code
}

/// Kayıtları açıp kapatan anahtar. Bırakılınca bellekten silinir.
#[derive(Clone)]
pub struct VaultKey(Zeroizing<[u8; 32]>);

impl VaultKey {
    pub fn generate() -> Self {
        Self(Zeroizing::new(<[u8; 32]>::generate()))
    }

    /// Yazıyı kapatır. Sonuç yalnızca aynı `id` ile açılır; başka bir kaydın
    /// yerine konamaz.
    pub fn seal(&self, id: i64, plain: &[u8]) -> Vec<u8> {
        let nonce = XNonce::generate();
        let payload = Payload {
            msg: plain,
            aad: &id.to_be_bytes(),
        };
        let sealed = self
            .cipher()
            .encrypt(&nonce, payload)
            .expect("yalnızca 256 GB'den büyük yazıda olur");
        [nonce.as_slice(), &sealed].concat()
    }

    /// Anahtar yanlışsa, veri bozuksa ya da başka kayda aitse boştur.
    pub fn open(&self, id: i64, sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let (nonce, text) = sealed.split_first_chunk::<NONCE>()?;
        let payload = Payload {
            msg: text,
            aad: &id.to_be_bytes(),
        };
        let plain = self.cipher().decrypt(&XNonce::from(*nonce), payload);
        plain.ok().map(Zeroizing::new)
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&Key::<XChaCha20Poly1305>::from(*self.0))
    }
}

/// Bir parolanın ya da kodun açtığı kilit; içinde kasa anahtarı durur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lock {
    pub salt: Vec<u8>,
    pub cost: Cost,
    pub sealed_key: Vec<u8>,
}

impl Lock {
    /// Yavaştır, arka planda çağrılır.
    pub fn new(secret: &Secret, key: &VaultKey, cost: Cost) -> Self {
        let salt = <[u8; 16]>::generate();
        let own = derive(secret, &salt, cost).expect("program geçerli bedel kullanır");
        Self {
            salt: salt.to_vec(),
            cost,
            sealed_key: own.seal(KEY_ID, key.0.as_slice()),
        }
    }

    /// Yanlış parolada boştur. Yavaştır, arka planda çağrılır.
    pub fn open(&self, secret: &Secret) -> Option<VaultKey> {
        let own = derive(secret, &self.salt, self.cost)?;
        let plain = own.open(KEY_ID, &self.sealed_key)?;
        let key: [u8; 32] = plain.as_slice().try_into().ok()?;
        Some(VaultKey(Zeroizing::new(key)))
    }
}

/// Kasanın iki kilidi. İkisi de aynı anahtarı açar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locks {
    pub password: Lock,
    pub recovery: Lock,
}

fn derive(secret: &Secret, salt: &[u8], cost: Cost) -> Option<VaultKey> {
    let params = Params::new(cost.memory_kib, cost.passes, 1, Some(32)).ok()?;
    let mut key = VaultKey(Zeroizing::new([0; 32]));
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(secret.0.as_bytes(), salt, key.0.as_mut_slice())
        .ok()?;
    Some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHEAP: Cost = Cost {
        memory_kib: 64,
        passes: 1,
    };

    #[test]
    fn kapatilan_yazi_ayni_acilir() {
        let key = VaultKey::generate();
        let sealed = key.seal(7, "gizli ş".as_bytes());
        assert_eq!(
            key.open(7, &sealed).unwrap().as_slice(),
            "gizli ş".as_bytes()
        );
        // Aynı yazı her kapatışta başka görünür.
        assert_ne!(sealed, key.seal(7, "gizli ş".as_bytes()));
    }

    #[test]
    fn bozuk_ya_da_baska_kayda_ait_yazi_acilmaz() {
        let key = VaultKey::generate();
        let sealed = key.seal(7, b"gizli");
        assert!(key.open(8, &sealed).is_none());
        assert!(VaultKey::generate().open(7, &sealed).is_none());
        for index in 0..sealed.len() {
            let mut broken = sealed.clone();
            broken[index] ^= 1;
            assert!(key.open(7, &broken).is_none(), "{index}. bayt");
        }
        assert!(key.open(7, &sealed[..20]).is_none());
        assert!(key.open(7, &[]).is_none());
    }

    #[test]
    fn sure_dolunca_kilitlenir() {
        let now = SystemTime::now();
        let second = Duration::from_secs(1);
        assert!(!is_over(now, LOCK_AFTER, now));
        assert!(!is_over(now, LOCK_AFTER, now + LOCK_AFTER - second));
        assert!(is_over(now, LOCK_AFTER, now + LOCK_AFTER));
        // Saat biraz düzeltildiyse kilitlenmez, çok geri alındıysa kilitlenir.
        assert!(!is_over(now, LOCK_AFTER, now - second));
        assert!(is_over(now, LOCK_AFTER, now - LOCK_AFTER));
    }

    #[test]
    fn iki_kilit_ayni_anahtari_acar() {
        let key = VaultKey::generate();
        let code = new_code();
        let password = Lock::new(&Secret::password("uzun parola"), &key, CHEAP);
        let recovery = Lock::new(&Secret::code(&code).unwrap(), &key, CHEAP);
        assert_eq!(password.sealed_key.len(), 72);

        let sealed = key.seal(1, b"gizli");
        for (lock, secret) in [
            (&password, Secret::password("uzun parola")),
            (&recovery, Secret::code(&code).unwrap()),
        ] {
            let opened = lock.open(&secret).unwrap();
            assert_eq!(opened.open(1, &sealed).unwrap().as_slice(), b"gizli");
        }
        assert!(password.open(&Secret::password("Uzun parola")).is_none());
        assert!(recovery.open(&Secret::code(&new_code()).unwrap()).is_none());
    }

    #[test]
    fn iki_bicimde_yazilan_turkce_harf_ayni_paroladir() {
        let key = VaultKey::generate();
        let lock = Lock::new(&Secret::password("\u{15f}ifre"), &key, CHEAP);
        assert!(lock.open(&Secret::password("s\u{327}ifre")).is_some());
    }

    #[test]
    fn kod_farkli_yazimlarla_okunur() {
        let read = |text: &str| Secret::code(text).map(|code| code.0.to_string());
        let plain = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
        for text in [
            plain,
            "0123-4567-89AB-CDEF-GHJK-MNPQ-RSTV-WXYZ",
            " o1 23 4567 89ab cdef ghjk mnpq rstv wxyz ",
            "Oİ23–4567–89AB–CDEF–GHJK–MNPQ–RSTV–WXYZ",
            "0ı23456789abcdefghjkmnpqrstvwxyz",
            "0l23456789abcdefghjkmnpqrstvwxyz",
        ] {
            assert_eq!(read(text).as_deref(), Some(plain), "{text}");
        }
        assert_eq!(read(""), None);
        assert_eq!(read(&plain[1..]), None, "eksik");
        assert_eq!(read(&format!("{plain}0")), None, "fazla");
        assert_eq!(read(&plain.replace('5', "U")), None, "olmayan harf");
        assert_eq!(read(&plain.replace('5', "ş")), None, "Türkçe harf");
    }

    #[test]
    fn sifirlama_yalnizca_sozcukle_onaylanir() {
        for text in ["sıfırla", " Sıfırla ", "SIFIRLA", "sifirla"] {
            assert!(confirms_reset(text), "{text}");
        }
        for text in ["", " ", "sıfır", "sıfırlama", "evet"] {
            assert!(!confirms_reset(text), "{text}");
        }
    }

    #[test]
    fn yeni_kod_okunur_ve_her_seferinde_baskadir() {
        let code = new_code();
        assert_eq!(code.len(), 39);
        assert_eq!(code.split('-').count(), 8);
        assert!(Secret::code(&code).is_some());
        assert_ne!(*code, *new_code());
    }
}
