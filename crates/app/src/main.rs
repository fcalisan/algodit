//! Algodit: süreyle çalışan, puanla motive eden kişisel iş programı.

mod components;
mod model;
mod platform;
mod screens;
mod theme;

use gpui_kit::{App, AppContext as _, Entity, Global, Menu, MenuItem};

use crate::{
    model::Model,
    platform::{tray::Tray, window::open_main_window},
};

/// Pencere kapansa da yaşayan parçalar.
struct Running {
    model: Entity<Model>,
    _tray: Option<Tray>,
}

impl Global for Running {}

fn reopen_window(cx: &mut App) {
    if let Some(running) = cx.try_global::<Running>() {
        let model = running.model.clone();
        open_main_window(&model, cx);
    }
}

fn main() {
    let app = gpui_kit::application();
    // Dock simgesine tıklanınca.
    app.on_reopen(reopen_window);
    app.run(|cx| {
        gpui_kit::init(cx);
        theme::install(cx);
        screens::bind_keys(cx);
        algodit_editor::bind_keys(cx);
        cx.set_menus(vec![
            Menu::new("Algodit").items([MenuItem::action("Algodit'ten çık", screens::Quit)]),
        ]);
        cx.on_system_notification_response(|_, cx| reopen_window(cx));

        let model = cx.new(Model::new);
        // Simge olmadan da çalışılabilir; pencere yeterli.
        let tray = Tray::install(&model, cx)
            .inspect_err(|error| eprintln!("menü çubuğu simgesi eklenemedi: {error}"))
            .ok();
        cx.set_global(Running {
            model: model.clone(),
            _tray: tray,
        });
        open_main_window(&model, cx);
    });
}
