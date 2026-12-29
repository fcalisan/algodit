//! Açılır liste. Açık olup olmadığını kendisi bilir.

use std::rc::Rc;

use gpui_kit::{
    Anchor, App, Bounds, Div, InteractiveElement as _, IntoElement, KeyBinding, MouseButton,
    ParentElement as _, Pixels, RenderOnce, Rgba, Role, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, actions, anchored,
    base::ElementExt as _, deferred, div, point, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{bevel::Bevel as _, controls::swatch, mac},
    theme::{ActiveSkin as _, Lettering as _, Skin, Style},
};

actions!(acilir_liste, [CloseList]);

const CONTEXT: &str = "AcilirListe";
const ROW: f32 = 28.;
const MAX_HEIGHT: f32 = 240.;

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", CloseList, Some(CONTEXT))]);
}

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Dropdown {
    id: SharedString,
    label: SharedString,
    items: Vec<(SharedString, Option<Rgba>)>,
    selected: Vec<usize>,
    multiple: bool,
    on_pick: PickHandler,
}

/// `label` ekran okuyucu içindir; seçim `on_pick` ile bildirilir.
pub fn dropdown(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Dropdown {
    Dropdown {
        id: id.into(),
        label: label.into(),
        items: Vec::new(),
        selected: Vec::new(),
        multiple: false,
        on_pick: Rc::new(on_pick),
    }
}

impl Dropdown {
    pub fn item(mut self, name: impl Into<SharedString>) -> Self {
        self.items.push((name.into(), None));
        self
    }

    pub fn items(mut self, names: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.items
            .extend(names.into_iter().map(|name| (name.into(), None)));
        self
    }

    pub fn tagged(mut self, items: impl IntoIterator<Item = (SharedString, Rgba)>) -> Self {
        self.items
            .extend(items.into_iter().map(|(name, color)| (name, Some(color))));
        self
    }

    pub fn selected(mut self, index: Option<usize>) -> Self {
        self.selected = index.into_iter().collect();
        self
    }

    /// Birden çok seçim: tıklanan seçenek açılıp kapanır, liste açık kalır.
    pub fn multiple(mut self, selected: Vec<usize>) -> Self {
        self.selected = selected;
        self.multiple = true;
        self
    }

    fn text(&self) -> SharedString {
        let names: Vec<_> = self
            .selected
            .iter()
            .filter_map(|index| self.items.get(*index))
            .map(|(name, _)| name.as_ref())
            .collect();
        names.join(", ").into()
    }
}

#[derive(Default)]
struct ListState {
    open: bool,
    bounds: Bounds<Pixels>,
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ListState::default());
        let ListState { open, bounds } = *state.read(cx);
        let skin = cx.skin();
        let roles = skin.roles;
        let text = self.text();
        let color = match self.selected[..] {
            [index] => self.items.get(index).and_then(|(_, color)| *color),
            _ => None,
        };
        let set_open = {
            let state = state.clone();
            move |open: bool, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.open = open;
                    cx.notify();
                });
            }
        };

        let arrow = if roles.style == Style::Mac {
            div().flex_none().pr(px(8.)).child(mac::arrow(roles.ink))
        } else {
            self::arrow(skin)
        };
        let field = div()
            .id(self.id.clone())
            .role(Role::ComboBox)
            .aria_label(format!("{}: {text}", self.label))
            .aria_expanded(open)
            .tab_index(0)
            .size_full()
            .p(px(2.))
            .flex()
            .items_center()
            .bg(roles.field)
            .text_color(roles.ink)
            .sunken(&roles)
            .when(roles.style == Style::Mac, |this| this.popup(&roles))
            .cursor_pointer()
            .focus_visible(|style| style.bg(roles.empty))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .children(color.map(|color| swatch(color, cx)))
                    .child(div().min_w_0().truncate().child(text)),
            )
            .child(arrow)
            .on_click({
                let set_open = set_open.clone();
                move |_, _, cx| {
                    cx.stop_propagation();
                    set_open(!open, cx);
                }
            })
            .on_key_down({
                // Kapalıyken de ok tuşları seçimi değiştirir.
                let on_pick = self.on_pick.clone();
                let (count, multiple) = (self.items.len(), self.multiple);
                let current = self.selected.first().copied();
                move |event, window, cx| {
                    let next = match (event.keystroke.key.as_str(), current) {
                        _ if multiple => return,
                        ("down", None) => 0,
                        ("down", Some(index)) => index + 1,
                        ("up", Some(index)) if index > 0 => index - 1,
                        _ => return,
                    };
                    cx.stop_propagation();
                    if next < count {
                        on_pick(next, window, cx);
                    }
                }
            })
            .on_prepaint({
                let state = state.clone();
                move |bounds, _, cx| state.update(cx, |state, _| state.bounds = bounds)
            })
            .test_support();

        div()
            .h(px(skin.shape.control))
            .min_w_0()
            .when(open, |this| {
                let (close, close_key) = (set_open.clone(), set_open.clone());
                let backdrop = div().size_full().occlude().on_mouse_down(
                    MouseButton::Left,
                    move |_, _, cx| {
                        cx.stop_propagation();
                        close(false, cx);
                    },
                );
                let view = window.viewport_size();
                let list = self.list(bounds, set_open, cx);
                this.key_context(CONTEXT)
                    .on_action(move |_: &CloseList, _, cx| close_key(false, cx))
                    .child(
                        deferred(
                            anchored()
                                .position(point(px(0.), px(0.)))
                                .child(div().w(view.width).h(view.height).child(backdrop)),
                        )
                        .with_priority(1),
                    )
                    .child(
                        deferred(anchored().attach(bounds, Anchor::BottomLeft).child(list))
                            .with_priority(2),
                    )
            })
            .child(field)
    }
}

