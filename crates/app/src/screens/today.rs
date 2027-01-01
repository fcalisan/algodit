//! Bugün: hızlı ekleme, günün ya da bütün günlerin işleri ve günlük hedefin başağı.

use std::time::SystemTime;

use algodit_core::{
    day::{Place, format_day, format_place, format_short_day},
    db::{
        challenges::DayChallenge,
        tasks::{PAST_DONE, TaskRow},
    },
    repeat::format_repeat,
    scoring::full_grains,
    task::{Draft, format_clock, format_estimate},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, InteractiveElement as _, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{Half, button, checkbox, checkbox_face, list_heading, swatch, text_field},
        display::display,
        pixel::wheat,
    },
    model::today,
    screens::{Screen, Shell},
    theme::{ActiveSkin as _, Lettering as _},
};

const RHYTHM_WIDTH: f32 = 96.;
const TIME_WIDTH: f32 = 96.;

/// Listenin bir satırı.
enum Line<'a> {
    /// Gün başlığı ve altındaki iş sayısı.
    Day(Place, usize),
    Task(&'a TaskRow),
}

impl Shell {
    pub(super) fn today_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = cx.skin().pad();
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(gap)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(cx.skin().gap())
                    .child(self.quick_add_row(cx))
                    .child(self.task_list(cx))
                    .child(self.list_buttons(cx)),
            )
            .child(self.goal_panel(cx))
    }

    pub(super) fn today_status(&self, cx: &App) -> Vec<SharedString> {
        let model = self.model.read(cx);
        let typed = self.quick_add.read(cx).value();
        if let Some(draft) = model.parse(&typed) {
            return vec![format!("Eklenecek: {}", summary(&draft)).into()];
        }
        if let Some(added) = &self.added {
            return vec![added.clone()];
        }
        let tasks = self.listed(cx);
        let open: Vec<_> = tasks.iter().filter(|task| !task.done).collect();
        let planned = open.iter().filter_map(|task| task.time_left()).sum();
        let mut cells = vec![
            format!("{} iş kaldı", open.len()).into(),
            format!("{} planlı", format_estimate(Some(planned))).into(),
        ];
        // Eskiler silinmez, yalnızca listeye alınmaz.
        if self.by_day(cx) && tasks.len() - open.len() == PAST_DONE {
            cells.push(format!("son {PAST_DONE} biten iş").into());
        }
        cells
    }

    /// Bütün işler istenmiş ve okunmuş mu? Okunana kadar bugünün listesi durur.
    fn by_day(&self, cx: &App) -> bool {
        self.all_days && self.model.read(cx).data.all.is_some()
    }

    /// Ekrandaki işler.
    fn listed<'a>(&self, cx: &'a App) -> &'a [TaskRow] {
        let data = &self.model.read(cx).data;
        let all = data.all.as_ref().filter(|_| self.all_days);
        all.unwrap_or(&data.tasks)
    }

    /// Ok tuşlarının gezdiği işler.
    pub(super) fn open_tasks(&self, cx: &App) -> Vec<i64> {
        let open = self.listed(cx).iter().filter(|task| !task.done);
        open.map(|task| task.id).collect()
    }

    /// İşin listedeki satırı; gün başlıkları da sayılır.
    pub(super) fn line_of(&self, id: i64, cx: &App) -> Option<usize> {
        let is_it = |line: &Line| matches!(line, Line::Task(task) if task.id == id);
        let lines = lines(self.listed(cx), self.by_day(cx));
        lines.iter().position(is_it)
    }

    fn show_all_days(&mut self, all: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.all_days = all;
        self.added = None;
        self.model.update(cx, |model, _| model.show_all(all));
        window.focus(&self.list_focus, cx);
        cx.notify();
    }

    pub(super) fn add_task(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.quick_add.read(cx).value();
        let Some(draft) = self.model.read(cx).parse(&typed) else {
            return;
        };
        let today = today();
        let day = draft.repeat.map(|repeat| repeat.first(today)).or(draft.day);
        self.added = day.filter(|day| *day > today).map(|day| {
            let place = format_place(Place::Ahead(day), today);
            let hint = if self.all_days {
                ""
            } else {
                ". Tümü'nde görünür"
            };
            format!("Eklendi: {place}{hint}").into()
        });
        self.model.update(cx, |model, _| model.add_task(draft));
        self.quick_add
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    fn start_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.read(cx).active.is_some() {
            self.show(Screen::Focus, window, cx);
        } else if let Some(id) = self.selected {
            self.start_task(id, window, cx);
        }
    }

    fn quick_add_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let days_button = |id, label, all, half| {
            button(id, label)
                .half(half)
                .pressed(self.all_days == all)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.show_all_days(all, window, cx);
                }))
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child("Yeni iş:")
            .child(
                text_field(&self.quick_add, "Yeni iş", cx)
                    .flex_1()
                    .min_w_0(),
            )
            .child(
                button("ekle", "Ekle")
                    .on_click(cx.listener(|this, _, window, cx| this.add_task(window, cx))),
            )
            .child(
                div()
                    .pl_1()
                    .flex()
                    .joined(&cx.skin().roles)
                    .child(days_button("gun-bugun", "Bugün", false, Half::Left))
                    .child(days_button("gun-tumu", "Tümü", true, Half::Right)),
            )
    }

    fn task_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let roles = cx.skin().roles;
        let skin = cx.skin().clone();
        let heading = |label| list_heading(label, &skin);
        let tasks = self.listed(cx).to_vec();
        let rows: Vec<_> = lines(&tasks, self.by_day(cx))
            .into_iter()
            .enumerate()
            .map(|(index, line)| match line {
                Line::Day(place, count) => day_row(index, place, count, cx),
                Line::Task(task) => self.task_row(task, cx),
            })
            .collect();
        let (label, empty) = if self.all_days {
            (
                "Bütün işler",
                "Henüz iş yok. Yukarıya yazıp Enter'a bas: Rapor yaz 40dk yarın",
            )
        } else {
            (
                "Bugünün işleri",
                "Bugün için iş yok. Yukarıya yazıp Enter'a bas: Rapor yaz 40dk",
            )
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .p(px(2.))
            .bg(roles.field)
            .sunken(&roles)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .child(heading("İş").flex_1())
                    .child(heading("Ritim").w(px(RHYTHM_WIDTH)))
                    .child(heading("Süre").w(px(TIME_WIDTH)).text_right()),
            )
            .child(
                div()
                    .id("is-listesi")
                    .role(Role::ListBox)
                    .aria_label(label)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.list_scroll)
                    .track_focus(&self.list_focus)
                    .tab_index(0)
                    .on_key_down(cx.listener(Self::on_list_key))
                    .when(rows.is_empty(), |this| {
                        this.child(div().p(px(24.)).text_color(roles.ink_muted).child(empty))
                    })
                    .children(rows),
            )
    }

    fn task_row(&self, task: &TaskRow, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let id = task.id;
        let selected = self.selected == Some(id) && !task.done;
        let model = self.model.read(cx);
        let time = match &model.active {
            Some(active) if active.task_id == id && !task.done => {
                format_clock(active.focus.time_left(SystemTime::now()))
            }
            _ => format_estimate(task.estimate()),
        };
        let categories = &model.data.categories;
        let category = categories
            .iter()
            .find(|category| Some(category.id) == task.category_id)
            .map(|category| skin.tag(category.color));
        // Gecikmiş işler tek başlık altındadır, hangi güne ait oldukları satırda yazar.
        let late = task
            .planned_for()
            .filter(|_| self.all_days && task.place(today()) == Place::Late);
        let notes = [
            late.map(|day| (format_short_day(day), 120.)),
            task.project.clone().map(|project| (project, 120.)),
            task.repeat().map(|repeat| (format_repeat(repeat), 130.)),
        ];
        let toggle = self.model.clone();
        div()
            .id(("is", id as u64))
            .role(Role::ListBoxOption)
            .aria_label(task.title.clone())
            .aria_selected(selected)
            .h(px(skin.shape.row))
            .flex()
            .items_center()
            .map(|this| match (selected, task.done) {
                (true, _) => this.bg(roles.selection).text_color(roles.selection_ink),
                (_, true) => this.text_color(roles.ink_muted),
                _ => this,
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(10.))
                    .child(checkbox(
                        ("bitti", id as u64),
                        format!("Bitti: {}", task.title),
                        task.done,
                        cx,
                        move |_, cx| toggle.update(cx, |model, cx| model.toggle_done(id, cx)),
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .when(task.done, |this| this.line_through())
                            .child(task.title.clone()),
                    )
                    .children(category.map(|color| swatch(color, cx)))
                    .children(notes.into_iter().flatten().map(|(note, width)| {
                        div()
                            .flex_none()
                            .max_w(px(width))
                            .truncate()
                            .when(!selected, |this| this.text_color(roles.ink_muted))
                            .child(note)
                    })),
            )
            .child(
                div()
                    .w(px(RHYTHM_WIDTH))
                    .px(px(10.))
                    .child(task.rhythm.clone().unwrap_or_else(|| "kesintisiz".into())),
            )
            .child(div().w(px(TIME_WIDTH)).px(px(10.)).text_right().child(time))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.selected = Some(id);
                this.added = None;
                window.focus(&this.list_focus, cx);
                if event.click_count() == 2 {
                    this.open_task(id, window, cx);
                }
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.selected = Some(id);
                    this.added = None;
                    window.focus(&this.list_focus, cx);
                    this.open_task_menu(id, event.position, window, cx);
                }),
            )
            .test_support()
            .into_any_element()
    }

    /// Ok tuşları seçimi taşır, Enter başlatır, Boşluk bitirir.
    fn on_list_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let open = self.open_tasks(cx);
        let current = self
            .selected
            .and_then(|id| open.iter().position(|other| *other == id));
        match (event.keystroke.key.as_str(), current) {
            ("down", Some(index)) if index + 1 < open.len() => {
                self.select(open[index + 1], cx);
            }
            ("up", Some(index)) if index > 0 => self.select(open[index - 1], cx),
            ("enter", _) => self.start_selected(window, cx),
            ("space", Some(index)) => {
                self.model
                    .update(cx, |model, cx| model.toggle_done(open[index], cx));
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn list_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let running = model.active.is_some();
        let deletable = self.selected.is_some_and(|id| !model.is_active(id));
        div()
            .flex_none()
            .flex()
            .justify_end()
            .gap_2()
            .child(
                button("sil", "Sil")
                    .disabled(!deletable)
                    .on_click(cx.listener(|this, _, window, cx| {
                        if let Some(id) = this.selected {
                            this.ask_delete(id, window, cx);
                        }
                    })),
            )
            .child(
                button("detay", "Detay")
                    .disabled(self.selected.is_none())
                    .on_click(cx.listener(|this, _, window, cx| {
                        if let Some(id) = this.selected {
                            this.open_task(id, window, cx);
                        }
                    })),
            )
            .child(
                button("basla", if running { "Odağa dön" } else { "Başla" })
                    .primary()
                    .disabled(self.selected.is_none() && !running)
                    .on_click(cx.listener(|this, _, window, cx| this.start_selected(window, cx))),
            )
    }

    fn goal_panel(&self, cx: &App) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let roles = skin.roles;
        let model = self.model.read(cx);
        let (points, goal) = (model.data.points, model.data.settings.daily_goal);
        let challenges = &model.data.challenges;
        let left = goal - points;
        let status = if left > 0 {
            format!("{left} puan kaldı")
        } else {
            "Hedef tamam".to_owned()
        };
        div()
            .flex_none()
            .w(px(226.))
            .flex()
            .flex_col()
            .gap(skin.gap())
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(px(20.))
                    .bg(roles.field)
                    .sunken(&roles)
                    .child(wheat(
                        full_grains(points, goal),
                        model.active.is_some(),
                        &roles,
                    )),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .children(challenges.iter().map(|row| challenge_row(row, cx))),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(skin.gap())
                    .child(display(
                        "puan",
                        format!("{points:03}"),
                        format!("{points} puan"),
                        38.,
                        &roles,
                    ))
                    .child(
                        div()
                            .child(format!("{goal} puan hedefi"))
                            .child(div().strong(cx.skin()).child(status)),
                    ),
            )
    }
}

