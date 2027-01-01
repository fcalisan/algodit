//! Algodit: süreyle çalışan, puanla motive eden kişisel iş programı.

mod components;
mod model;
mod platform;
mod screens;
mod theme;

use gpui_kit::{App, AppContext as _, Entity, Global, Menu, MenuItem};

use crate::{
    model::{AskPlace, AskReason, Model, NewImage, OpenPlayer},
    platform::{
        drawing_window::forget_drawing,
        extension::bridge,
        hotkey::Hotkey,
        is_driven,
        tray::Tray,
        window::{
            add_to_open_note, forget_item, is_main_window, open_image_window, open_main_window,
            open_player_window, open_unlock_window,
        },
    },
};

/// Pencere kapansa da yaşayan parçalar.
struct Running {
    model: Entity<Model>,
    _tray: Option<Tray>,
    _hotkey: Option<Hotkey>,
}

impl Global for Running {}

fn reopen_window(cx: &mut App) {
    if let Some(running) = cx.try_global::<Running>() {
        let model = running.model.clone();
        open_main_window(&model, cx);
    }
}

fn main() {
    if bridge::is_called() {
        return bridge::run();
    }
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
        // Program menü çubuğunda açık kalır; kasa kalmaz.
        cx.on_window_closed({
            let model = model.clone();
            move |cx, id| {
                forget_item(id, cx);
                forget_drawing(id, cx);
                if is_main_window(id, cx) {
                    model.update(cx, |model, cx| {
                        model.flush_typed();
                        model.lock_vault(cx);
                        model.show_activity(false, cx);
                    });
                }
            }
        })
        .detach();
        cx.subscribe(&model, |model, _: &AskReason, cx| {
            open_unlock_window(&model, cx);
        })
        .detach();
        cx.subscribe(&model, |model, _: &OpenPlayer, cx| {
            open_player_window(&model, cx);
        })
        .detach();
        cx.subscribe(&model, |model, _: &AskPlace, cx| {
            open_image_window(&model, cx);
        })
        .detach();
        cx.subscribe(&model, |model, image: &NewImage, cx| {
            if !add_to_open_note(image, cx) {
                model.update(cx, |model, _| model.write_image(image));
            }
        })
        .detach();
        // Simge olmadan da çalışılabilir; pencere yeterli.
        let tray = Tray::install(&model, cx)
            .inspect_err(|error| eprintln!("menü çubuğu simgesi eklenemedi: {error}"))
            .ok();
        let hotkey = (!is_driven()).then(|| Hotkey::install(&model, cx));
        let hotkey = hotkey.and_then(|installed| {
            installed
                .inspect_err(|error| {
                    eprintln!("hızlı yakalama kısayolu kurulamadı: {error}");
                    let problem = "⌃⌥F kurulamadı; başka bir program kullanıyor olabilir. \
                                   Kısayol yalnızca Algodit öndeyken çalışır.";
                    model.update(cx, |model, _| model.hotkey_problem = Some(problem.into()));
                })
                .ok()
        });
        cx.set_global(Running {
            model: model.clone(),
            _tray: tray,
            _hotkey: hotkey,
        });
        open_main_window(&model, cx);
    });
}
