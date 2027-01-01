//! Kasanın kapısı: kurma, açma, kilitleme, parola ve kod. Anahtar yalnızca
//! modelde durur; veritabanına ve öteki ekranlara gitmez.

use algodit_core::{
    db::{board::Edit, vault::VaultEdit},
    vault::{Code, Cost, Lock, Locks, Secret, VaultKey, new_code},
};
use gpui_kit::{AppContext as _, Context, SharedString, Task};

use super::{Job, Model, records::OpenVault};

#[derive(Default)]
pub struct Vault {
    /// Yalnızca kasa açıkken doludur.
    pub(super) open: Option<OpenVault>,
    /// Parola doğru, kayıtlar okunuyor.
    pub(super) opening: Option<VaultKey>,
    /// Parola denenirken doludur; bırakılırsa sonuç yok sayılır.
    trying: Option<Task<()>>,
    /// Yazıldığı henüz okunmamış değişiklik.
    writing: Option<Writing>,
    new_code: Option<NewCode>,
    /// Son denemenin sonucu; ikinci değer sorun olduğunu söyler.
    pub note: Option<(SharedString, bool)>,
}

/// Veritabanına giden kilitler. Aynısı geri okunmadan "oldu" denmez: yoksa kasa
/// saklanmamış bir anahtarla açılır ya da çalışan eski kod boşuna atılırdı.
enum Writing {
    Create(VaultKey, Locks),
    Password(Lock),
    Recovery(Lock),
    Reset,
}

/// Kâğıda yazılması beklenen kod. Onaylanana kadar hiçbir şey kaydedilmez.
struct NewCode {
    text: Code,
    then: AfterCode,
}

enum AfterCode {
    Create(VaultKey, Locks),
    Replace(Lock),
}

/// Arka planda denenen parolanın sonucu.
enum Tried {
    Opened(VaultKey),
    PasswordChanged(VaultKey, Lock),
    CodeMade(NewCode),
}

/// Kasanın ekranda görünen hâli.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VaultView {
    Missing,
    Locked,
    /// Yeni kod gösteriliyor.
    Code,
    Open,
}

impl Vault {
    pub fn is_busy(&self) -> bool {
        self.trying.is_some() || self.writing.is_some() || self.opening.is_some()
    }

    /// Kasanın anahtarı bellekte mi?
    pub(super) fn holds_key(&self) -> bool {
        self.open.is_some()
            || self.opening.is_some()
            || self.new_code.is_some()
            || matches!(self.writing, Some(Writing::Create(..)))
    }

    pub fn shown_code(&self) -> Option<&str> {
        self.new_code.as_ref().map(|code| code.text.as_str())
    }
}

impl Model {
    pub fn vault_view(&self) -> VaultView {
        if self.vault.new_code.is_some() {
            VaultView::Code
        } else if self.vault.open.is_some() {
            VaultView::Open
        } else if self.data.vault.is_some() {
            VaultView::Locked
        } else {
            VaultView::Missing
        }
    }

    /// Kasayı hazırlar ve kurtarma kodunu gösterir; kod onaylanınca kurulur.
    pub fn prepare_vault(&mut self, password: Secret, cx: &mut Context<Self>) {
        self.try_vault(cx, move || {
            let key = VaultKey::generate();
            let (text, recovery) = coded_lock(&key)?;
            let password = Lock::new(&password, &key, Cost::CURRENT);
            let then = AfterCode::Create(key, Locks { password, recovery });
            Ok(Tried::CodeMade(NewCode { text, then }))
        });
    }

    pub fn unlock_vault(&mut self, password: Secret, cx: &mut Context<Self>) {
        let Some(locks) = self.data.vault.clone() else {
            return;
        };
        self.try_vault(cx, move || {
            let key = locks.password.open(&password).ok_or("Parola yanlış.")?;
            Ok(Tried::Opened(key))
        });
    }

