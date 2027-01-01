//! macOS'a özgü parçalar.

pub mod accessibility;
pub mod activity;
pub mod browser;
pub mod clipboard;
pub mod drawing_window;
pub mod extension;
pub mod front_app;
pub mod hotkey;
pub mod locker;
pub mod noted_app;
pub mod notify;
pub mod pdf;
pub mod player;
pub mod sound;
pub mod tray;
pub mod window;

/// Pencere bir betikle mi sürülüyor? Öyleyse çalışan kişinin klavyesine dokunulmaz.
pub fn is_driven() -> bool {
    cfg!(feature = "driver") && std::env::var_os("GPUI_KIT_DRIVER").is_some()
}
