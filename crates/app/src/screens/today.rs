//! Bugün: hızlı ekleme, iş listesi ve günlük hedefin başağı.

use std::time::SystemTime;

use algodit_core::{
    day::format_short_day,
    db::{challenges::DayChallenge, tasks::TaskRow},
    repeat::format_repeat,
    scoring::full_grains,
    task::{Draft, format_clock, format_estimate},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, checkbox, checkbox_face, list_heading, swatch, text_field},
        display::display,
        pixel::wheat,
    },
    model::today,
    screens::{Screen, Shell},
    theme::{ActiveSkin as _, Lettering as _},
};

const RHYTHM_WIDTH: f32 = 96.;
const TIME_WIDTH: f32 = 96.;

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
        let open: Vec<_> = model.data.tasks.iter().filter(|task| !task.done).collect();
        let planned = open.iter().filter_map(|task| task.time_left()).sum();
        vec![
            format!("{} iş kaldı", open.len()).into(),
            format!("{} planlı", format_estimate(Some(planned))).into(),
        ]
    }

    pub(super) fn add_task(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.quick_add.read(cx).value();
        let Some(draft) = self.model.read(cx).parse(&typed) else {
            return;
        };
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
    }

    fn task_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let roles = cx.skin().roles;
        let skin = cx.skin().clone();
        let heading = |label| list_heading(label, &skin);
        let tasks = self.model.read(cx).data.tasks.clone();
        let rows: Vec<_> = tasks.iter().map(|task| self.task_row(task, cx)).collect();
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
                    .aria_label("Bugünün işleri")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.list_scroll)
                    .track_focus(&self.list_focus)
                    .tab_index(0)
                    .on_key_down(cx.listener(Self::on_list_key))
                    .when(rows.is_empty(), |this| {
                        this.child(
                            div().p(px(24.)).text_color(roles.ink_muted).child(
                                "Bugün için iş yok. Yukarıya yazıp Enter'a bas: Rapor yaz 40dk",
                            ),
                        )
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
        let notes = [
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
                window.focus(&this.list_focus, cx);
                if event.click_count() == 2 {
                    this.open_task(id, window, cx);
                }
                cx.notify();
            }))
            .test_support()
            .into_any_element()
    }

    /// Ok tuşları seçimi taşır, Enter başlatır, Boşluk bitirir.
    fn on_list_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let open: Vec<i64> = model
            .data
            .tasks
            .iter()
            .filter(|t| !t.done)
            .map(|t| t.id)
            .collect();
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

/// Eklenecek işin durum çubuğundaki özeti: `40 dk, kesintisiz` ya da
/// `40 dk, her cuma, ilk gün 1 Ocak`.
/// Bugün başlamayan tekrarın ilk günü de yazılır, yoksa iş kaybolmuş sanılır.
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
