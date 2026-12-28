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

/// Bildirim iznini ister. GPUI izni ilk bildirimle birlikte istediği için o
/// bildirim kaybolur; bu yüzden izin iş başlarken sorulur. Karar verildikten
/// sonra macOS yeniden sormaz.
#[cfg(target_os = "macos")]
pub fn request_permission() {
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_foundation::{NSBundle, NSError};
    use objc2_user_notifications::{UNAuthorizationOptions, UNUserNotificationCenter};

    // Paketsiz programda bildirim merkezi çağrısı programı çökertir.
    if NSBundle::mainBundle().bundleIdentifier().is_none() {
        return;
    }
    let answered = RcBlock::new(|_: Bool, error: *mut NSError| {
        // SAFETY: Boş değilse hata, bu çağrı boyunca geçerlidir.
        if let Some(error) = unsafe { error.as_ref() } {
            eprintln!("bildirim izni alınamadı: {}", error.localizedDescription());
        }
    });
    UNUserNotificationCenter::currentNotificationCenter()
        .requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &answered,
        );
}

#[cfg(not(target_os = "macos"))]
pub fn request_permission() {}
