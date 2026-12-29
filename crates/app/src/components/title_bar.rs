//! Başlık çubuğu ve düğmeleri. Windows 95'te ve Fosfor'da ad solda, düğmeler
//! sağdadır. Klasik Mac'te çizgilidir: ad ortada, kapatma kutusu solda
//! (`mac.rs`).

use gpui_kit::{
    AnyElement, App, Div, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, linear_color_stop, linear_gradient,
    prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        mac,
        pixel::{logo, pattern},
    },
    theme::{ActiveSkin as _, Lettering as _, Roles, Skin, Style},
};

const HEIGHT: f32 = 28.;

pub type OnClick = Box<dyn Fn(&mut Window, &mut App)>;

/// Gerçek pencerenin başlığı: pencere buradan sürüklenir. `name` yoksa ana
/// penceredir, programın adı ve simgesi durur.
pub fn main_title(
    name: Option<SharedString>,
    close: OnClick,
    skin: &Skin,
) -> impl IntoElement + use<> {
    let roles = &skin.roles;
    let bar = |bar: Div| {
        bar.id("baslik")
            .on_mouse_down(MouseButton::Left, |event, window, _| {
                if event.click_count == 2 {
                    window.zoom_window();
                } else {
                    window.start_window_move();
                }
            })
    };
    let logo = (name.is_none()).then(|| logo(16., roles.title_ink, roles.growth_light, roles));
    let name = name.unwrap_or_else(|| "Algodit".into());
    let minimize: OnClick = Box::new(|window, _| window.minimize_window());
    let zoom: OnClick = Box::new(|window, _| window.zoom_window());
    match roles.style {
        Style::Win95 | Style::Fosfor => bar(title_strip(skin))
            .px(px(5.))
            .gap(px(7.))
            .bg(linear_gradient(
                90.,
                linear_color_stop(roles.title_from, 0.),
                linear_color_stop(roles.title_to, 1.),
            ))
            .children(logo)
            .child(div().flex_1().min_w_0().truncate().child(name))
            .child(
                div()
                    .flex()
                    .child(caption("kucult", "Küçült", &MINIMIZE, roles, minimize))
                    .child(caption("buyut", "Büyüt", &MAXIMIZE, roles, zoom))
                    .child(div().w(px(3.)))
                    .child(caption("kapat", "Kapat", &CLOSE, roles, close)),
            ),
        Style::Mac => {
            let shade = div().mt(px(3.)).w_full().h(px(3.)).border_y_1();
            let corner = div().size(px(6.)).border_r_1().border_b_1();
            bar(mac::title(
                title_strip(skin),
                div().truncate().child(name),
                Some(mac::title_box("kapat", "Kapat", None, roles, close)),
                vec![
                    mac::title_box("kucult", "Küçült", Some(shade), roles, minimize),
                    mac::title_box("buyut", "Büyüt", Some(corner), roles, zoom),
                ],
                roles,
            ))
        }
    }
}

/// İçeride açılan pencerenin başlığı; `on_close` yoksa kapatma düğmesi olmaz.
pub fn child_title(
    name: SharedString,
    on_close: Option<OnClick>,
    skin: &Skin,
) -> impl IntoElement + use<> {
    let roles = &skin.roles;
    let bar = title_strip(skin);
    let (id, label) = ("pencere-kapat", "Kapat");
    match roles.style {
        Style::Win95 | Style::Fosfor => bar
            .px(px(if on_close.is_some() { 5. } else { 7. }))
            .gap_2()
            .bg(roles.title_from)
            .child(div().flex_1().min_w_0().truncate().child(name))
            .children(on_close.map(|close| caption(id, label, &CLOSE, roles, close))),
        Style::Mac => mac::title(
            bar,
            div().truncate().child(name),
            on_close.map(|close| mac::title_box(id, label, None, roles, close)),
            Vec::new(),
            roles,
        ),
    }
}

/// Küçük çarpı düğmesi.
pub fn small_close(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    cx: &App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let roles = cx.skin().roles;
    if roles.style != Style::Mac {
        return caption(id, label, &CLOSE, &roles, on_click);
    }
    title_button(id, label, on_click)
        .w(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(3.))
        .cursor_pointer()
        .hover(move |style| style.bg(roles.empty))
        .active(move |style| style.bg(roles.selection))
        .child(pattern(&CLOSE, roles.ink_muted))
        .test_support()
        .into_any_element()
}

fn title_strip(skin: &Skin) -> Div {
    let roles = &skin.roles;
    div()
        .flex_none()
        .h(px(match roles.style {
            Style::Mac => mac::TITLE,
            Style::Win95 | Style::Fosfor => HEIGHT,
        }))
        .flex()
        .items_center()
        .text_color(roles.title_ink)
        .strong(skin)
        .map(|this| match roles.style {
            Style::Win95 => this,
            Style::Mac => this
                .relative()
                .bg(roles.title_from)
                .border_b_1()
                .border_color(roles.edge_dark),
            Style::Fosfor => this.border_b_1().border_color(roles.edge_dark),
        })
}

// ----- Windows 95 ve Fosfor -----

const MINIMIZE: [&str; 9] = [
    ".........",
    ".........",
    ".........",
    ".........",
    ".........",
    ".........",
    ".........",
    ".XXXXXX..",
    ".XXXXXX..",
];
const MAXIMIZE: [&str; 9] = [
    "XXXXXXXXX",
    "XXXXXXXXX",
    "X.......X",
    "X.......X",
    "X.......X",
    "X.......X",
    "X.......X",
    "X.......X",
    "XXXXXXXXX",
];
const CLOSE: [&str; 9] = [
    ".........",
    "XX....XX.",
    ".XX..XX..",
    "..XXXX...",
    "...XX....",
    "..XXXX...",
    ".XX..XX..",
    "XX....XX.",
    ".........",
];

fn caption(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    glyph: &'static [&'static str; 9],
    roles: &Roles,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let roles = *roles;
    let pixels = glyph.iter().enumerate().flat_map(move |(y, row)| {
        row.bytes()
            .enumerate()
            .filter(|(_, kind)| *kind == b'X')
            .map(move |(x, _)| {
                div()
                    .absolute()
                    .left(px(6. + x as f32))
                    .top(px(5. + y as f32))
                    .size(px(1.))
                    .bg(roles.ink)
            })
    });
    title_button(id, label, on_click)
        .relative()
        .w(px(22.))
        .bg(roles.surface)
        .raised(&roles)
        .active(move |style| style.pushed(&roles))
        .children(pixels)
        .test_support()
        .into_any_element()
}

pub(super) fn title_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .role(Role::Button)
        .aria_label(label)
        .flex_none()
        .h(px(20.))
        // Başlık çubuğu pencereyi sürüklemeye başlamasın.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| on_click(window, cx))
}
