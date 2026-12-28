//! Hızlı yakalama: başka bir programdayken fikir yazılan tek satırlık pencere.

use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, Window,
    component::input::{InputEvent, InputState},
    div, px,
};

use super::{
    CloseOverlay, CloseWindow, NewTask, OpenSearch, ShowActivity, ShowBoard, ShowDetail, ShowFocus,
    ShowIdeas, ShowSettings, ShowToday, ShowVault,
};
use crate::{
    components::{controls::text_field, window_frame::child_window},
    model::{Connection, Model},
    theme::ActiveSkin as _,
};

pub struct Capture {
    model: Entity<Model>,
    input: Entity<InputState>,
    /// Kutunun dışına tıklanınca da `Esc` bu pencerede kalsın.
    focus: FocusHandle,
    /// Bağlantı olmadığı için kaydedilemedi; yazı kutuda durur.
    refused: bool,
    _subscriptions: [Subscription; 2],
}

impl Capture {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Aklına ne geldi?"));
        input.update(cx, |input, cx| input.focus(window, cx));
        let subscriptions = [
            cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.save(window, cx);
                }
            }),
            cx.observe(&model, |_, _, cx| cx.notify()),
        ];
        Self {
            model,
            input,
            focus: cx.focus_handle(),
            refused: false,
            _subscriptions: subscriptions,
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.input.read(cx).value().trim().to_owned();
        if title.is_empty() || self.model.update(cx, |model, cx| model.add_idea(title, cx)) {
            return window.remove_window();
        }
        self.refused = true;
        cx.notify();
    }

    /// Alt satır; ikinci değer sorun olduğunu söyler.
    fn note(&self, cx: &App) -> (SharedString, bool) {
        match &self.model.read(cx).connection {
            _ if !self.refused => ("Enter kaydeder, Esc vazgeçer.".into(), false),
            Connection::Ready => ("Bağlandı. Kaydetmek için Enter'a bas.".into(), false),
            Connection::Connecting => ("Veritabanına bağlanılıyor…".into(), true),
            Connection::Failed(_) => (
                "Veritabanına ulaşılamıyor. Yazın duruyor, Enter yeniden dener.".into(),
                true,
            ),
        }
    }
}

impl Render for Capture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let (note, problem) = self.note(cx);
        let color = if problem {
            roles.danger
        } else {
            roles.ink_muted
        };
        child_window("Yeni fikir", cx, |window, _| window.remove_window())
            .size_full()
            .text_color(roles.ink)
            .text_size(px(skin.font.size))
            .font_family(skin.font.family.clone())
            .track_focus(&self.focus)
            .on_action(|_: &CloseOverlay, window, _| window.remove_window())
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            // Yakalanmayan kısayol arkadaki ana pencereyi değiştirirdi.
            .on_action(|_: &NewTask, _, _| {})
            .on_action(|_: &ShowDetail, _, _| {})
            .on_action(|_: &OpenSearch, _, _| {})
            .on_action(|_: &ShowToday, _, _| {})
            .on_action(|_: &ShowBoard, _, _| {})
            .on_action(|_: &ShowFocus, _, _| {})
            .on_action(|_: &ShowIdeas, _, _| {})
            .on_action(|_: &ShowVault, _, _| {})
            .on_action(|_: &ShowActivity, _, _| {})
            .on_action(|_: &ShowSettings, _, _| {})
            .child(
                div()
                    .flex_1()
                    .p(px(10.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(text_field(&self.input, "Yeni fikir", cx))
                    .child(div().px(px(4.)).truncate().text_color(color).child(note)),
            )
    }
}
