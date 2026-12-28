//! Kasadaki kayıt: başlık, satırlar ve not. Hepsi birlikte JSON olarak kapatılır.
//!
//! Kayıt ve parçaları bilerek `Debug` değildir: hata iletisine ya da günlüğe
//! yanlışlıkla yazılamaz.

use chacha20poly1305::aead::Generate as _;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization as _;
use zeroize::Zeroizing;

use super::VaultKey;

/// Bırakılınca ya da değişince eskisi bellekten silinen yazı.
pub type Text = Zeroizing<String>;

/// Yeni alan eklenince eski kayıtlar da okunsun diye eksik alan boş sayılır.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub title: Text,
    pub lines: Vec<Line>,
    /// Markdown.
    pub note: Text,
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Line {
    pub name: Text,
    pub value: Text,
    /// Ekranda noktalı durur ve süzmede aranmaz.
    pub secret: bool,
}

/// Yeni kaydın hazır satırları. Kayıtta saklanmaz.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Login,
    Person,
    Note,
}

impl Record {
    pub fn new(template: Template) -> Self {
        let lines: &[(&str, bool)] = match template {
            Template::Login => &[("Site", false), ("Kullanıcı adı", false), ("Parola", true)],
            Template::Person => &[("Telefon", false), ("E-posta", false), ("Adres", false)],
            Template::Note => &[],
        };
        let line = |(name, secret): &(&str, bool)| Line {
            name: Zeroizing::new((*name).to_owned()),
            value: Text::default(),
            secret: *secret,
        };
        Self {
            lines: lines.iter().map(line).collect(),
            ..Self::default()
        }
    }

    pub fn seal(&self, key: &VaultKey, id: i64) -> Vec<u8> {
        let json = serde_json::to_vec(self).map(Zeroizing::new);
        key.seal(id, &json.expect("yazı ve doğru/yanlış her zaman yazılır"))
    }

    /// Anahtar yanlışsa ya da veri bozuksa boştur.
    pub fn open(key: &VaultKey, id: i64, sealed: &[u8]) -> Option<Self> {
        serde_json::from_slice(&key.open(id, sealed)?).ok()
    }

    /// Listede başlığın yanında duran bilgi: açık satırların değerleri.
    pub fn summary(&self) -> String {
        let shown = self.lines.iter().filter(|line| !line.secret);
        let values: Vec<_> = shown
            .map(|line| line.value.trim())
            .filter(|value| !value.is_empty())
            .collect();
        values.join(", ")
    }

    /// Başlıkta, açık satırların değerinde ya da notta geçiyor mu. Satır adlarına
    /// bakılmaz: `parola` yazınca bütün girişler gelmesin.
    pub fn matches(&self, wanted: &str) -> bool {
        let wanted = fold(wanted.trim());
        let has = |text: &str| fold(text).contains(wanted.as_str());
        let mut shown = self.lines.iter().filter(|line| !line.secret);
        has(&self.title) || shown.any(|line| has(&line.value)) || has(&self.note)
    }

    /// Türkçe alfabeye göre sıra: `ç` harfi `c` ile `d` arasındadır.
    pub fn order(&self) -> impl Ord + use<> {
        const LETTERS: &str = "abcçdefgğhıijklmnoöpqrsştuüvwxyz";
        let lower = |letter| match letter {
            'I' => 'ı',
            'İ' => 'i',
            other => other.to_lowercase().next().unwrap_or(other),
        };
        let place = |letter: char| match LETTERS.chars().position(|other| other == letter) {
            Some(place) => (1, place),
            // Rakam ve işaretler harflerden önce, başka alfabeler sonra gelir.
            None if letter.is_alphabetic() => (2, letter as usize),
            None => (0, letter as usize),
        };
        let letters = self.title.trim().nfc().map(lower).map(place);
        letters.collect::<Vec<_>>()
    }
}

/// Yeni kaydın numarası. Rastgeledir: açılamayan ya da başka pencerede eklenen
/// bir kaydın üstüne yazılmaz.
pub fn new_id() -> i64 {
    let number = i64::from_be_bytes(<[u8; 8]>::generate()) & i64::MAX;
    number.max(1)
}

/// `⌘O` aramasıyla aynı kural: büyük küçük harf ve `ı` ile `i` ayrılmaz.
fn fold(text: &str) -> Text {
    let letters = text.nfc().map(|letter| match letter {
        'I' | 'İ' | 'ı' => 'i',
        other => other,
    });
    let same = Zeroizing::new(letters.collect::<String>());
    Zeroizing::new(same.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(text: &str) -> Text {
        Zeroizing::new(text.to_owned())
    }

    fn bank() -> Record {
        let mut record = Record::new(Template::Login);
        record.title = text("Işık Bankası");
        record.lines[0].value = text("ISIK.example");
        record.lines[1].value = text("çağrı");
        record.lines[2].value = text(" gizli değer ");
        record.note = text("**Şube:** Kadıköy");
        record
    }

    #[test]
    fn kayit_kapanip_ayni_acilir() {
        let key = VaultKey::generate();
        let sealed = bank().seal(&key, 7);
        assert!(Record::open(&key, 7, &sealed).unwrap() == bank());
        assert!(Record::open(&key, 8, &sealed).is_none());
        assert!(Record::open(&key, 7, &key.seal(7, b"json olmayan")).is_none());
    }

    #[test]
    fn eksik_ya_da_fazla_alanli_kayit_da_acilir() {
        let key = VaultKey::generate();
        let sealed = key.seal(1, br#"{"title":"eski","lines":[{"name":"PIN"}],"renk":3}"#);
        let record = Record::open(&key, 1, &sealed).unwrap();
        assert_eq!(record.title.as_str(), "eski");
        assert_eq!(record.lines[0].name.as_str(), "PIN");
        assert!(!record.lines[0].secret);
        assert!(record.note.is_empty());
    }

    #[test]
    fn suzme_gizli_degere_ve_satir_adina_bakmaz() {
        let record = bank();
        for wanted in [
            "",
            " ",
            "IŞIK",
            "ışık ban",
            "işik",
            "isik.EX",
            "ÇAĞRI",
            "ŞUBE",
        ] {
            assert!(record.matches(wanted), "{wanted}");
        }
        // İki biçimde yazılan `ş` aynıdır.
        assert!(record.matches("is\u{327}ik"));
        for wanted in ["gizli", "değer", "parola", "kullanıcı", "site", "kadikoy"] {
            assert!(!record.matches(wanted), "{wanted}");
        }
    }

    #[test]
    fn liste_turkce_alfabeye_gore_siralanir() {
        let names = [
            "", "3 numara", "Araba", "cam", "Çiçek", "Dam", "ılık", "İnce", "şal", "Tepe", "zar",
            "Ωmega",
        ];
        let mut records: Vec<Record> = names
            .iter()
            .rev()
            .map(|name| Record {
                title: text(name),
                ..Record::default()
            })
            .collect();
        records.sort_by_cached_key(Record::order);
        let sorted: Vec<_> = records.iter().map(|record| record.title.as_str()).collect();
        assert_eq!(sorted, names);
    }

    #[test]
    fn ozet_yalnizca_acik_satirlari_gosterir() {
        assert_eq!(bank().summary(), "ISIK.example, çağrı");
        assert_eq!(Record::new(Template::Login).summary(), "");
    }

    #[test]
    fn numara_veritabaninin_kabul_ettigi_araliktadir() {
        assert!((0..100).all(|_| new_id() > 0));
    }
}
