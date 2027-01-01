//! Board: açık projenin işleri, kanban ya da liste olarak.

use std::{collections::HashMap, time::SystemTime};

use algodit_core::{
    db::{
        board::{Board, Edit},
        projects::View,
        recorder::Shown,
        tasks::{RECENT_DONE, TaskRow},
    },
    repeat::format_repeat,
    task::{format_clock, format_estimate},
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement as _, Render, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _,
    Window, component::input::InputState, div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{Half, button, checkbox, chip, dialog, lane_edge, lane_title, text_field},
        dropdown::dropdown,
    },
    model::today,
    platform::window::open_item,
    screens::{Screen, Shell, today::summary},
    theme::{ActiveSkin as _, Lettering as _},
};

/// Bir projenin sütunu; `None` "Bitti"dir.
type Lane = Option<i64>;

const LANE_MIN_WIDTH: f32 = 200.;
const TIME_WIDTH: f32 = 84.;
const CHIP_HEIGHT: f32 = 20.;

pub(super) struct BoardState {
    pub(super) add: Entity<InputState>,
    /// Yeni işin gideceği sütun; yoksa ilk sütun.
    lane: Lane,
    pub(super) selected: Option<i64>,
    pub(super) focus: FocusHandle,
    scrolls: HashMap<Lane, ScrollHandle>,
    lanes_scroll: ScrollHandle,
    list_scroll: ScrollHandle,
}

impl BoardState {
    pub(super) fn new(add: Entity<InputState>, focus: FocusHandle) -> Self {
        Self {
            add,
            lane: None,
            selected: None,
            focus,
            scrolls: HashMap::new(),
            lanes_scroll: ScrollHandle::new(),
            list_scroll: ScrollHandle::new(),
        }
    }

    /// Silinen sütunu ve kartı unutur.
    pub(super) fn sync(&mut self, board: Option<&Board>) {
        let Some(board) = board else {
            self.selected = None;
            return;
        };
        self.scrolls
            .retain(|lane, _| board.lanes().any(|other| other == *lane));
        for lane in board.lanes() {
            self.scrolls.entry(lane).or_default();
        }
        if !board.lanes().any(|lane| lane == self.lane) {
            self.lane = None;
        }
        if self
            .selected
            .is_none_or(|id| !board.cards.iter().any(|card| card.id == id))
        {
            self.selected = board
                .cards
                .iter()
                .find(|card| !card.done)
                .map(|card| card.id);
        }
    }

    fn target(&self, board: &Board) -> Lane {
        self.lane.or_else(|| board.lanes().next().flatten())
    }
}

/// Sürüklenen kart.
#[derive(Clone)]
struct Dragged {
    id: i64,
    title: SharedString,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = cx.skin();
        div()
            .max_w(px(240.))
            .p(px(8.))
            .bg(skin.roles.surface)
            .text_color(skin.roles.ink)
            .plain(skin)
            .raised(&skin.roles)
            .truncate()
            .child(self.title.clone())
    }
}

impl Shell {
    pub(super) fn board_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(board) = self.model.read(cx).board().cloned() else {
            // İleti, üstünde açılan "Yeni proje" penceresinin altından görünmesin.
            return if self.overlay.is_none() {
                empty_board(cx)
            } else {
                div().flex_1().into_any_element()
            };
        };
        let content = match board.project.view() {
            View::Board => self.kanban(&board, cx),
            View::List => self.board_list(&board, cx),
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(cx.skin().gap())
            .child(self.board_toolbar(&board, cx))
            .child(
                div()
                    .id("board")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .track_focus(&self.board.focus)
                    .tab_index(0)
                    .on_key_down(cx.listener(Self::on_board_key))
                    .on_mouse_down(MouseButton::Right, project_menu(cx))
                    .child(content),
            )
            .child(self.board_buttons(&board, cx))
            .into_any_element()
    }

    pub(super) fn board_status(&self, cx: &App) -> Vec<SharedString> {
        let model = self.model.read(cx);
        let Some(board) = model.board() else {
            return vec!["Proje yok".into()];
        };
        if let Some(draft) = model.parse(&self.board.add.read(cx).value()) {
            let target = self.board.target(board);
            let lane = target.and_then(|id| board.columns.iter().find(|column| column.id == id));
            let lane = lane.map_or("", |lane| lane.name.as_str());
            return vec![format!("{lane}: {}", summary(&draft)).into()];
        }
        let open: Vec<_> = board.cards.iter().filter(|card| !card.done).collect();
        let planned = open.iter().filter_map(|card| card.time_left()).sum();
        vec![
            format!("{} açık iş", open.len()).into(),
            format!("{} planlı", format_estimate(Some(planned))).into(),
        ]
    }

