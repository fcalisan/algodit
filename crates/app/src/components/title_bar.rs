//! Başlık çubuğu ve düğmeleri. Windows 95'te ve Fosfor'da ad solda, düğmeler
//! sağdadır. Klasik Mac'te çizgilidir: ad ortada, kapatma kutusu solda.

use gpui_kit::{
    AnyElement, App, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Rgba, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, canvas, div, fill, linear_color_stop,
    linear_gradient, point, prelude::FluentBuilder as _, px, size,
};

use crate::{
    components::{bevel::Bevel as _, pixel::logo},
    theme::{ActiveSkin as _, Roles, Style},
};

const HEIGHT: f32 = 28.;
/// Klasik Mac'in başlık kutusu; çizgiler de bu yüksekliktedir.
const BOX: f32 = 13.;
/// Çizgiler arası.
const STRIPE: f32 = 2.;

type OnClick = Box<dyn Fn(&mut Window, &mut App)>;

/// Ana pencerenin başlığı: pencere buradan sürüklenir.
pub fn main_title(roles: &Roles) -> impl IntoElement + use<> {
    let bar = bar(roles)
        .id("baslik")
        .on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count == 2 {
                window.zoom_window();
            } else {
                window.start_window_move();
            }
        });
    let logo = logo(16., roles.title_ink, roles.growth_light, roles);
    let minimize: OnClick = Box::new(|window, _| window.minimize_window());
    let zoom: OnClick = Box::new(|window, _| window.zoom_window());
    let close: OnClick = Box::new(|window, _| window.remove_window());
    match roles.style {
        Style::Win95 | Style::Fosfor => bar
            .px(px(5.))
            .gap(px(7.))
            .bg(linear_gradient(
                90.,
                linear_color_stop(roles.title_from, 0.),
                linear_color_stop(roles.title_to, 1.),
            ))
            .child(logo)
            .child(div().flex_1().child("Algodit"))
            .child(
                div()
                    .flex()
                    .child(caption("kucult", "Küçült", &MINIMIZE, roles, minimize))
                    .child(caption("buyut", "Büyüt", &MAXIMIZE, roles, zoom))
                    .child(div().w(px(3.)))
                    .child(caption("kapat", "Kapat", &CLOSE, roles, close)),
            ),
        Style::Mac => {
            let name = div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(logo)
                .child("Algodit");
            let line = |div: Div| div.border_color(roles.title_ink);
            bar.child(stripes(roles.title_ink))
                .child(side(roles).child(mac_box("kapat", "Kapat", None, roles, close)))
                .child(patch(name, roles))
                .child(
                    side(roles)
                        .justify_end()
                        .child(mac_box(
                            "kucult",
                            "Küçült",
                            Some(line(div().mt(px(4.)).w_full().h(px(3.)).border_y_1())),
                            roles,
                            minimize,
                        ))
                        .child(mac_box(
                            "buyut",
                            "Büyüt",
                            Some(line(div().size(px(7.)).border_r_1().border_b_1())),
                            roles,
                            zoom,
                        )),
                )
        }
    }
}

/// İçeride açılan pencerenin başlığı; `on_close` yoksa kapatma düğmesi olmaz.
pub fn child_title(
    name: SharedString,
    on_close: Option<OnClick>,
    roles: &Roles,
) -> impl IntoElement + use<> {
    let bar = bar(roles);
    let (id, label) = ("pencere-kapat", "Kapat");
    match roles.style {
        Style::Win95 | Style::Fosfor => bar
            .px(px(if on_close.is_some() { 5. } else { 7. }))
            .gap_2()
            .bg(roles.title_from)
            .child(div().flex_1().min_w_0().truncate().child(name))
            .children(on_close.map(|close| caption(id, label, &CLOSE, roles, close))),
        Style::Mac => bar
            .child(stripes(roles.title_ink))
            .child(
                side(roles).children(on_close.map(|close| mac_box(id, label, None, roles, close))),
            )
            .child(patch(div().truncate().child(name), roles))
            .child(side(roles)),
    }
}

/// Küçük çarpı düğmesi.
pub fn small_close(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    cx: &App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    caption(id, label, &CLOSE, &cx.skin().roles, on_click)
}

fn bar(roles: &Roles) -> Div {
    div()
        .flex_none()
        .h(px(HEIGHT))
        .flex()
        .items_center()
        .text_color(roles.title_ink)
        .font_weight(FontWeight::BOLD)
        .map(|this| match roles.style {
            Style::Win95 => this,
            Style::Mac => this
                .relative()
                .bg(roles.title_from)
                .border_b_1()
                .border_color(roles.title_ink),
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

fn title_button(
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

// ----- Klasik Mac -----

/// Başlığın sol ve sağ yanı; eşit genişlikte oldukları için ad ortada durur.
fn side(roles: &Roles) -> Div {
    div()
        .relative()
        .flex_1()
        .min_w(px(40.))
        .px(px(5.))
        .flex()
        .text_color(roles.title_ink)
}

/// Çizgileri kesen zemin.
fn patch(content: impl IntoElement, roles: &Roles) -> Div {
    div()
        .relative()
        .min_w_0()
        .px(px(8.))
        .bg(roles.title_from)
        .child(content)
}

/// Küçük kare; `mark` içindeki çizgidir.
fn mac_box(
    id: &'static str,
    label: &'static str,
    mark: Option<Div>,
    roles: &Roles,
    on_click: OnClick,
) -> AnyElement {
    let roles = *roles;
    title_button(id, label, on_click)
        .px(px(3.))
        .flex()
        .items_center()
        .bg(roles.title_from)
        .child(
            div()
                .size(px(BOX))
                .border_1()
                .border_color(roles.title_ink)
                .children(mark),
        )
        .active(move |style| style.bg(roles.empty))
        .test_support()
        .into_any_element()
}

fn stripes(color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let top = ((f32::from(bounds.size.height) - BOX) / 2.).floor();
            let line = size(bounds.size.width - px(4.), px(1.));
            for index in 0..=(BOX / STRIPE) as u32 {
                let at = bounds.origin + point(px(2.), px(top + index as f32 * STRIPE));
                window.paint_quad(fill(gpui_kit::Bounds::new(at, line), color));
            }
        },
    )
    .absolute()
    .inset_0()
}