    /// Kurtarma koduyla girer ve parolayı yeniler.
    pub fn recover_vault(&mut self, code: Secret, new: Secret, cx: &mut Context<Self>) {
        let Some(locks) = self.data.vault.clone() else {
            return;
        };
        self.try_vault(cx, move || {
            let key = locks.recovery.open(&code).ok_or("Kod yanlış.")?;
            let lock = Lock::new(&new, &key, Cost::CURRENT);
            Ok(Tried::PasswordChanged(key, lock))
        });
    }

    pub fn change_vault_password(&mut self, old: Secret, new: Secret, cx: &mut Context<Self>) {
        let Some(locks) = self.data.vault.clone() else {
            return;
        };
        self.try_vault(cx, move || {
            let key = locks.password.open(&old).ok_or("Şimdiki parola yanlış.")?;
            let lock = Lock::new(&new, &key, Cost::CURRENT);
            Ok(Tried::PasswordChanged(key, lock))
        });
    }

    /// Yeni kurtarma kodu gösterir; onaylanınca eskisi geçersiz olur.
    pub fn renew_vault_code(&mut self, password: Secret, cx: &mut Context<Self>) {
        let Some(locks) = self.data.vault.clone() else {
            return;
        };
        self.try_vault(cx, move || {
            let key = locks.password.open(&password).ok_or("Parola yanlış.")?;
            let (text, lock) = coded_lock(&key)?;
            let then = AfterCode::Replace(lock);
            Ok(Tried::CodeMade(NewCode { text, then }))
        });
    }

    /// Kilitli kasayı bütün kayıtlarıyla siler; ardından yenisi kurulur.
    pub fn reset_vault(&mut self, cx: &mut Context<Self>) {
        if self.vault_view() != VaultView::Locked || self.vault.is_busy() {
            return;
        }
        self.vault.note = None;
        self.vault.writing = Some(Writing::Reset);
        self.edit(Edit::Vault(VaultEdit::Reset));
        cx.notify();
    }

    /// Kullanıcı kodu kâğıda yazdı.
    pub fn confirm_vault_code(&mut self, cx: &mut Context<Self>) {
        let Some(code) = self.vault.new_code.take() else {
            return;
        };
        match code.then {
            AfterCode::Create(key, locks) => {
                self.vault.writing = Some(Writing::Create(key, locks.clone()));
                self.edit(Edit::Vault(VaultEdit::Create(locks)));
            }
            AfterCode::Replace(lock) => {
                self.vault.writing = Some(Writing::Recovery(lock.clone()));
                self.edit(Edit::Vault(VaultEdit::SetRecovery(lock)));
            }
        }
        cx.notify();
    }

    /// Gösterilen kodu bırakır; eski kod ve eski parola geçerli kalır.
    pub fn refuse_vault_code(&mut self, cx: &mut Context<Self>) {
        self.vault.new_code = None;
        cx.notify();
    }

    /// Anahtarı ve kayıtları bellekten siler.
    pub fn lock_vault(&mut self, cx: &mut Context<Self>) {
        self.flush_typed();
        // Yazılan parolanın ya da kodun sonucu kilitliyken de söylenir.
        let writing = self.vault.writing.take();
        self.vault = Vault {
            writing: writing.filter(|writing| !matches!(writing, Writing::Create(..))),
            ..Vault::default()
        };
        cx.notify();
    }