    pub(super) fn add_card(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let typed = self.board.add.read(cx).value();
        let column = model.board().and_then(|board| self.board.target(board));
        let (Some(draft), Some(column)) = (model.parse(&typed), column) else {
            return;
        };
        self.model
            .update(cx, |model, _| model.add_card(column, draft));
        self.board
            .add
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    fn board_toolbar(&self, board: &Board, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let model = self.model.read(cx);
        let projects = &model.data.projects;
        let ids: Vec<i64> = projects.iter().map(|project| project.id).collect();
        let current = ids.iter().position(|id| *id == board.project.id);
        let opener = self.model.clone();
        let picker = dropdown("proje", "Proje", move |index, _, cx| {
            opener.update(cx, |model, _| model.edit(Edit::OpenProject(ids[index])));
        })
        .items(projects.iter().map(|project| project.name.clone()))
        .selected(current);

        let view_button = |id, label, view| {
            let (model, project) = (self.model.clone(), board.project.id);
            button(id, label)
                .half(if view == View::Board {
                    Half::Left
                } else {
                    Half::Right
                })
                .pressed(board.project.view() == view)
                .on_click(move |_, _, cx| {
                    model.update(cx, |model, _| {
                        model.edit(Edit::SetView { id: project, view });
                    });
                })
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .w(px(180.))
                    .on_mouse_down(MouseButton::Right, project_menu(cx))
                    .child(picker),
            )
            .child(div().pl_1().child("Yeni iş:"))
            .child(
                text_field(&self.board.add, "Yeni iş", cx)
                    .flex_1()
                    .min_w_0(),
            )
            .child(
                button("kart-ekle", "Ekle")
                    .on_click(cx.listener(|this, _, window, cx| this.add_card(window, cx))),
            )
            .child(
                div()
                    .pl_1()
                    .flex()
                    .joined(&cx.skin().roles)
                    .child(view_button("gorunum-kanban", "Kanban", View::Board))
                    .child(view_button("gorunum-liste", "Liste", View::List)),
            )
    }

    // ----- Kanban -----

    fn kanban(&self, board: &Board, cx: &mut Context<Self>) -> AnyElement {
        let lanes: Vec<_> = board
            .lanes()
            .map(|lane| self.kanban_lane(board, lane, cx))
            .collect();
        div()
            .id("kanban")
            .role(Role::Group)
            .aria_label("Kanban")
            .flex_1()
            .min_w_0()
            .flex()
            .gap(px(8.))
            .overflow_x_scroll()
            .track_scroll(&self.board.lanes_scroll)
            .children(lanes)
            .into_any_element()
    }

    fn kanban_lane(&self, board: &Board, lane: Lane, cx: &mut Context<Self>) -> AnyElement {
        let roles = cx.skin().roles;
        let key = lane.unwrap_or(0) as u64;
        let is_target = lane.is_some() && self.board.target(board) == lane;
        let cards: Vec<_> = board
            .cards_in(lane)
            .map(|card| self.card(board, card, lane, cx))
            .collect();
        // Yeni işin gideceği sütunun başlığı etkin pencere gibi durur.
        let heading = lane_title(
            lane_name(board, lane),
            lane_count(lane, cards.len()),
            is_target,
            cx,
        )
        .id(("sutun-basligi", key))
        .role(Role::Button)
        .aria_label(format!("Yeni iş buraya: {}", lane_name(board, lane)))
        .when(lane.is_some(), |this| {
            this.cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.board.lane = lane;
                    this.board
                        .add
                        .update(cx, |input, cx| input.focus(window, cx));
                    cx.notify();
                }))
        })
        .test_support();
        let scroll = self.board.scrolls.get(&lane).cloned().unwrap_or_default();
        div()
            .id(("sutun", key))
            .role(Role::List)
            .aria_label(lane_name(board, lane))
            .flex_1()
            .min_w(px(LANE_MIN_WIDTH))
            .p(lane_edge(&roles))
            .flex()
            .flex_col()
            .bg(roles.surface)
            .raised(&roles)
            .drag_over::<Dragged>(move |style, _, _, _| style.bg(roles.rest))
            .on_drop(cx.listener(move |this, dragged: &Dragged, _, cx| {
                this.drop_card(dragged.id, lane, None, cx);
            }))
            .child(heading)
            .child(
                div()
                    .id(("kartlar", key))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .px(px(3.))
                    .py(px(6.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .children(cards),
            )
            .test_support()
            .into_any_element()
    }

    fn card(
        &self,
        board: &Board,
        card: &TaskRow,
        lane: Lane,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let roles = cx.skin().roles;
        let selected = self.board.selected == Some(card.id);
        let chips = self.chips(board, card, true, cx);
        self.card_shell("kart", card, lane, cx)
            .p(px(8.))
            .flex_col()
            .gap(px(6.))
            .card(selected, &roles)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .child(self.card_check(card, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .line_clamp(3)
                            .text_ellipsis()
                            .when(card.done, |this| this.line_through())
                            .child(card.title.clone()),
                    ),
            )
            .when(!chips.is_empty(), |this| {
                this.child(div().flex().flex_wrap().gap(px(4.)).children(chips))
            })
            .test_support()
            .into_any_element()
    }

    /// Kart ve satırın ortak davranışı: seçme, açma ve sürükleme.
    fn card_shell(
        &self,
        kind: &'static str,
        card: &TaskRow,
        lane: Lane,
        cx: &mut Context<Self>,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        let roles = cx.skin().roles;
        let id = card.id;
        let dragged = Dragged {
            id,
            title: card.title.clone().into(),
        };
        div()
            .id((kind, id as u64))
            .role(Role::ListItem)
            .aria_label(card.title.clone())
            .aria_selected(self.board.selected == Some(id))
            .flex_none()
            .flex()
            .cursor_pointer()
            .when(card.done, |this| this.text_color(roles.ink_muted))
            .on_click(
                cx.listener(move |this, event: &gpui_kit::ClickEvent, window, cx| {
                    this.board.selected = Some(id);
                    window.focus(&this.board.focus, cx);
                    if event.click_count() == 2 {
                        this.open_task(id, window, cx);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    // Altındaki projenin menüsü açılmasın.
                    cx.stop_propagation();
                    this.board.selected = Some(id);
                    window.focus(&this.board.focus, cx);
                    this.open_task_menu(id, event.position, window, cx);
                }),
            )
            .on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
            .drag_over::<Dragged>(move |style, _, _, _| style.insertion_line(&roles))
            .on_drop(cx.listener(move |this, dragged: &Dragged, _, cx| {
                this.drop_card(dragged.id, lane, Some(id), cx);
            }))
    }

    fn card_check(&self, card: &TaskRow, cx: &Context<Self>) -> AnyElement {
        let (id, toggle) = (card.id, self.model.clone());
        checkbox(
            ("kart-bitti", id as u64),
            format!("Bitti: {}", card.title),
            card.done,
            cx,
            move |_, cx| toggle.update(cx, |model, cx| model.toggle_done(id, cx)),
        )
    }

    /// Kategori, gün, tekrar, süre, alt işler ve dolu özel alanlar.
    fn chips(
        &self,
        board: &Board,
        card: &TaskRow,
        with_time: bool,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let model = self.model.read(cx);
        let today = today();
        let mut chips = Vec::new();
        let category = model
            .data
            .categories
            .iter()
            .find(|category| Some(category.id) == card.category_id);
        if let Some(category) = category {
            let color = cx.skin().tag(category.color);
            chips.push(chip(category.name.clone(), Some(color), cx));
        }
        if !card.done
            && let Some(day) = card.planned_for()
        {
            let day = if day <= today {
                "Bugün".to_owned()
            } else {
                algodit_core::day::format_day(day, today)
            };
            chips.push(chip(day, None, cx));
        }
        if let Some(repeat) = card.repeat() {
            chips.push(chip(format_repeat(repeat), None, cx));
        }
        if with_time && let Some(time) = self.card_time(card, cx) {
            chips.push(chip(time, None, cx));
        }
        if card.subtasks > 0 {
            let progress = format!("Alt iş {}/{}", card.subtasks_done, card.subtasks);
            chips.push(chip(progress, None, cx));
        }
        chips.extend(board.fields.iter().filter_map(|field| {
            let value = board.values.get(&(card.id, field.id))?;
            Some(chip(field.summary(value, today)?, None, cx))
        }));
        chips
            .into_iter()
            .map(IntoElement::into_any_element)
            .collect()
    }

    /// Süren işte sayaç, diğerlerinde toplam süre.
    fn card_time(&self, card: &TaskRow, cx: &App) -> Option<String> {
        match &self.model.read(cx).active {
            Some(active) if active.task_id == card.id && !card.done => {
                Some(format_clock(active.focus.time_left(SystemTime::now())))
            }
            _ => card.estimate().map(|time| format_estimate(Some(time))),
        }
    }

    // ----- Liste -----

    fn board_list(&self, board: &Board, cx: &mut Context<Self>) -> AnyElement {
        let roles = cx.skin().roles;
        let mut rows = Vec::new();
        for lane in board.lanes() {
            let cards: Vec<_> = board.cards_in(lane).collect();
            rows.push(
                div()
                    .id(("grup", lane.unwrap_or(0) as u64))
                    .role(Role::Heading)
                    .aria_label(lane_name(board, lane))
                    .flex_none()
                    .h(px(30.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .list_heading(&roles)
                    .strong(cx.skin())
                    .drag_over::<Dragged>(move |style, _, _, _| style.bg(roles.rest))
                    .on_drop(cx.listener(move |this, dragged: &Dragged, _, cx| {
                        this.drop_card(dragged.id, lane, None, cx);
                    }))
                    .child(lane_name(board, lane))
                    .child(lane_count(lane, cards.len()))
                    .test_support()
                    .into_any_element(),
            );
            rows.extend(
                cards
                    .into_iter()
                    .map(|card| self.list_row(board, card, lane, cx)),
            );
        }
        div()
            .id("proje-listesi")
            .role(Role::List)
            .aria_label("Projenin işleri")
            .flex_1()
            .min_w_0()
            .p(px(2.))
            .overflow_y_scroll()
            .track_scroll(&self.board.list_scroll)
            .flex()
            .flex_col()
            .bg(roles.field)
            .sunken(&roles)
            .children(rows)
            .into_any_element()
    }

    fn list_row(
        &self,
        board: &Board,
        card: &TaskRow,
        lane: Lane,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let skin = cx.skin();
        let (roles, height) = (skin.roles, skin.shape.row);
        let selected = self.board.selected == Some(card.id);
        let time = self.card_time(card, cx).unwrap_or_else(|| "süresiz".into());
        // Süre kendi sütununda durur, etiketlerde tekrar edilmez.
        let chips = self.chips(board, card, false, cx);
        self.card_shell("satir", card, lane, cx)
            .h(px(height))
            .px(px(10.))
            .items_center()
            .gap(px(10.))
            .when(selected, |this| {
                this.bg(roles.selection).text_color(roles.selection_ink)
            })
            .child(self.card_check(card, cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(160.))
                    .truncate()
                    .when(card.done, |this| this.line_through())
                    .child(card.title.clone()),
            )
            .child(
                // Sığmayan etiket alt satıra geçer ve görünmez; yarım etiket kalmaz.
                div()
                    .min_w_0()
                    .h(px(CHIP_HEIGHT))
                    .overflow_hidden()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(4.))
                    .children(chips),
            )
            .child(div().flex_none().w(px(TIME_WIDTH)).text_right().child(time))
            .test_support()
            .into_any_element()
    }

    // ----- Eylemler -----

    fn drop_card(&mut self, id: i64, lane: Lane, before: Option<i64>, cx: &mut Context<Self>) {
        self.board.selected = Some(id);
        self.model
            .update(cx, |model, cx| model.move_card(id, lane, before, cx));
        cx.notify();
    }

    /// Ok tuşları seçimi taşır, Enter başlatır, Boşluk bitirir.
    fn on_board_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let Some(board) = model.board() else {
            return;
        };
        if event.keystroke.modifiers.modified() {
            return;
        }
        let key = event.keystroke.key.as_str();
        match (key, self.board.selected) {
            ("up" | "down" | "left" | "right", current) => {
                let Some((lane, index, id)) = neighbour(board, current, key) else {
                    return cx.stop_propagation();
                };
                self.board.selected = Some(id);
                if board.project.view() == View::Board {
                    if let Some(place) = board.lanes().position(|other| other == lane) {
                        self.board.lanes_scroll.scroll_to_item(place);
                    }
                    if let Some(scroll) = self.board.scrolls.get(&lane) {
                        scroll.scroll_to_item(index);
                    }
                } else {
                    // Listede her grubun başlığı da bir satırdır.
                    let above: usize = board
                        .lanes()
                        .take_while(|other| *other != lane)
                        .map(|other| board.cards_in(other).count() + 1)
                        .sum();
                    self.board.list_scroll.scroll_to_item(above + 1 + index);
                }
            }
            ("enter", Some(id)) => self.start_task(id, window, cx),
            ("space", Some(id)) => {
                self.model.update(cx, |model, cx| model.toggle_done(id, cx));
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn board_buttons(&self, board: &Board, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let model = self.model.read(cx);
        let running = model.active.is_some();
        let selected = self.board.selected;
        let open = selected.is_some_and(|id| model.task(id).is_some_and(|task| !task.done));
        let deletable = selected.is_some_and(|id| !model.is_active(id));
        let project = board.project.id;
        div()
            .flex_none()
            .flex()
            .gap_2()
            .child(button("yeni-proje", "Yeni proje").on_click(cx.listener(
                |this, _, window, cx| {
                    this.open_new_project(window, cx);
                },
            )))
            .child(
                button("proje-ozellikleri", "Proje özellikleri").on_click(cx.listener(
                    move |this, _, window, cx| {
                        open_item(Shown::Project(project), &this.model, window, cx);
                    },
                )),
            )
            .child(div().flex_1())
            .child(
                button("kart-sil", "Sil")
                    .disabled(!deletable)
                    .on_click(cx.listener(|this, _, window, cx| {
                        if let Some(id) = this.board.selected {
                            this.ask_delete(id, window, cx);
                        }
                    })),
            )
            .child(
                button("kart-detay", "Detay")
                    .disabled(selected.is_none())
                    .on_click(cx.listener(|this, _, window, cx| {
                        if let Some(id) = this.board.selected {
                            this.open_task(id, window, cx);
                        }
                    })),
            )
            .child(
                button("kart-basla", if running { "Odağa dön" } else { "Başla" })
                    .primary()
                    .disabled(!open && !running)
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.model.read(cx).active.is_some() {
                            this.show(Screen::Focus, window, cx);
                        } else if let Some(id) = this.board.selected {
                            this.start_task(id, window, cx);
                        }
                    })),
            )
    }
}

/// Projenin adına ya da board'un boş yerine sağ tıklayınca.
fn project_menu(
    cx: &Context<Shell>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static + use<> {
    let shell = cx.weak_entity();
    move |event, window, cx| {
        let at = event.position;
        shell
            .update(cx, |this, cx| this.open_project_menu(at, window, cx))
            .ok();
    }
}

fn empty_board(cx: &mut Context<Shell>) -> AnyElement {
    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .child(
            dialog("Henüz proje yok")
                .child("Proje, birbiriyle ilgili işleri sütunlarda toplar. Kanban ya da liste olarak bakarsın.")
                .child(
                    div().flex().justify_end().child(
                        button("yeni-proje", "Yeni proje")
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_new_project(window, cx);
                            })),
                    ),
                ),
        )
        .into_any_element()
}

