//! Düğme, onay kutusu, giriş kutusu, grup ve ileti penceresi.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Toggled, Window,
    component::input::{Input, InputState},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{components::bevel::Bevel as _, theme::ActiveSkin as _};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    primary: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button {
        id: id.into(),
        label: label.into(),
        primary: false,
        disabled: false,
        on_click: None,
    }
}

impl Button {
    /// Ekrandaki asıl eylem: kalın yazı ve siyah çerçeve.
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let face = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .px(px(if self.primary { 24. } else { 16. }))
            .border_1()
            .border_dashed()
            .border_color(gpui_kit::transparent_black())
            .child(self.label.clone());
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label)
            .tab_index(0)
            .flex_none()
            .h(px(skin.shape.control))
            .bg(roles.surface)
            .raised(&roles)
            .when(self.primary, |this| {
                this.font_weight(FontWeight::BOLD)
                    .border_1()
                    .border_color(roles.ink)
                    .raised_inside(1., &roles)
            })
            .focus_visible(|style| style.border_1().border_color(roles.title_to))
            .map(|this| match self.on_click {
                Some(on_click) if !self.disabled => this
                    .cursor_pointer()
                    .active(move |style| style.sunken(&roles))
                    .on_click(on_click),
                _ => this.text_color(roles.edge_shade),
            })
            .child(face)
            .test_support()
    }
}

/// Onay kutusu. Tıklama satıra geçmez.
pub fn checkbox(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
    cx: &App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let roles = cx.skin().roles;
    div()
        .id(id.into())
        .role(Role::CheckBox)
        .aria_label(label)
        .aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        })
        .flex_none()
        .size(px(18.))
        .bg(roles.field)
        .sunken(&roles)
        .cursor_pointer()
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
        .when(checked, |this| this.child(check_mark(roles.ink)))
        .test_support()
        .into_any_element()
}

fn check_mark(color: gpui_kit::Rgba) -> impl IntoElement {
    // Eski onay işareti: her sütunda üç piksel.
    const TOPS: [f32; 7] = [7., 8., 9., 8., 7., 6., 5.];
    div()
        .relative()
        .size_full()
        .children(TOPS.into_iter().enumerate().map(move |(x, top)| {
            div()
                .absolute()
                .left(px(5. + x as f32))
                .top(px(top))
                .w(px(1.))
                .h(px(3.))
                .bg(color)
        }))
}

/// Çökük giriş kutusu.
pub fn text_field(state: &Entity<InputState>, label: &'static str, cx: &App) -> gpui_kit::Div {
    let skin = cx.skin();
    div()
        .h(px(skin.shape.control))
        .flex()
        .items_center()
        .px(px(4.))
        .bg(skin.roles.field)
        .text_color(skin.roles.ink)
        .sunken(&skin.roles)
        .child(
            Input::new(state)
                .appearance(false)
                .aria_label(label)
                .text_size(px(skin.font.size)),
        )
}

/// Başlıklı grup.
pub fn group(title: &'static str, cx: &App) -> gpui_kit::Div {
    let skin = cx.skin();
    div()
        .flex()
        .flex_col()
        .gap(skin.gap())
        .p(skin.pad())
        .grooved(&skin.roles)
        .child(div().font_weight(FontWeight::BOLD).child(title))
}

/// İleti penceresi: başlık çubuğu, metin ve düğmeler.
pub fn dialog(title: impl Into<SharedString>) -> Dialog {
    Dialog {
        title: title.into(),
        body: Vec::new(),
    }
}

#[derive(IntoElement)]
pub struct Dialog {
    title: SharedString,
    body: Vec<AnyElement>,
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = cx.skin();
        let roles = skin.roles;
        div()
            .w(px(440.))
            .max_w_full()
            .p(px(4.))
            .bg(roles.surface)
            .raised(&roles)
            .child(
                div()
                    .h(px(28.))
                    .px_2()
                    .flex()
                    .items_center()
                    .bg(roles.title_from)
                    .text_color(roles.title_ink)
                    .font_weight(FontWeight::BOLD)
                    .child(self.title),
            )
            .child(
                div()
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(skin.pad())
                    .children(self.body),
            )
    }
}