    /// Beklenen kilitler okunduysa değişiklik yazılmıştır. Sıfırlanan kasanın
    /// kilidi kalmaz.
    pub(super) fn on_vault_loaded(&mut self) {
        let stored = self.data.vault.as_ref();
        let written = self.vault.writing.take_if(|writing| match writing {
            Writing::Create(_, locks) => stored == Some(locks),
            Writing::Password(lock) => stored.is_some_and(|stored| stored.password == *lock),
            Writing::Recovery(lock) => stored.is_some_and(|stored| stored.recovery == *lock),
            Writing::Reset => stored.is_none(),
        });
        match written {
            // Yeni kasa boştur, okunacak kayıt yoktur.
            Some(Writing::Create(key, _)) => {
                self.vault.open = Some(OpenVault::new(key, Vec::new()));
            }
            Some(Writing::Password(_)) => {
                self.vault.note = Some(("Parola değişti.".into(), false));
            }
            Some(Writing::Recovery(_)) => {
                self.vault.note = Some(("Kurtarma kodu yenilendi.".into(), false));
            }
            Some(Writing::Reset) => {
                self.vault.note = Some(("Kasa sıfırlandı, yenisini kurabilirsin.".into(), false));
            }
            None => {}
        }
    }

    /// Yazılamayan değişikliğin sonucunu söyler. Kilitlerde eskisi geçerlidir.
    pub(super) fn on_vault_lost(&mut self, lost: &VaultEdit) {
        let (problem, of_lock) = match lost {
            VaultEdit::Create(_) => ("Kasa kurulamadı, kod geçersiz.", true),
            VaultEdit::SetPassword(_) => ("Parola kaydedilemedi, eskisi geçerli.", true),
            VaultEdit::SetRecovery(_) => ("Yeni kod kaydedilemedi, eski kod geçerli.", true),
            VaultEdit::Reset => ("Kasa sıfırlanamadı, kayıtlar duruyor.", true),
            // Kasa kilitlenmiş olabilir: kaydın adı burada söylenmez.
            VaultEdit::Save { .. } => ("Son yazılan kayıt kaydedilemedi.", false),
            VaultEdit::Delete(_) => ("Silinemedi: kayıt kasa yeniden açılınca geri gelir.", false),
        };
        if !of_lock || self.vault.writing.take().is_some() {
            self.vault.note = Some((problem.into(), true));
        }
    }

    /// Parola doğru: kayıtlar okununca kasa açılır. Açık kasada bellektekiler
    /// esastır, yeniden okunmaz.
    fn enter_vault(&mut self, key: VaultKey) {
        if self.vault.open.is_none() {
            self.vault.opening = Some(key);
            self.send(Job::ReadVault);
        }
    }

    /// Parolayı denemek yarım saniye sürer; pencere o sırada donmasın.
    fn try_vault(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce() -> Result<Tried, &'static str> + Send + 'static,
    ) {
        if self.vault.is_busy() {
            return;
        }
        self.vault.note = None;
        let trying = cx.background_spawn(async move { work() });
        self.vault.trying = Some(cx.spawn(async move |this, cx| {
            let tried = trying.await;
            this.update(cx, |this, cx| this.on_vault_tried(tried, cx))
                .ok();
        }));
        cx.notify();
    }

    fn on_vault_tried(&mut self, tried: Result<Tried, &'static str>, cx: &mut Context<Self>) {
        self.vault.trying = None;
        // Anahtar belleğe yalnızca burada girer; kasa bundan sonra açılır.
        self.touch_vault();
        self.watch_vault(cx);
        match tried {
            Ok(Tried::Opened(key)) => self.enter_vault(key),
            Ok(Tried::PasswordChanged(key, lock)) => {
                self.vault.writing = Some(Writing::Password(lock.clone()));
                self.edit(Edit::Vault(VaultEdit::SetPassword(lock)));
                self.enter_vault(key);
            }
            Ok(Tried::CodeMade(code)) => self.vault.new_code = Some(code),
            Err(problem) => self.vault.note = Some((problem.into(), true)),
        }
        cx.notify();
    }
}

fn coded_lock(key: &VaultKey) -> Result<(Code, Lock), &'static str> {
    let text = new_code();
    let secret = Secret::code(&text).ok_or("Kurtarma kodu üretilemedi.")?;
    let lock = Lock::new(&secret, key, Cost::CURRENT);
    Ok((text, lock))
}
