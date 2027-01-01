//! Sağ tıklayınca açılan menü. Farenin yanında durur, klavyeyle de gezilir.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, AppContext as _, ClickEvent, Context, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyBinding, KeyDownEvent, MouseDownEvent,
    ParentElement as _, Pixels, Point, Render, Rgba, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _, Window,
    actions, anchored, deferred, div, point, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{bevel::Bevel as _, controls::swatch, mac, pixel::pattern},
    theme::{ActiveSkin as _, Lettering as _, Style},
};

actions!(sag_tik_menusu, [CloseMenu]);

const CONTEXT: &str = "SagTikMenusu";
const ROW: f32 = 28.;
const MIN_WIDTH: f32 = 170.;
const MAX_WIDTH: f32 = 320.;
const MAX_HEIGHT: f32 = 420.;
const MARGIN: f32 = 4.;
/// Alt listesi olan satırın sağındaki ok.
const MORE: [&str; 7] = ["X...", "XX..", "XXX.", "XXXX", "XXX.", "XX..", "X..."];

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", CloseMenu, Some(CONTEXT))]);
}

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
enum Action {
    Run(Act),
    /// Menünün yerine açılan liste.
    Open(Vec<Entry>),
}

#[derive(Clone)]
pub struct Item {
    label: SharedString,
    color: Option<Rgba>,
    ticked: bool,
    disabled: bool,
    action: Action,
}

#[derive(Clone)]
pub enum Entry {
    Item(Item),
    /// Grupları ayıran çizgi.
    Line,
}

impl From<Item> for Entry {
    fn from(item: Item) -> Self {
        Self::Item(item)
    }
}

pub fn item(label: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Item {
    Item::new(label, Action::Run(Rc::new(act)))
}

/// Seçilince kendi listesini açar. Liste boşsa seçilemez.
pub fn more(label: impl Into<SharedString>, items: impl IntoIterator<Item = Item>) -> Item {
    let entries: Vec<_> = items.into_iter().map(Entry::Item).collect();
    let is_empty = entries.is_empty();
    Item::new(label, Action::Open(entries)).disabled(is_empty)
}

impl Item {
    fn new(label: impl Into<SharedString>, action: Action) -> Self {
        Self {
            label: label.into(),
            color: None,
            ticked: false,
            disabled: false,
            action,
        }
    }

    pub fn ticked(mut self, ticked: bool) -> Self {
        self.ticked = ticked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn tagged(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }
}

pub struct Menu {
    at: Point<Pixels>,
    /// Alt listenin adı.
    title: Option<SharedString>,
    entries: Vec<Entry>,
    /// Farenin ya da ok tuşlarının üstünde durduğu satır.
    current: Option<usize>,
    focus: FocusHandle,
    /// Menüden önce odakta olan.
    before: Option<FocusHandle>,
    on_close: Act,
    _blur: Subscription,
}

impl Menu {
    /// Menüyü `at` noktasında açar. `on_close` onu ekrandan kaldırmalıdır.
    pub fn open(
        at: Point<Pixels>,
        entries: Vec<Entry>,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        // Yoksa tıklanan liste odağı menüden geri alır, menü de kapanırdı.
        window.prevent_default();
        let before = window.focused(cx);
        cx.new(|cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            Self {
                at,
                title: None,
                entries,
                current: None,
                _blur: cx.on_blur(&focus, window, Self::close),
                focus,
                before,
                on_close: Rc::new(on_close),
            }
        })
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Odak başka yere geçtiyse geri alınmaz.
        if self.focus.is_focused(window)
            && let Some(before) = self.before.take()
        {
            window.focus(&before, cx);
        }
        // Menüyü tutan ekran şu an değişmekte olabilir.
        let on_close = self.on_close.clone();
        window.defer(cx, move |window, cx| on_close(window, cx));
    }

    fn pick(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Entry::Item(item)) = self.entries.get(index).filter(|entry| is_open(entry)) else {
            return;
        };
        match item.action.clone() {
            Action::Open(entries) => {
                self.title = Some(item.label.clone());
                self.entries = entries;
                self.current = None;
                cx.notify();
            }
            Action::Run(act) => {
                // Önce menü kapanır: açılan pencere odağı ondan sonra alır.
                self.close(window, cx);
                window.defer(cx, move |window, cx| act(window, cx));
            }
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        cx.stop_propagation();
        let open = |index: &usize| is_open(&self.entries[*index]);
        let count = self.entries.len();
        let next = match (event.keystroke.key.as_str(), self.current) {
            ("down", current) => (current.map_or(0, |index| index + 1)..count).find(open),
            ("up", current) => (0..current.unwrap_or(count)).rev().find(open),
            ("enter" | "space", Some(index)) => return self.pick(index, window, cx),
            _ => return,
        };
        self.current = next.or(self.current);
        cx.notify();
    }

    fn row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let roles = cx.skin().roles;
        let Entry::Item(item) = &self.entries[index] else {
            return div()
                .flex_none()
                .my(px(3.))
                .mx(px(2.))
                .h(px(1.))
                .bg(roles.edge_shade)
                .into_any_element();
        };
        let is_current = self.current == Some(index) && !item.disabled;
        let ink = match (is_current, item.disabled) {
            (true, _) => roles.selection_ink,
            (_, true) => roles.edge_shade,
            _ => roles.ink,
        };
        let has_ticks = self
            .entries
            .iter()
            .any(|entry| matches!(entry, Entry::Item(item) if item.ticked));
        let role = if has_ticks {
            Role::MenuItemCheckBox
        } else {
            Role::MenuItem
        };
        div()
            .id(("menu-satiri", index))
            .role(role)
            .aria_label(item.label.clone())
            .aria_selected(item.ticked)
            .flex_none()
            .h(px(ROW))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(8.))
            .text_color(ink)
            .when(is_current, |this| this.bg(roles.selection))
            .when(!item.disabled, |this| this.cursor_pointer())
            .when(has_ticks, |this| {
                let tick = item.ticked.then(|| mac::tick(ink));
                this.child(div().flex_none().w(px(12.)).children(tick))
            })
            .children(item.color.map(|color| swatch(color, cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(item.label.clone()),
            )
            .when(matches!(item.action, Action::Open(_)), |this| {
                this.child(pattern(&MORE, ink))
            })
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                if *over {
                    this.current = Some(index);
                } else if this.current == Some(index) {
                    this.current = None;
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                this.pick(index, window, cx);
            }))
            .test_support()
            .into_any_element()
    }
}

