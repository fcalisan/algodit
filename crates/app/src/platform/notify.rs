//! Sistem bildirimleri. macOS bunları yalnızca paketli `.app` içinden gösterir.

use gpui_kit::{App, SharedString, SystemNotification};

pub fn show(title: impl Into<SharedString>, body: impl Into<SharedString>, cx: &App) {
    cx.show_system_notification(SystemNotification {
        // Aynı etiket: yeni bildirim eskisinin yerine geçer.
        tag: "algodit-sayac".into(),
        title: title.into(),
        body: body.into(),
        actions: Vec::new(),
    });
}
