//! Pencere çerçevesi, sekmeler ve durum çubuğu.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::button,
        mac,
        title_bar::{child_title, main_title},
    },
    theme::{ActiveSkin as _, Lettering as _, Roles, Style},
};

/// Gerçek pencerenin dışı. Çocuklar başlık çubuğunun altına dizilir. `name`
/// yoksa ana penceredir.
pub fn window_frame(
    name: Option<SharedString>,
    cx: &App,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui_kit::Div {
    let skin = cx.skin();
    let roles = skin.roles;
    div()
        .size_full()
        .flex()
        .flex_col()
        .p(edge_width(&roles))
        .bg(roles.surface)
        .text_color(roles.ink)
        .plain(skin)
        .raised(&roles)
        .child(main_title(name, Box::new(on_close), skin))
}

/// Pencere kenarının kalınlığı.
pub fn edge_width(roles: &Roles) -> Pixels {
    match roles.style {
        Style::Win95 => px(4.),
        Style::Mac | Style::Fosfor => px(1.),
    }
}

/// Ana pencerenin içinde açılan pencere. Çocuklar başlığın altına dizilir.
pub fn child_window(
    title: impl Into<SharedString>,
    cx: &App,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui_kit::Div {
    let skin = cx.skin();
    let roles = skin.roles;
    div()
        .flex()
        .flex_col()
        .p(edge_width(&roles))
        .bg(roles.surface)
        .floating(&roles)
        .child(child_title(title.into(), Some(Box::new(on_close)), skin))
}

/// Silmeden önce sorulan pencere.
pub fn confirm_delete(
    title: &'static str,
    message: String,
    cx: &App,
    on_cancel: impl Fn(&mut Window, &mut App) + Clone + 'static,
    on_delete: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui_kit::Div {
    let cancel = on_cancel.clone();
    let buttons = div()
        .flex()
        .justify_end()
        .gap_2()
        .child(button("vazgec", "Vazgeç").on_click(move |_, window, cx| cancel(window, cx)))
        .child(
            button("sil-onay", "Sil")
                .primary()
                .on_click(move |_, window, cx| on_delete(window, cx)),
        );
    child_window(title, cx, on_cancel).w(px(440.)).child(
        div()
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(cx.skin().pad())
            .child(message)
            .child(buttons),
    )
}

/// Sekme sayfası: üstte sekmeler, altında kabartmalı içerik.
pub fn tab_page(tabs: Vec<AnyElement>, content: AnyElement, cx: &App) -> impl IntoElement + use<> {
    let skin = cx.skin();
    let roles = skin.roles;
    let strip = match roles.style {
        Style::Mac => mac::menu_bar(tabs, &roles),
        Style::Win95 | Style::Fosfor => div()
            .flex_none()
            .mb(px(-2.))
            .h(px(42.))
            .px(px(10.))
            .flex()
            .items_end()
            .joined(&roles)
            .children(tabs),
    };
    let page = div()
        .flex_1()
        .min_h_0()
        .p(skin.pad())
        .flex()
        .flex_col()
        .map(|this| match roles.style {
            Style::Win95 => this.raised(&roles),
            Style::Mac => this,
            Style::Fosfor => this.border_t_1().border_color(roles.edge_dark),
        })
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
    let skin = cx.skin();
    let roles = skin.roles;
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
        .when(selected, |this| this.strong(skin))
        .map(|this| match roles.style {
            Style::Win95 => this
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
                ),
            // Menü adı: açık olan ters renktedir.
            Style::Mac => this
                .h_full()
                .mb_0()
                .px(px(11.))
                .strong(skin)
                .bg(if selected { roles.ink } else { roles.field })
                .text_color(if selected { roles.field } else { roles.ink })
                .when(!selected, |this| {
                    this.hover(move |style| style.bg(roles.empty))
                }),
            Style::Fosfor => this
                .border_t_1()
                .border_l_1()
                .border_r_1()
                .border_color(roles.edge_dark),
        })
        .child(label)
        .on_click(move |_, window, cx| on_click(window, cx))
        .test_support()
        .into_any_element()
}

/// Durum çubuğu; `danger` ise ilk göz hata rengindedir.
pub fn status_bar(cells: Vec<SharedString>, danger: bool, cx: &App) -> impl IntoElement + use<> {
    let skin = cx.skin();
    let roles = skin.roles;
    let last = cells.len().saturating_sub(1);
    div()
        .flex_none()
        .flex()
        .map(|this| match roles.style {
            Style::Win95 => this.mt(px(4.)).gap(px(3.)),
            // Finder penceresindeki bilgi satırı gibi.
            Style::Mac => this
                .px(px(7.))
                .bg(roles.title_from)
                .border_t_1()
                .border_color(roles.edge_dark)
                .text_size(px(skin.font.size_small)),
            Style::Fosfor => this.border_t_1().border_color(roles.edge_dark),
        })
        .children(cells.into_iter().enumerate().map(|(index, text)| {
            div()
                .flex_1()
                .min_w_0()
                .px(px(9.))
                .py(px(5.))
                .truncate()
                .map(|this| match roles.style {
                    Style::Win95 => this.grooved(&roles),
                    Style::Mac if index == 0 => this,
                    Style::Mac if index == last => this.text_right(),
                    Style::Mac => this.text_center(),
                    Style::Fosfor if index > 0 => this.border_l_1().border_color(roles.edge_dark),
                    Style::Fosfor => this,
                })
                .when(danger && index == 0, |this| this.text_color(roles.danger))
                .child(text)
        }))
}
