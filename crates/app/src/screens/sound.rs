//! Odak sesi satırı: ses listesi ve düzeyi.

use algodit_core::sound::Sound;
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _, Subscription,
    Window,
    component::slider::{SliderEvent, SliderState},
    div, px,
};

use crate::{
    components::{
        controls::{self, button},
        dropdown::dropdown,
    },
    screens::Shell,
    theme::ActiveSkin as _,
};

/// Ses kaydırıcısı. Çalarken duyulur, bırakılınca kaydedilir.
pub(super) fn volume_slider(
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> (Entity<SliderState>, Subscription) {
    let state = cx.new(|_| SliderState::new().min(0.).max(100.).step(5.));
    let subscription = cx.subscribe_in(&state, window, |this, _, event, _, cx| {
        this.model.update(cx, |model, cx| match event {
            SliderEvent::Change(value) => model.turn_volume(value.end() as u32, cx),
            SliderEvent::Release(_) => model.keep_volume(cx),
        });
    });
    (state, subscription)
}

impl Shell {
    /// Kayıtlı düzey sonradan okunur, kaydırıcı ona uyar.
    pub(super) fn sync_volume(&self, window: &mut Window, cx: &mut Context<Self>) {
        let volume = self.model.read(cx).volume() as f32;
        if self.volume.read(cx).value().end() != volume {
            self.volume
                .update(cx, |slider, cx| slider.set_value(volume, window, cx));
        }
    }

    pub(super) fn sound_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let model = self.model.read(cx);
        let volume = model.volume();
        // Kapalı, eklenen bağlantılar, 15 ses; kimlikleri aynı sıradadır.
        let mut ids = vec![String::new()];
        ids.extend(model.links().iter().map(|link| link.url.clone()));
        ids.extend(Sound::ALL.map(|sound| sound.id().to_owned()));
        let links = model.links().iter();
        let links: Vec<_> = links.map(|link| link.shown_name().to_owned()).collect();
        let place = ids.iter().position(|id| *id == model.sound_id());
        let model = self.model.clone();
        let picker = dropdown("odak-sesi", "Ses", move |index, _, cx| {
            if let Some(id) = ids.get(index) {
                model.update(cx, |model, cx| model.pick_sound(id, cx));
            }
        })
        .item("Kapalı")
        .items(links)
        .items(Sound::ALL.map(Sound::name))
        .selected(place.or(Some(0)));
        let roles = cx.skin().roles;
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child("Ses:")
            .child(div().w(px(210.)).child(picker))
            .child(
                div().w(px(140.)).px(px(6.)).child(
                    controls::slider(&self.volume, &roles).accessibility_label("Ses düzeyi"),
                ),
            )
            .child(div().w(px(40.)).text_right().child(format!("%{volume}")))
            .child(
                button("baglantilar", "Bağlantılar")
                    .on_click(cx.listener(|this, _, window, cx| this.open_links(window, cx))),
            )
    }
}
