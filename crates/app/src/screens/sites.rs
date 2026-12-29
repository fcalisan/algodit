//! Kilitli siteler penceresi.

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

impl Shell {
    pub(super) fn open_sites(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_overlay(Kind::Sites, window, cx);
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("youtube.com"));
        name.update(cx, |name, cx| name.focus(window, cx));
        let events = cx.subscribe_in(&name, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.lock_site(window, cx),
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
            overlay.name = Some(name);
            overlay.subscriptions.push(events);
        }
    }

    fn lock_site(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        let Some(name) = overlay.name.clone() else {
            return;
        };
        let text = name.read(cx).value();
        if text.trim().is_empty() {
            return;
        }
        if self.model.read(cx).lock_site(&text) {
            name.update(cx, |name, cx| name.set_value("", window, cx));
        } else {
            overlay.problem = Some("Site adı anlaşılmadı. Örnek: youtube.com".into());
        }
        cx.notify();
    }

    pub(super) fn sites_window(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let overlay = self.overlay.as_ref()?;
        let skin = cx.skin();
        let (roles, gap, pad, row) = (skin.roles, skin.gap(), skin.pad(), skin.shape.row);
        let model = self.model.read(cx);
        let is_on = model.is_lock_on();
        let sites = model.locked_sites().to_vec();
        let (note, color) = match &overlay.problem {
            Some(problem) => (problem.clone(), roles.danger),
            None if model.browsers().is_empty() => (
                "Bağlı tarayıcı yok. Açıksa eklentiyi Ayarlar'dan kur.".into(),
                roles.danger,
            ),
            None if is_on => (
                "Odak sürerken kilit eklenir, kaldırılmaz.".into(),
                roles.ink_muted,
            ),
            None => (
                "Yalnızca yazdığın ad kilitlenir, alt adları açık kalır.".into(),
                roles.ink_muted,
            ),
        };
        let rows: Vec<_> = sites
            .into_iter()
            .map(|site| {
                let (model, name) = (self.model.clone(), site.name.clone());
                div()
                    .flex_none()
                    .h(px(row))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w_0().truncate().child(site.name.clone()))
                    .when(!is_on, |this| {
                        this.child(small_close(
                            ("site-kaldir", site.id as u64),
                            format!("Kilidi kaldır: {}", site.name),
                            cx,
                            move |_, cx| {
                                let name = name.clone();
                                model.update(cx, |model, _| model.free_site(name));
                            },
                        ))
                    })
            })
            .collect();
        let shell = cx.entity();
        let window = child_window("Siteler", cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        });
        let content =
            div()
                .flex_1()
                .min_h_0()
                .p(pad)
                .flex()
                .flex_col()
                .gap(gap)
                .child("Bu siteler odakta açılmaz.")
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .children(
                            (overlay.name.as_ref())
                                .map(|name| text_field(name, "Kilitlenecek site", cx).flex_1()),
                        )
                        .child(button("site-kilitle", "Kilitle").on_click(
                            cx.listener(|this, _, window, cx| this.lock_site(window, cx)),
                        )),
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
                        .child(
                            div()
                                .id("site-listesi")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .when(rows.is_empty(), |this| {
                                    this.child(
                                        div()
                                            .p(px(10.))
                                            .text_color(roles.ink_muted)
                                            .child("Kilitli site yok."),
                                    )
                                })
                                .children(rows),
                        ),
                )
                .child(div().text_color(color).child(note))
                .child(
                    div().flex().justify_end().child(
                        button("siteler-kapat", "Kapat")
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close_overlay(window, cx);
                            })),
                    ),
                );
        Some(
            window
                .w(px(440.))
                .h(px(440.))
                .child(content)
                .into_any_element(),
        )
    }
}