/// Kutunun sağındaki ok; Windows 95'te kabarık bir düğmedir.
fn arrow(skin: &Skin) -> Div {
    let roles = skin.roles;
    div()
        .flex_none()
        .w(px(22.))
        .h_full()
        .when(roles.style == Style::Win95, |this| {
            this.bg(roles.surface).raised(&roles)
        })
        .relative()
        .children((0..4).map(|row| {
            div()
                .absolute()
                .left(px(7. + row as f32))
                .top(px((skin.shape.control - 4.) / 2. - 2. + row as f32))
                .w(px(7. - 2. * row as f32))
                .h(px(1.))
                .bg(roles.ink)
        }))
}

impl Dropdown {
    fn list(
        &self,
        field: Bounds<Pixels>,
        set_open: impl Fn(bool, &mut App) + Clone + 'static,
        cx: &App,
    ) -> Stateful<Div> {
        let skin = cx.skin();
        let roles = skin.roles;
        let rows = self.items.iter().enumerate().map(|(index, (name, color))| {
            let chosen = self.selected.contains(&index);
            let (on_pick, set_open, multiple) =
                (self.on_pick.clone(), set_open.clone(), self.multiple);
            div()
                .id((self.id.clone(), index))
                .role(Role::ListBoxOption)
                .aria_label(name.clone())
                .aria_selected(chosen)
                .flex_none()
                .h(px(ROW))
                .px(px(8.))
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .map(|this| match roles.style {
                    // Menüde seçili olan işaretlidir, renk yalnızca farenin altındadır.
                    Style::Mac => this
                        .child(
                            div()
                                .flex_none()
                                .w(px(12.))
                                .when(chosen, |this| this.child(mac::tick(roles.ink))),
                        )
                        .hover(|style| style.bg(roles.selection)),
                    _ if chosen => this.bg(roles.selection).text_color(roles.selection_ink),
                    _ => this.hover(|style| style.bg(roles.empty)),
                })
                .children(color.map(|color| swatch(color, cx)))
                .child(div().min_w_0().truncate().child(name.clone()))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    if !multiple {
                        set_open(false, cx);
                    }
                    on_pick(index, window, cx);
                })
                .test_support()
        });
        div()
            .id((self.id.clone(), usize::MAX))
            .role(Role::ListBox)
            .aria_label(self.label.clone())
            .occlude()
            .min_w(field.size.width)
            .max_w(px(360.))
            .max_h(px(MAX_HEIGHT))
            .overflow_y_scroll()
            .p(px(2.))
            .flex()
            .flex_col()
            .bg(roles.field)
            .text_color(roles.ink)
            .plain(skin)
            .border_1()
            .border_color(roles.ink)
            .when(roles.style == Style::Mac, |this| this.floating(&roles))
            .children(rows)
    }
}
