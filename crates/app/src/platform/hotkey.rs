//! Her programdayken çalışan kısayol: `⌃⌥F` hızlı yakalama penceresini açar.

use global_hotkey::{
    Error, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};
use gpui_kit::{App, Entity, Task};
use smol::channel::unbounded;

use crate::{model::Model, platform::window::open_capture_window};

/// Bırakılınca kısayol da kalkar.
pub struct Hotkey {
    _manager: GlobalHotKeyManager,
    _listener: Task<()>,
}

impl Hotkey {
    /// Olay döngüsü çalışırken, ana iş parçacığında çağrılmalıdır.
    pub fn install(model: &Entity<Model>, cx: &mut App) -> Result<Self, Error> {
        let manager = GlobalHotKeyManager::new()?;
        // Harfe değil, F tuşunun klavyedeki yerine bağlanır.
        manager.register(HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::ALT),
            Code::KeyF,
        ))?;
        let (presses, pressed) = unbounded();
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state == HotKeyState::Pressed {
                presses.try_send(()).ok();
            }
        }));
        let model = model.clone();
        let listener = cx.spawn(async move |cx| {
            while pressed.recv().await.is_ok() {
                cx.update(|cx| open_capture_window(&model, cx));
            }
        });
        Ok(Self {
            _manager: manager,
            _listener: listener,
        })
    }
}