/// Listenin satırları, yukarıdan aşağı.
fn lines(tasks: &[TaskRow], by_day: bool) -> Vec<Line<'_>> {
    if !by_day {
        return tasks.iter().map(Line::Task).collect();
    }
    let today = today();
    let mut lines = Vec::new();
    for day in tasks.chunk_by(|a, b| a.place(today) == b.place(today)) {
        lines.push(Line::Day(day[0].place(today), day.len()));
        lines.extend(day.iter().map(Line::Task));
    }
    lines
}

/// Bütün işler listesinde bir günün başlığı.
fn day_row(index: usize, place: Place, count: usize, cx: &App) -> AnyElement {
    let skin = cx.skin();
    let name = format_place(place, today());
    let side = match place {
        Place::Ahead(_) => "Gelecek",
        Place::Past(_) => "Geçmiş",
        _ => "",
    };
    div()
        .id(("gun", index as u64))
        .role(Role::Heading)
        .aria_label(name.clone())
        .h(px(30.))
        .px(px(10.))
        .flex()
        .items_center()
        .gap_2()
        .list_heading(&skin.roles)
        .strong(skin)
        .child(name)
        .child(count.to_string())
        .child(div().flex_1())
        .child(side)
        .test_support()
        .into_any_element()
}

/// Eklenecek işin durum çubuğundaki özeti: `40 dk, kesintisiz` ya da
/// `40 dk, her cuma, ilk gün 1 Ocak`.
/// Bugün başlamayan işin günü de yazılır, yoksa iş kaybolmuş sanılır.
pub(super) fn summary(draft: &Draft) -> String {
    let mut parts = vec![format_estimate(draft.estimate)];
    parts.extend(draft.rhythm.clone());
    if draft.rhythm.is_none() && draft.repeat.is_none() {
        parts.push("kesintisiz".into());
    }
    if let Some(repeat) = draft.repeat {
        parts.push(format_repeat(repeat));
        let (today, first) = (today(), repeat.first(today()));
        if first > today {
            parts.push(format!("ilk gün {}", format_short_day(first)));
        }
    }
    let day = draft.day.filter(|day| *day != today());
    parts.extend(day.map(|day| format_day(day, today())));
    parts.join(", ")
}

/// Günün görevi. Kutusu tıklanmaz, koşulu dolunca kendiliğinden işaretlenir.
fn challenge_row(row: &DayChallenge, cx: &App) -> impl IntoElement + use<> {
    let label = row.challenge.label();
    let bonus = row.challenge.bonus;
    let state = if row.done { "tamam" } else { "bekliyor" };
    div()
        .id(row.challenge.kind.code())
        .role(Role::Label)
        .aria_label(format!("Görev: {label}, {bonus} puan, {state}"))
        .flex()
        .items_center()
        .gap(px(8.))
        .when(row.done, |this| this.text_color(cx.skin().roles.ink_muted))
        .child(checkbox_face(row.done, cx))
        .child(div().flex_1().min_w_0().child(label))
        .child(div().flex_none().child(format!("+{bonus}")))
}
