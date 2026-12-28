//! Kasanın kendini koruması: dokunulmayınca kilitlenir, kopyalanan panodan silinir.

use std::time::{Duration, SystemTime};

use algodit_core::vault::{CLEAR_AFTER, LOCK_AFTER, is_over};
use gpui_kit::{Context, Task};

use super::Model;
use crate::platform::{
    activity::KeepAwake,
    clipboard::{self, Copied},
};

const CHECK_EVERY: Duration = Duration::from_secs(1);

/// Kasa kilitlenince de sürer: pano o zaman da silinmeli.
#[derive(Default)]
pub(super) struct Guard {
    /// Kasaya son dokunuş.
    touched: Option<SystemTime>,
    /// Panoda silinmeyi bekleyen yazı ve kopyalandığı an.
    copied: Option<(Copied, SystemTime)>,
    watching: Option<Watching>,
}

/// Parola çoğu zaman başka programa geçerken kopyalanır: App Nap arka plandaki
/// saati geciktirmesin.
struct Watching {
    _awake: KeepAwake,
    _task: Task<()>,
}

impl Model {
    /// Kasaya dokunuldu, 5 dakika baştan sayılır.
    pub fn touch_vault(&mut self) {
        self.guard.touched = Some(SystemTime::now());
    }

    /// Kasadan çıkan her yazı panoya buradan gider.
    pub fn copy_secret(&mut self, text: &str, cx: &mut Context<Self>) {
        let copied = clipboard::copy_secret(text);
        if copied.is_none() {
            self.vault.note = Some(("Kopyalanamadı.".into(), true));
        }
        self.guard.copied = copied.map(|copied| (copied, SystemTime::now()));
        self.watch_vault(cx);
        cx.notify();
    }

    /// Panoda silinmeyi bekleyen yazı var mı?
    pub fn has_copied_secret(&self) -> bool {
        self.guard.copied.is_some()
    }

    /// Kopyalananı süresini beklemeden siler.
    pub(super) fn clear_copied(&mut self) {
        if let Some((copied, _)) = self.guard.copied.take() {
            clipboard::clear(&copied);
        }
    }

    /// Anahtar bellekteyken ya da pano beklerken saniyede bir bakar.
    pub(super) fn watch_vault(&mut self, cx: &mut Context<Self>) {
        if self.guard.watching.is_some() {
            return;
        }
        let task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                if !matches!(this.update(cx, Self::check_guard), Ok(true)) {
                    break;
                }
            }
        });
        self.guard.watching = Some(Watching {
            _awake: KeepAwake::begin("Kasa açık"),
            _task: task,
        });
    }

    /// Korunacak bir şey kalmadıysa `false` döner.
    fn check_guard(&mut self, cx: &mut Context<Self>) -> bool {
        let now = SystemTime::now();
        let passed = |since, limit| is_over(since, limit, now);
        if self.vault.holds_key()
            && self
                .guard
                .touched
                .is_none_or(|touched| passed(touched, LOCK_AFTER))
        {
            self.lock_vault(cx);
        }
        if matches!(&self.guard.copied, Some((_, at)) if passed(*at, CLEAR_AFTER)) {
            self.clear_copied();
            cx.notify();
        }
        let goes_on = self.vault.holds_key() || self.guard.copied.is_some();
        if !goes_on {
            self.guard.watching = None;
        }
        goes_on
    }
}
