//! Müzik bağlantıları penceresi: ekleme ve silme.

use algodit_core::link;
use gpui_kit::{
    AnyElement, AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window,
    component::input::{InputEvent, InputState},
    div,
    prelude::FluentBuilder as _,
    px,
};

use super::{Shell, overlay::Kind};
use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, text_field},
        title_bar::small_close,
        window_frame::child_window,
    },
    theme::ActiveSkin as _,
};

const HINT: &str = "Eklenen bağlantı Ses listesine gelir. Oynatıcı internete bağlanır.";

impl Shell {
    pub(super) fn open_links(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_overlay(Kind::Links, window, cx);
        let url = cx.new(|cx| {
            InputState::new(window, cx).placeholder("https://music.youtube.com/watch?v=…")
        });
        url.update(cx, |url, cx| url.focus(window, cx));
        let events = cx.subscribe_in(&url, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.add_link(window, cx),
            InputEvent::Change => {
                if let Some(overlay) = &mut this.overlay
                    && overlay.problem.take().is_some()
                {
                    cx.notify();
                }
            }
            _ => {}
        });
        if let Some(overlay) = &mut self.overlay {
            overlay.name = Some(url);
            overlay.subscriptions.push(events);
        }
    }

    fn add_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.overlay.as_ref().and_then(|o| o.name.clone()) else {
            return;
        };
        let text = input.read(cx).value();
        if text.trim().is_empty() {
            return;
        }
        let added = link::read(&text).and_then(|track| {
            self.model
                .update(cx, |model, cx| model.add_link(&track, cx))
        });
        match added {
            Ok(()) => input.update(cx, |input, cx| input.set_value("", window, cx)),
            Err(problem) => self.report(problem, cx),
        }
    }

    pub(super) fn links_window(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let overlay = self.overlay.as_ref()?;
        let skin = cx.skin();
        let (roles, gap, pad, row) = (skin.roles, skin.gap(), skin.pad(), skin.shape.row);
        let (note, color) = match &overlay.problem {
            Some(problem) => (problem.clone(), roles.danger),
            None => (HINT.into(), roles.ink_muted),
        };
        let links = self.model.read(cx).links().to_vec();
        let rows: Vec<_> = links
            .into_iter()
            .enumerate()
            .map(|(index, link)| {
                let (model, url) = (self.model.clone(), link.url.clone());
                let name = link.shown_name().to_owned();
                div()
                    .flex_none()
                    .h(px(row))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                    .child(small_close(
                        ("baglanti-sil", index),
                        format!("Listeden çıkar: {name}"),
                        cx,
                        move |_, cx| model.update(cx, |model, cx| model.remove_link(&url, cx)),
                    ))
            })
            .collect();
        let shell = cx.entity();
        let window = child_window("Müzik bağlantıları", cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        });
        let list = div()
            .id("baglanti-listesi")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when(rows.is_empty(), |this| {
                this.child(
                    div()
                        .p(px(10.))
                        .text_color(roles.ink_muted)
                        .child("Bağlantı yok."),
                )
            })
            .children(rows);
        let content = div()
            .flex_1()
            .min_h_0()
            .p(pad)
            .flex()
            .flex_col()
            .gap(gap)
            .child("YouTube, YouTube Music ya da SoundCloud adresi:")
            .child(
                div()
                    .flex()
                    .gap_2()
                    .children(
                        (overlay.name.as_ref())
                            .map(|url| text_field(url, "Bağlantının adresi", cx).flex_1()),
                    )
                    .child(
                        button("baglanti-ekle", "Ekle")
                            .on_click(cx.listener(|this, _, window, cx| this.add_link(window, cx))),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .p(px(2.))
                    .bg(roles.field)
                    .sunken(&roles)
                    .child(list),
            )
            .child(div().text_color(color).child(note))
            .child(
                div().flex().justify_end().child(
                    button("baglantilar-kapat", "Kapat")
                        .primary()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.close_overlay(window, cx);
                        })),
                ),
            );
        Some(
            window
                .w(px(560.))
                .h(px(400.))
                .child(content)
                .into_any_element(),
        )
    }
}
