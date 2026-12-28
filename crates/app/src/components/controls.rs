//! Düğme, onay kutusu, giriş kutusu, grup ve ileti penceresi.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement, RenderOnce, Rgba, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Toggled, Window,
    component::{
        input::{Input, InputState},
        slider::{Slider, SliderState},
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    components::{bevel::Bevel as _, title_bar::child_title, window_frame::edge_width},
    theme::{ActiveSkin as _, Roles, Style},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    primary: bool,
    pressed: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button {
        id: id.into(),
        label: label.into(),
        primary: false,
        pressed: false,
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

    /// Seçili görünüm gibi basılı duran düğme.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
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
            .rounded(px(skin.shape.radius))
            .bg(roles.surface)
            .raised(&roles)
            .when(self.primary, |this| {
                this.font_weight(FontWeight::BOLD).raised_primary(&roles)
            })
            .when(self.pressed, |this| {
                this.bg(roles.empty)
                    .sunken(&roles)
                    .aria_toggled(Toggled::True)
            })
            .focus_visible(|style| style.focused(&roles))
            .map(|this| match self.on_click {
                Some(on_click) if !self.disabled => this
                    .cursor_pointer()
                    .active(move |style| style.pushed(&roles))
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
    checkbox_face(checked, cx)
        .id(id.into())
        .role(Role::CheckBox)
        .aria_label(label)
        .aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        })
        .cursor_pointer()
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
        .test_support()
        .into_any_element()
}

/// Onay kutusunun görünüşü.
pub fn checkbox_face(checked: bool, cx: &App) -> gpui_kit::Div {
    let roles = cx.skin().roles;
    div()
        .flex_none()
        .size(px(18.))
        .bg(roles.field)
        .sunken(&roles)
        .when(checked, |this| this.child(check_mark(roles.ink)))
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
pub fn text_field(
    state: &Entity<InputState>,
    label: impl Into<SharedString>,
    cx: &App,
) -> gpui_kit::Div {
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

/// Kaydıracın dolu kısmı ve tutamağı. Koyu zeminde yüzey rengindeki tutamak
/// seçilmez, Fosfor'da ikisi de parlaktır.
pub fn slider(state: &Entity<SliderState>, roles: &Roles) -> Slider {
    let (bar, thumb) = match roles.style {
        Style::Win95 | Style::Mac => (roles.selection, roles.surface),
        Style::Fosfor => (roles.accent_line, roles.ink),
    };
    Slider::new(state).bg(bar).text_color(thumb)
}

/// Kategori renginin küçük karesi.
pub fn swatch(color: Rgba, cx: &App) -> gpui_kit::Div {
    div()
        .flex_none()
        .size(px(11.))
        .bg(color)
        .border_1()
        .border_color(cx.skin().roles.ink)
}

/// Karttaki küçük bilgi etiketi.
pub fn chip(text: impl Into<SharedString>, color: Option<Rgba>, cx: &App) -> gpui_kit::Div {
    let skin = cx.skin();
    div()
        .max_w_full()
        .h(px(20.))
        .px(px(6.))
        .flex()
        .items_center()
        .gap(px(5.))
        .bg(skin.roles.empty)
        .text_color(skin.roles.ink)
        .text_size(px(skin.font.size_small))
        .grooved(&skin.roles)
        .children(color.map(|color| swatch(color, cx)))
        .child(div().min_w_0().truncate().child(text.into()))
}

/// Listenin sütun başlığı.
pub fn list_heading(label: &'static str, roles: &Roles) -> gpui_kit::Div {
    div()
        .px(px(10.))
        .py(px(6.))
        .list_heading(roles)
        .child(label)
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
            .p(edge_width(&roles))
            .bg(roles.surface)
            .floating(&roles)
            .child(child_title(self.title, None, &roles))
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
