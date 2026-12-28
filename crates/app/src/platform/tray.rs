//! Menü çubuğu simgesi: kalan süre, duraklat, pencereyi aç, çık.

use algodit_core::{focus::Phase, task::format_clock};
use gpui_kit::{App, Entity, Subscription, Task};
use smol::channel::unbounded;
use std::time::SystemTime;
use tray_icon::{
    BadIcon, Icon, TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

use crate::{components::pixel::LOGO, model::Model, platform::window::open_main_window};

const PAUSE: &str = "pause";
const OPEN: &str = "open";
const QUIT: &str = "quit";
/// Retina ekran için her piksel 2×2 çizilir.
const SCALE: usize = 2;

pub struct Tray {
    _model: Subscription,
    _menu: Task<()>,
}

impl Tray {
    /// Olay döngüsü çalışırken, ana iş parçacığında çağrılmalıdır.
    pub fn install(
        model: &Entity<Model>,
        cx: &mut App,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let pause = MenuItem::with_id(PAUSE, "Duraklat", false, None);
        let open = MenuItem::with_id(OPEN, "Algodit'i aç", true, None);
        let quit = MenuItem::with_id(QUIT, "Çık", true, None);
        let separator = PredefinedMenuItem::separator();
        let menu = Menu::with_items(&[&pause, &open, &separator, &quit])?;
        let icon = TrayIconBuilder::new()
            .with_icon_templated(template_icon()?)
            .with_tooltip("Algodit")
            .with_menu(Box::new(menu))
            .build()?;

        let (clicks, clicked) = unbounded();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
            clicks.try_send(event).ok();
        })));
        let menu_model = model.clone();
        let listener = cx.spawn(async move |cx| {
            while let Ok(event) = clicked.recv().await {
                cx.update(|cx| match event.id.as_ref() {
                    PAUSE => menu_model.update(cx, |model, cx| model.toggle_pause(cx)),
                    OPEN => open_main_window(&menu_model, cx),
                    QUIT => cx.quit(),
                    _ => {}
                });
            }
        });

        show(&icon, &pause, model.read(cx));
        let observer = cx.observe(model, move |model, cx| show(&icon, &pause, model.read(cx)));
        Ok(Self {
            _model: observer,
            _menu: listener,
        })
    }
}

fn show(icon: &TrayIcon, pause: &MenuItem, model: &Model) {
    let focus = model.active.as_ref().map(|active| &active.focus);
    let title = focus.and_then(|focus| {
        let clock = format_clock(focus.time_left(SystemTime::now()));
        match focus.phase() {
            Phase::Focus => Some(clock),
            Phase::Paused => Some(format!("{clock} durdu")),
            Phase::AskDone => Some("Bitti mi?".to_owned()),
            Phase::Break { .. } => Some(format!("Mola {clock}")),
            Phase::Ready => Some("Mola bitti".to_owned()),
            Phase::Idle => None,
        }
    });
    icon.set_title(Some(title.unwrap_or_default()));

    let (label, enabled) = match focus.map(|focus| focus.phase()) {
        Some(Phase::Focus) => ("Duraklat", true),
        Some(Phase::Paused | Phase::Ready) => ("Devam et", true),
        _ => ("Duraklat", false),
    };
    pause.set_text(label);
    pause.set_enabled(enabled);
}

/// macOS bu simgeyi menü çubuğunun rengine kendisi boyar.
fn template_icon() -> Result<Icon, BadIcon> {
    let side = LOGO.len() * SCALE;
    let mut rgba = Vec::with_capacity(side * side * 4);
    for y in 0..side {
        for x in 0..side {
            let filled = LOGO[y / SCALE].as_bytes()[x / SCALE] != b'.';
            rgba.extend([0, 0, 0, if filled { 255 } else { 0 }]);
        }
    }
    Icon::from_rgba(rgba, side as u32, side as u32)
}
