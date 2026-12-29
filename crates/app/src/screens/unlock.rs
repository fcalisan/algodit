//! Kilitli program açılmak istenince sebep ve süre soran pencere.

use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, Window,
    component::input::{InputEvent, InputState},
    div, px,
};

use algodit_core::task::parse_estimate;

use super::{CloseOverlay, CloseWindow, ShowDetail, on_main_keys};
use crate::{
    components::{
        controls::{button, text_field},
        window_frame::child_window,
    },
    model::Model,
    theme::{ActiveSkin as _, Lettering as _},
};

const HINT: &str = "Süreyi boş bırakırsan iş bitene kadar açık kalır.";

pub struct Unlock {
    model: Entity<Model>,
    reason: Entity<InputState>,
    length: Entity<InputState>,
    /// Kutunun dışına tıklanınca da `Esc` bu pencerede kalsın.
    focus: FocusHandle,
    problem: Option<&'static str>,
    _subscriptions: [Subscription; 3],
}

impl Unlock {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let reason = cx.new(|cx| InputState::new(window, cx));
        let length = cx.new(|cx| InputState::new(window, cx).placeholder("15dk"));
        reason.update(cx, |input, cx| input.focus(window, cx));
        let subscriptions = [
            cx.subscribe_in(&reason, window, Self::on_input),
            cx.subscribe_in(&length, window, Self::on_input),
            // Tur bitti ya da mola başladı: soracak bir şey kalmadı.
            cx.observe_in(&model, window, |_, model, window, cx| {
                if model.read(cx).asked_app().is_none() {
                    window.remove_window();
                }
                cx.notify();
            }),
        ];
        Self {
            model,
            reason,
            length,
            focus: cx.focus_handle(),
            problem: None,
            _subscriptions: subscriptions,
        }
    }

    fn on_input(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => self.unlock(window, cx),
            InputEvent::Change if self.problem.take().is_some() => cx.notify(),
            _ => {}
        }
    }

    fn unlock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let reason = self.reason.read(cx).value().trim().to_owned();
        let length = parse_estimate(&self.length.read(cx).value());
        let (problem, input) = match length {
            _ if reason.is_empty() => ("Önce neden açtığını yaz.", &self.reason),
            None => ("Süre anlaşılmadı. Örnek: 15dk, 1 sa.", &self.length),
            Some(length) => {
                return self
                    .model
                    .update(cx, |model, cx| model.unlock(reason, length, cx));
            }
        };
        self.problem = Some(problem);
        input.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }
}

impl Render for Unlock {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let app = self.model.read(cx).asked_app();
        let name = app.map(|app| app.name.clone()).unwrap_or_default();
        let (note, color) = match self.problem {
            Some(problem) => (problem, roles.danger),
            None => (HINT, roles.ink_muted),
        };
        let give_up = {
            let model = self.model.clone();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                model.update(cx, |model, cx| model.stop_asking(cx));
            }
        };
        let row = |label: &'static str, field: gpui_kit::Div| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_none().w(px(130.)).child(label))
                .child(field)
        };
        let (on_escape, on_close, on_cancel) = (give_up.clone(), give_up.clone(), give_up.clone());
        let frame = child_window("Program kilidi", cx, give_up)
            .size_full()
            .text_color(roles.ink)
            .plain(skin)
            .track_focus(&self.focus)
            .on_action(move |_: &CloseOverlay, window, cx| on_escape(window, cx))
            .on_action(move |_: &CloseWindow, window, cx| on_close(window, cx))
            .on_action(|_: &ShowDetail, _, _| {})
            .child(
                div()
                    .flex_1()
                    .p(px(10.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .truncate()
                            .strong(skin)
                            .child(SharedString::from(format!("{name} odak sürerken kilitli."))),
                    )
                    .child(row(
                        "Neden açıyorsun?",
                        text_field(&self.reason, "Neden açıyorsun?", cx).flex_1(),
                    ))
                    .child(row(
                        "Ne kadar?",
                        text_field(&self.length, "Ne kadar?", cx).w(px(90.)),
                    ))
                    .child(div().truncate().text_color(color).child(note))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                button("kilit-vazgec", "Vazgeç")
                                    .on_click(move |_, window, cx| on_cancel(window, cx)),
                            )
                            .child(button("kilit-ac", "Aç").primary().on_click(
                                cx.listener(|this, _, window, cx| this.unlock(window, cx)),
                            )),
                    ),
            );
        on_main_keys(frame, |_, _, _| {})
    }
}