fn lane_name(board: &Board, lane: Lane) -> SharedString {
    let column = lane.and_then(|id| board.columns.iter().find(|column| column.id == id));
    column.map_or("Bitti".into(), |column| column.name.clone().into())
}

/// "Bitti" yalnızca son işleri gösterir; sınıra gelince bunu söyler.
fn lane_count(lane: Lane, count: usize) -> String {
    if lane.is_none() && count == RECENT_DONE {
        format!("son {count}")
    } else {
        count.to_string()
    }
}

/// Ok tuşunun götürdüğü kart: sütunu, sütundaki sırası ve numarası.
fn neighbour(board: &Board, current: Option<i64>, key: &str) -> Option<(Lane, usize, i64)> {
    let lanes: Vec<(Lane, Vec<i64>)> = board
        .lanes()
        .map(|lane| (lane, board.cards_in(lane).map(|card| card.id).collect()))
        .filter(|(_, cards): &(Lane, Vec<i64>)| !cards.is_empty())
        .collect();
    let place = lanes.iter().enumerate().find_map(|(x, (_, cards))| {
        let y = cards.iter().position(|id| Some(*id) == current)?;
        Some((x, y))
    });
    let Some((x, y)) = place else {
        let (lane, cards) = lanes.first()?;
        return Some((*lane, 0, cards[0]));
    };
    let is_list = board.project.view() == View::List;
    let last = |x: usize| lanes[x].1.len() - 1;
    let (x, y) = match key {
        "up" if y > 0 => (x, y - 1),
        "down" if y < last(x) => (x, y + 1),
        // Listede gruplar alt altadır.
        "up" if is_list && x > 0 => (x - 1, last(x - 1)),
        "down" if is_list && x + 1 < lanes.len() => (x + 1, 0),
        "left" if !is_list && x > 0 => (x - 1, y.min(last(x - 1))),
        "right" if !is_list && x + 1 < lanes.len() => (x + 1, y.min(last(x + 1))),
        _ => return None,
    };
    Some((lanes[x].0, y, lanes[x].1[y]))
}