/// Üstünde durulabilir mi?
fn is_open(entry: &Entry) -> bool {
    matches!(entry, Entry::Item(item) if !item.disabled)
}

impl Render for Menu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: Vec<_> = (0..self.entries.len())
            .map(|index| self.row(index, cx))
            .collect();
        let close = cx.listener(|this, _: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            this.close(window, cx);
        });
        let skin = cx.skin();
        let roles = skin.roles;
        let title = self.title.clone().map(|title| {
            div()
                .flex_none()
                .h(px(ROW))
                .px(px(10.))
                .flex()
                .items_center()
                .text_color(roles.ink_muted)
                .child(title)
        });
        let list = div()
            .id("sag-tik-menusu")
            .role(Role::Menu)
            .aria_label(self.title.clone().unwrap_or_else(|| "Menü".into()))
            .track_focus(&self.focus)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &CloseMenu, window, cx| this.close(window, cx)))
            .on_key_down(cx.listener(Self::on_key))
            .occlude()
            .min_w(px(MIN_WIDTH))
            .max_w(px(MAX_WIDTH))
            .max_h(px(MAX_HEIGHT))
            .overflow_y_scroll()
            .p(px(3.))
            .flex()
            .flex_col()
            .bg(match roles.style {
                Style::Win95 | Style::Fosfor => roles.surface,
                Style::Mac => roles.field,
            })
            .text_color(roles.ink)
            .plain(skin)
            .floating(&roles)
            .children(title)
            .children(rows)
            .test_support();
        let view = window.viewport_size();
        let backdrop = div()
            .w(view.width)
            .h(view.height)
            .occlude()
            .on_any_mouse_down(close);
        div()
            .child(
                deferred(anchored().position(point(px(0.), px(0.))).child(backdrop))
                    .with_priority(3),
            )
            .child(
                deferred(
                    anchored()
                        .position(self.at)
                        .snap_to_window_with_margin(px(MARGIN))
                        .child(list),
                )
                .with_priority(4),
            )
    }
}
