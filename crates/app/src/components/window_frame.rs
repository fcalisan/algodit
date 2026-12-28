//! Pencere çerçevesi: başlık çubuğu, sekmeler ve durum çubuğu.

use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, linear_color_stop, linear_gradient,
    prelude::FluentBuilder as _, px,
};

use crate::{
    components::{bevel::Bevel as _, pixel::logo},
    theme::{ActiveSkin as _, Roles},
};

/// Pencerenin dışı. Çocuklar başlık çubuğunun altına dizilir.
pub fn window_frame(cx: &App) -> gpui_kit::Div {
    let skin = cx.skin();
    let roles = skin.roles;
    div()
        .size_full()
        .flex()
        .flex_col()
        .p(px(4.))
        .bg(roles.surface)
        .text_color(roles.ink)
        .text_size(px(skin.font.size))
        .font_family(skin.font.family.clone())
        .raised(&roles)
        .child(title_bar(&roles))
}

fn title_bar(roles: &Roles) -> impl IntoElement + use<> {
    let gradient = linear_gradient(
        90.,
        linear_color_stop(roles.title_from, 0.),
        linear_color_stop(roles.title_to, 1.),
    );
    div()
        .id("baslik")
        .flex_none()
        .h(px(28.))
        .px(px(5.))
        .flex()
        .items_center()
        .gap(px(7.))
        .bg(gradient)
        .text_color(roles.title_ink)
        .font_weight(FontWeight::BOLD)
        .on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count == 2 {
                window.zoom_window();
            } else {
                window.start_window_move();
            }
        })
        .child(logo(16., roles.title_ink, roles.growth_light, roles))
        .child(div().flex_1().child("Algodit"))
        .child(
            div()
                .flex()
                .child(caption_button(
                    "kucult",
                    "Küçült",
                    &MINIMIZE,
                    roles,
                    |window, _| {
                        window.minimize_window();
                    },
                ))
                .child(caption_button(
                    "buyut",
                    "Büyüt",
                    &MAXIMIZE,
                    roles,
                    |window, _| {
                        window.zoom_window();
                    },
                ))
                .child(div().w(px(3.)))
                .child(caption_button(
                    "kapat",
                    "Kapat",
                    &CLOSE,
                    roles,
                    |window, _| {
                        window.remove_window();
                    },
                )),
        )
}

/// Ana pencerenin içinde açılan pencere. Çocuklar başlığın altına dizilir.
pub fn child_window(
    title: impl Into<SharedString>,
    cx: &App,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui_kit::Div {
    let roles = cx.skin().roles;
    div()
        .flex()
        .flex_col()
        .p(px(4.))
        .bg(roles.surface)
        .raised(&roles)
        .child(
            div()
                .flex_none()
                .h(px(28.))
                .px(px(5.))
                .flex()
                .items_center()
                .gap_2()
                .bg(roles.title_from)
                .text_color(roles.title_ink)
                .font_weight(FontWeight::BOLD)
                .child(div().flex_1().min_w_0().truncate().child(title.into()))
                .child(small_close("pencere-kapat", "Kapat", cx, on_close)),
        )
}

/// Küçük çarpı düğmesi.
pub fn small_close(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    cx: &App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    caption_button(id, label, &CLOSE, &cx.skin().roles, on_click)
}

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

fn caption_button(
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
    div()
        .id(id.into())
        .role(Role::Button)
        .aria_label(label)
        .relative()
        .flex_none()
        .w(px(22.))
        .h(px(20.))
        .bg(roles.surface)
        .raised(&roles)
        .active(move |style| style.sunken(&roles))
        // Başlık çubuğu pencereyi sürüklemeye başlamasın.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| on_click(window, cx))
        .children(pixels)
        .test_support()
        .into_any_element()
}

/// Sekme sayfası: üstte sekmeler, altında kabartmalı içerik.
pub fn tab_page(tabs: Vec<AnyElement>, content: AnyElement, cx: &App) -> impl IntoElement + use<> {
    let skin = cx.skin();
    let roles = skin.roles;
    let strip = div()
        .flex_none()
        .mb(px(-2.))
        .h(px(42.))
        .px(px(10.))
        .flex()
        .items_end()
        .children(tabs);
    let page = div()
        .flex_1()
        .min_h_0()
        .p(skin.pad())
        .flex()
        .flex_col()
        .raised(&roles)
        .child(content);
    // Ters sıra: sekmeler sayfadan sonra çizilir ve üst kenarını örter.
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col_reverse()
        .child(page)
        .child(strip)
}

pub fn tab(
    id: &'static str,
    label: &'static str,
    selected: bool,
    cx: &App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let roles = cx.skin().roles;
    // Seçili sekme öne gelir ve sayfanın üst kenarını örter.
    let edge = |color| div().absolute().bg(color);
    div()
        .id(id)
        .role(Role::Tab)
        .aria_label(label)
        .aria_selected(selected)
        .relative()
        .h(px(if selected { 32. } else { 28. }))
        .mb(px(if selected { 0. } else { 2. }))
        .px(px(18.))
        .flex()
        .items_center()
        .bg(roles.surface)
        .cursor_pointer()
        .when(selected, |this| this.font_weight(FontWeight::BOLD))
        .child(
            edge(roles.edge_light)
                .top_0()
                .left(px(2.))
                .right(px(2.))
                .h(px(1.)),
        )
        .child(
            edge(roles.edge_light)
                .top(px(2.))
                .left_0()
                .bottom_0()
                .w(px(1.)),
        )
        .child(edge(roles.edge_light).top(px(1.)).left(px(1.)).size(px(1.)))
        .child(edge(roles.edge_dark).top(px(1.)).right(px(1.)).size(px(1.)))
        .child(
            edge(roles.edge_dark)
                .top(px(2.))
                .right_0()
                .bottom_0()
                .w(px(1.)),
        )
        .child(
            edge(roles.edge_shade)
                .top(px(2.))
                .right(px(1.))
                .bottom_0()
                .w(px(1.)),
        )
        .child(label)
        .on_click(move |_, window, cx| on_click(window, cx))
        .test_support()
        .into_any_element()
}

/// Durum çubuğu; `danger` ise ilk göz hata rengindedir.
pub fn status_bar(cells: Vec<SharedString>, danger: bool, cx: &App) -> impl IntoElement + use<> {
    let roles = cx.skin().roles;
    div()
        .flex_none()
        .mt(px(4.))
        .flex()
        .gap(px(3.))
        .children(cells.into_iter().enumerate().map(|(index, text)| {
            div()
                .flex_1()
                .min_w_0()
                .px(px(9.))
                .py(px(5.))
                .truncate()
                .grooved(&roles)
                .when(danger && index == 0, |this| this.text_color(roles.danger))
                .child(text)
        }))
}
