//! Düğme, onay kutusu, giriş kutusu, grup ve ileti penceresi.

use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Toggled, Window,
    component::{
        input::{Input, InputState, Textarea, TextareaState},
        slider::{Slider, SliderState},
    },
    div,
    prelude::FluentBuilder as _,
    px, relative,
};

use crate::{
    components::{bevel::Bevel as _, mac, title_bar::child_title, window_frame::edge_width},
    theme::{ActiveSkin as _, Lettering as _, Roles, Skin, Style},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    primary: bool,
    pressed: bool,
    disabled: bool,
    half: Option<Half>,
    on_click: Option<ClickHandler>,
}

/// Bitişik iki düğmeden hangisi; bitişen köşeler yuvarlanmaz.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Half {
    Left,
    Right,
}

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button {
        id: id.into(),
        label: label.into(),
        primary: false,
        pressed: false,
        disabled: false,
        half: None,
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

    pub fn half(mut self, half: Half) -> Self {
        self.half = Some(half);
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
        let radius = px(skin.shape.radius);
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
            .map(|this| match self.half {
                None => this.rounded(radius),
                Some(Half::Left) => this.rounded_l(radius),
                Some(Half::Right) => this.rounded_r(radius),
            })
            .face(&roles)
            .raised(&roles)
            // Mac'te bütün düğmeler sistem yazısıyla yazılır.
            .when(self.primary || roles.style == Style::Mac, |this| {
                this.strong(skin)
            })
            .when(self.primary, |this| this.raised_primary(&roles))
            .when(self.pressed, |this| {
                this.held(&roles).aria_toggled(Toggled::True)
            })
            .focus_visible(|style| style.focused(&roles))
            .map(|this| match self.on_click {
                Some(on_click) if !self.disabled => this
                    .cursor_pointer()
                    .active(move |style| style.pushed(&roles))
                    .on_click(on_click),
                _ => this.faded(self.primary, &roles),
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
    let mac = roles.style == Style::Mac;
    div()
        .flex_none()
        .size(px(if mac { mac::CHECK } else { 18. }))
        .bg(roles.field)
        .sunken(&roles)
        .when(checked && mac, |this| this.child(mac::cross(roles.ink)))
        .when(checked && !mac, |this| this.child(check_mark(roles.ink)))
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

/// Çok satırlı, çökük yazı kutusu. Boyunu dışarıdan alır.
pub fn text_area(
    state: &Entity<TextareaState>,
    label: impl Into<SharedString>,
    cx: &App,
) -> gpui_kit::Div {
    let skin = cx.skin();
    div()
        .p(px(4.))
        .bg(skin.roles.field)
        .text_color(skin.roles.ink)
        .sunken(&skin.roles)
        .child(
            Textarea::new(state)
                .appearance(false)
                .aria_label(label)
                .text_size(px(skin.font.size))
                .h(relative(1.)),
        )
}

/// Kaydıracın dolu kısmı ve tutamağı. Yalnızca Windows 95'in seçim rengi ve
/// yüzeyi zeminden ayrılır; öteki temalarda vurgu ve yazı rengi kullanılır.
pub fn slider(state: &Entity<SliderState>, roles: &Roles) -> Slider {
    let (bar, thumb) = match roles.style {
        Style::Win95 => (roles.selection, roles.surface),
        Style::Mac | Style::Fosfor => (roles.accent_line, roles.ink),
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
        .text_color(skin.roles.ink)
        .text_size(px(skin.font.size_small))
        .map(|this| match skin.roles.style {
            Style::Win95 | Style::Fosfor => this.bg(skin.roles.empty),
            Style::Mac => this.bg(skin.roles.title_from).rounded(px(3.)),
        })
        .grooved(&skin.roles)
        .children(color.map(|color| swatch(color, cx)))
        .child(div().min_w_0().truncate().child(text.into()))
}

/// Listenin sütun başlığı.
pub fn list_heading(label: &'static str, skin: &Skin) -> gpui_kit::Div {
    div()
        .px(px(10.))
        .list_heading(&skin.roles)
        .map(|this| match skin.roles.style {
            Style::Win95 | Style::Fosfor => this.py(px(6.)),
            Style::Mac => this.py(px(3.)).text_size(px(skin.font.size_small)),
        })
        .child(label)
}

/// Kanban sütununun başlığı. Yeni işin gideceği sütun etkin pencere gibi durur.
pub fn lane_title(name: SharedString, count: String, is_target: bool, cx: &App) -> gpui_kit::Div {
    let skin = cx.skin();
    let roles = &skin.roles;
    if roles.style == Style::Mac {
        return mac::lane_title(name, count, is_target, skin);
    }
    div()
        .flex_none()
        .h(px(26.))
        .px(px(8.))
        .flex()
        .items_center()
        .gap_2()
        .bg(if is_target {
            roles.accent
        } else {
            roles.accent_idle
        })
        .text_color(roles.accent_ink)
        .strong(skin)
        .child(div().flex_1().min_w_0().truncate().child(name))
        .child(count)
}

/// Kanban sütununun kenarı ile içi arasındaki boşluk.
pub fn lane_edge(roles: &Roles) -> Pixels {
    match roles.style {
        Style::Win95 | Style::Fosfor => px(3.),
        Style::Mac => px(1.),
    }
}

/// Başlıklı grup.
pub fn group(title: &'static str, cx: &App) -> gpui_kit::Div {
    let skin = cx.skin();
    let group = match skin.roles.style {
        Style::Win95 | Style::Fosfor => div()
            .grooved(&skin.roles)
            .child(div().strong(skin).child(title)),
        Style::Mac => mac::group(title, skin),
    };
    group.flex().flex_col().gap(skin.gap()).p(skin.pad())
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
            .child(child_title(self.title, None, skin))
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
