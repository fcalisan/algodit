//! Klasik Mac'in çizimleri: çizgili başlık, menü çubuğu, çarpılı onay kutusu
//! ve gri dokusu. Yalnızca `Style::Mac` olan parçalar çağırır.

use gpui_kit::{
    AnyElement, Background, Div, IntoElement, ParentElement as _, Rgba, SharedString, Styled as _,
    canvas, checkerboard, div, fill, linear_color_stop, linear_gradient, point,
    prelude::FluentBuilder as _, px, size,
};

use crate::{
    components::{
        bevel::Bevel as _,
        pixel::{logo, pattern},
        title_bar::{OnClick, title_button},
    },
    theme::{Lettering as _, Roles, Skin},
};

/// Başlık çubuğunun yüksekliği.
pub const TITLE: f32 = 23.;
/// Menü çubuğunun yüksekliği.
pub const MENU: f32 = 25.;
/// Başlıktaki kutu; çizgiler de bu yüksekliktedir.
const BOX: f32 = 11.;
/// Çizgiler arası.
const STRIPE: f32 = 2.;
/// Onay kutusu.
pub const CHECK: f32 = 14.;

// ----- Başlık çubuğu -----

/// Çizgili başlık: solda kapatma kutusu, ortada ad, sağda öteki kutular.
pub fn title(
    bar: Div,
    name: impl IntoElement,
    left: Option<AnyElement>,
    right: Vec<AnyElement>,
    roles: &Roles,
) -> Div {
    let boxes = |boxes: Vec<AnyElement>| {
        div()
            .flex()
            .px(px(2.))
            .gap(px(4.))
            .bg(roles.title_from)
            .children(boxes)
    };
    // İki yan eşit genişlikte olduğu için ad ortada durur.
    let side = || div().relative().flex_1().min_w(px(36.)).px(px(8.)).flex();
    bar.child(stripes(roles.edge_soft))
        .child(side().children(left.map(|close| boxes(vec![close]))))
        .child(patch(name, roles))
        .child(
            side()
                .justify_end()
                .when(!right.is_empty(), |this| this.child(boxes(right))),
        )
}

/// Kanban sütununun başlığı: yeni işin gideceği sütun etkin pencere gibi
/// çizgilidir, ötekiler düzdür.
pub fn lane_title(name: SharedString, count: String, is_target: bool, skin: &Skin) -> Div {
    let roles = &skin.roles;
    div()
        .relative()
        .flex_none()
        .h(px(TITLE))
        .flex()
        .items_center()
        .justify_center()
        .bg(if is_target {
            roles.title_from
        } else {
            roles.surface
        })
        .border_b_1()
        .border_color(roles.edge_dark)
        .text_color(if is_target {
            roles.title_ink
        } else {
            roles.ink_muted
        })
        .strong(skin)
        .when(is_target, |this| this.child(stripes(roles.edge_soft)))
        .child(
            div()
                .relative()
                .max_w_full()
                .px(px(8.))
                .flex()
                .gap(px(6.))
                .when(is_target, |this| this.bg(roles.title_from))
                .child(div().min_w_0().truncate().child(name))
                .child(
                    div()
                        .flex_none()
                        .text_color(roles.ink_muted)
                        .child(format!("({count})")),
                ),
        )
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

/// Başlıktaki küçük kutu; `mark` içindeki çizimdir.
pub fn title_box(
    id: &'static str,
    label: &'static str,
    mark: Option<Div>,
    roles: &Roles,
    on_click: OnClick,
) -> AnyElement {
    use gpui_kit::{StatefulInteractiveElement as _, TestSupportExt as _};
    let roles = *roles;
    title_button(id, label, on_click)
        .flex()
        .items_center()
        .child(
            div()
                .size(px(BOX))
                .border_1()
                .border_color(roles.accent_idle)
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(roles.edge_soft, 0.),
                    linear_color_stop(roles.field, 1.),
                ))
                .children(mark.map(|mark| mark.border_color(roles.accent_idle))),
        )
        .active(move |style| style.bg(roles.selection))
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

// ----- Menü çubuğu -----

/// Sekmeler menü çubuğu gibi dizilir; elma yerine başak durur.
pub fn menu_bar(tabs: Vec<AnyElement>, roles: &Roles) -> Div {
    div()
        .flex_none()
        .h(px(MENU))
        .px(px(10.))
        .flex()
        .bg(roles.field)
        .border_b_1()
        .border_color(roles.edge_dark)
        .child(div().h_full().pr(px(8.)).flex().items_center().child(logo(
            16.,
            roles.ink,
            roles.growth_light,
            roles,
        )))
        .children(tabs)
}

// ----- Küçük parçalar -----

/// Kutunun köşelerini birleştiren çarpı.
pub fn cross(color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let side = f32::from(bounds.size.width) as u32;
            let mut dot = |x: u32, y: u32| {
                let at = bounds.origin + point(px(x as f32), px(y as f32));
                let dot = gpui_kit::Bounds::new(at, size(px(1.), px(1.)));
                window.paint_quad(fill(dot, color));
            };
            for step in 1..side - 1 {
                dot(step, step);
                dot(side - 1 - step, step);
            }
        },
    )
    .size_full()
}

/// Açılır listenin ok ucu.
pub fn arrow(color: Rgba) -> impl IntoElement {
    const ARROW: [&str; 6] = [
        "XXXXXXXXXXX",
        ".XXXXXXXXX.",
        "..XXXXXXX..",
        "...XXXXX...",
        "....XXX....",
        ".....X.....",
    ];
    pattern(&ARROW, color)
}

/// Menüde seçili satırın işareti.
pub fn tick(color: Rgba) -> impl IntoElement {
    const TICK: [&str; 9] = [
        "........X",
        ".......XX",
        "......XX.",
        "X.....XX.",
        "XX...XX..",
        ".XX..XX..",
        ".XXXXX...",
        "..XXX....",
        "...X.....",
    ];
    pattern(&TICK, color)
}

/// Adı kenar çizgisinin üstünde duran grup.
pub fn group(title: &'static str, skin: &Skin) -> Div {
    let roles = &skin.roles;
    div()
        .relative()
        .mt(px(8.))
        .pt(px(6.))
        .grooved(roles)
        .rounded(px(3.))
        .child(
            div()
                .absolute()
                .top(px(-10.))
                .left(px(10.))
                .px(px(6.))
                .bg(roles.surface)
                .strong(skin)
                .child(title),
        )
}

/// Klasik Mac masaüstünün gri dokusu.
pub fn gray(roles: &Roles) -> Background {
    checkerboard(roles.edge_shade, 1.)
}
