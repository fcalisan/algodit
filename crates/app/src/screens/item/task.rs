//! İş penceresi: başlık, notlar, alt işler ve işin alanları.

use algodit_core::{
    day::format_day,
    db::{
        board::{Detail, Edit},
        projects::ColumnRow,
        recorder::Shown,
    },
    fields::{Field, FieldKind, Value, format_number},
    repeat::format_repeat,
    task::format_estimate,
};
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement as _, Pixels, Point, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::{
    ItemWindow,
    lines::{Slot, written},
};
use crate::{
    components::{
        bevel::Bevel as _,
        controls::{self, button, checkbox, chip, text_field},
        dropdown::dropdown,
        menu::{Entry, item, more},
        title_bar::small_close,
    },
    model::today,
    screens::menus::{act, export_items},
    theme::{ActiveSkin as _, Lettering as _},
};

const LABEL_WIDTH: f32 = 84.;
const SIDE_WIDTH: f32 = 316.;

impl ItemWindow {
    /// Pencerenin adını döner; iş henüz okunmadıysa boştur.
    pub(super) fn sync_task(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        let detail = self.model.read(cx).detail(id)?.clone();
        let task = &detail.task;
        self.line(Slot::Title, task.title.clone(), "Başlık", window, cx);
        self.line(Slot::NewSubtask, String::new(), "Alt iş ekle", window, cx);
        let estimate = task
            .estimate()
            .map_or(String::new(), |time| format_estimate(Some(time)));
        let day = task
            .planned_for()
            .map_or(String::new(), |day| format_day(day, today()));
        let repeat = task.repeat().map_or(String::new(), format_repeat);
        for (slot, value, hint) in [
            (Slot::Estimate, estimate, "süresiz"),
            (Slot::Day, day, "yarın, cuma, 5.1"),
            (Slot::Repeat, repeat, "her gün, her cuma"),
        ] {
            let input = self.line(slot, value.clone(), hint, window, cx);
            let dirty = self.dirty.contains(&slot);
            if !dirty && !self.model.read(cx).is_typing() && input.read(cx).value() != value {
                input.update(cx, |input, cx| input.set_value(value, window, cx));
            }
        }
        for field in &detail.fields {
            let value = detail.value(field.id);
            match field.kind {
                FieldKind::Text | FieldKind::Number | FieldKind::Date => {
                    let text = value.map_or(String::new(), written);
                    let hint = match field.kind {
                        FieldKind::Number => "sayı",
                        FieldKind::Date => "yarın, cuma, 5.1",
                        _ => "",
                    };
                    self.line(Slot::Value(field.id), text, hint, window, cx);
                }
                FieldKind::Range { min, max } => {
                    let start = match value {
                        Some(Value::Number(number)) => *number,
                        _ => min,
                    };
                    self.add_slider(id, field.id, (min, max), start, window, cx);
                }
                _ => {}
            }
        }
        // Proje değişince eski alanların kutuları kalkar.
        let known = |field: i64| detail.fields.iter().any(|other| other.id == field);
        let has_subtask = |id: i64| detail.subtasks.iter().any(|subtask| subtask.id == id);
        self.lines.retain(|slot, _| match slot {
            Slot::Value(field) => known(*field),
            Slot::Subtask(id) => has_subtask(*id),
            _ => true,
        });
        self.renaming = self.renaming.filter(|id| has_subtask(*id));
        self.sliders.retain(|field, _| known(*field));
        self.sync_note(&detail.body, window, cx);
        Some(detail.task.title.into())
    }

    pub(super) fn task_content(&self, id: i64, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let detail = self.model.read(cx).detail(id)?.clone();
        let (gap, pad) = (cx.skin().gap(), cx.skin().pad());
        let done = detail.task.done;
        let open_menu = cx.listener(move |this, event: &MouseDownEvent, window, cx| {
            this.open_task_menu((id, done), event.position, window, cx);
        });
        let content = div()
            .on_mouse_down(MouseButton::Right, open_menu)
            .flex_1()
            .min_h_0()
            .p(pad)
            .flex()
            .gap(pad)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(gap)
                    .children(self.title_and_note(cx))
                    .child(self.subtasks(&detail, cx)),
            )
            .child(self.task_fields(&detail, cx));
        let buttons = self.task_buttons(&detail, cx);
        Some(vec![content.into_any_element(), buttons.into_any_element()])
    }

    fn subtasks(&self, detail: &Detail, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let (all, done) = (detail.task.subtasks, detail.task.subtasks_done);
        let rows = detail.subtasks.iter().map(|subtask| {
            let (id, done) = (subtask.id, subtask.done);
            let (toggle, delete) = (self.model.clone(), self.model.clone());
            let name = match self.input(Slot::Subtask(id)) {
                Some(input) => text_field(input, format!("Alt işin adı: {}", subtask.title), cx)
                    .h(px(26.))
                    .flex_1()
                    .min_w_0()
                    .into_any_element(),
                None => {
                    let title = subtask.title.clone();
                    div()
                        .id(("alt-ad", id as u64))
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .when(done, |this| this.line_through().text_color(roles.ink_muted))
                        .child(subtask.title.clone())
                        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                            if event.click_count() == 2 {
                                this.rename_subtask(id, title.clone(), window, cx);
                            }
                        }))
                        .test_support()
                        .into_any_element()
                }
            };
            let title = subtask.title.clone();
            let open_menu = cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                this.open_subtask_menu((id, done), title.clone(), event.position, window, cx);
            });
            div()
                .flex_none()
                .h(px(30.))
                .px(px(8.))
                .flex()
                .items_center()
                .gap(px(10.))
                .on_mouse_down(MouseButton::Right, open_menu)
                .child(checkbox(
                    ("alt-bitti", id as u64),
                    format!("Bitti: {}", subtask.title),
                    done,
                    cx,
                    move |_, cx| {
                        toggle.update(cx, |model, _| model.set_subtask_done(id, !done));
                    },
                ))
                .child(name)
                .child(small_close(
                    ("alt-sil", id as u64),
                    format!("Sil: {}", subtask.title),
                    cx,
                    move |_, cx| delete.update(cx, |model, _| model.delete_task(id)),
                ))
        });
        let heading = if all == 0 {
            "Alt işler".to_owned()
        } else {
            format!("Alt işler: {done}/{all}")
        };
        let add = self.input(Slot::NewSubtask);
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(div().strong(cx.skin()).child(heading))
            .when(all > 0, |this| {
                this.child(
                    div()
                        .id("alt-isler")
                        .max_h(px(156.))
                        .overflow_y_scroll()
                        .p(px(2.))
                        .bg(roles.field)
                        .sunken(&roles)
                        .children(rows),
                )
            })
            .children(add.map(|input| {
                div()
                    .flex()
                    .gap_2()
                    .child(text_field(input, "Yeni alt iş", cx).flex_1().min_w_0())
                    .child(button("alt-ekle", "Ekle").on_click(cx.listener(
                        |this, _, window, cx| {
                            this.add_from(Slot::NewSubtask, window, cx);
                        },
                    )))
            }))
    }

    /// İşin penceresinde boş bir yere, başlığa ya da notlara sağ tıklayınca.
    fn open_task_menu(
        &mut self,
        (id, done): (i64, bool),
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let toggle = act(cx, move |this, _, cx| {
            this.model.update(cx, |model, cx| model.toggle_done(id, cx));
        });
        let done = if done { "Bitmedi yap" } else { "Bitir" };
        let export = more("Dışa aktar", export_items(id, &self.model));
        let entries = vec![item(done, toggle).into(), export.into()];
        self.open_menu(at, entries, window, cx);
    }

    fn open_subtask_menu(
        &mut self,
        (id, done): (i64, bool),
        title: String,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        // Açık kutunun sağ tıkı yazınındır.
        if self.renaming == Some(id) {
            return;
        }
        let rename = act(cx, move |this, window, cx| {
            this.rename_subtask(id, title.clone(), window, cx);
        });
        let toggle = act(cx, move |this, _, cx| {
            this.model
                .update(cx, |model, _| model.set_subtask_done(id, !done));
        });
        let delete = act(cx, move |this, _, cx| {
            this.model.update(cx, |model, _| model.delete_task(id));
        });
        let entries = vec![
            item("Adını değiştir", rename).into(),
            item(if done { "Bitmedi yap" } else { "Bitir" }, toggle).into(),
            Entry::Line,
            item("Sil", delete).into(),
        ];
        self.open_menu(at, entries, window, cx);
    }

    fn task_fields(&self, detail: &Detail, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let task = &detail.task;
        let id = task.id;
        let model = self.model.read(cx);
        let data = &model.data;
        let line = |slot, label| {
            let input = self.input(slot)?;
            Some(text_field(input, label, cx).into_any_element())
        };

        let projects: Vec<_> = data
            .projects
            .iter()
            .map(|p| (p.id, p.name.clone()))
            .collect();
        let rhythms: Vec<_> = data
            .rhythms
            .iter()
            .map(|r| (r.id, r.name.clone()))
            .collect();
        let categories: Vec<_> = data
            .categories
            .iter()
            .map(|c| {
                (
                    c.id,
                    SharedString::from(c.name.clone()),
                    cx.skin().tag(c.color),
                )
            })
            .collect();
        let project = projects
            .iter()
            .position(|(id, _)| Some(*id) == task.project_id);
        let rhythm = rhythms
            .iter()
            .position(|(_, name)| Some(name) == task.rhythm.as_ref());
        let category = categories
            .iter()
            .position(|(id, ..)| Some(*id) == task.category_id);

        // Listelerin başında "yok" seçeneği durur.
        let pick = |ids: Vec<i64>, edit: fn(i64, Option<i64>) -> Edit| {
            let model = self.model.clone();
            move |index: usize, _: &mut Window, cx: &mut gpui_kit::App| {
                let chosen = index.checked_sub(1).map(|index| ids[index]);
                model.update(cx, |model, _| model.edit(edit(id, chosen)));
            }
        };
        let or_none = |index: Option<usize>| Some(index.map_or(0, |index| index + 1));

        let project = dropdown(
            "is-proje",
            "Proje",
            pick(
                projects.iter().map(|(id, _)| *id).collect(),
                |task, project| Edit::SetProject { task, project },
            ),
        )
        .item("Yok")
        .items(projects.into_iter().map(|(_, name)| name))
        .selected(or_none(project));
        let category = dropdown(
            "is-kategori",
            "Kategori",
            pick(
                categories.iter().map(|(id, ..)| *id).collect(),
                |task, category| Edit::SetCategory { task, category },
            ),
        )
        .item("Yok")
        .tagged(categories.into_iter().map(|(_, name, color)| (name, color)))
        .selected(or_none(category));
        let rhythm = dropdown(
            "is-ritim",
            "Ritim",
            pick(
                rhythms.iter().map(|(id, _)| *id).collect(),
                |task, rhythm| Edit::SetRhythm { task, rhythm },
            ),
        )
        .item("Kesintisiz")
        .items(rhythms.into_iter().map(|(_, name)| name))
        .selected(or_none(rhythm));

        let mut rows = vec![row("Proje", project)];
        if task.project_id.is_some() {
            rows.push(row("Sütun", self.column_picker(detail, &detail.columns)));
        }
        rows.push(row("Kategori", category));
        rows.extend(line(Slot::Estimate, "Süre").map(|input| row("Süre", input)));
        rows.push(row("Ritim", rhythm));
        rows.extend(line(Slot::Day, "Gün").map(|input| row("Gün", input)));
        rows.extend(line(Slot::Repeat, "Tekrar").map(|input| row("Tekrar", input)));
        if !detail.ideas.is_empty() {
            rows.push(row("Fikirler", self.linked_ideas(detail, cx)));
        }
        rows.extend(detail.fields.iter().filter_map(|field| {
            Some(row(
                field.name.clone(),
                self.field_input(detail, field, cx)?,
            ))
        }));
        div()
            .id("is-alanlari")
            .flex_none()
            .w(px(SIDE_WIDTH))
            .overflow_y_scroll()
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .grooved(&cx.skin().roles)
            .children(rows)
            .test_support()
    }

    /// İşe bağlı fikirler; tıklanınca açılır.
    fn linked_ideas(&self, detail: &Detail, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let chips = detail.ideas.iter().map(|idea| {
            let id = idea.id;
            div()
                .id(("is-fikri", id as u64))
                .role(Role::Button)
                .aria_label(format!("Fikri aç: {}", idea.title))
                .max_w_full()
                .cursor_pointer()
                .child(chip(idea.title.clone(), None, cx))
                .on_click(
                    cx.listener(move |this, _, window, cx| this.open(Shown::Idea(id), window, cx)),
                )
                .test_support()
        });
        div().flex().flex_wrap().gap(px(4.)).children(chips)
    }

    fn column_picker(&self, detail: &Detail, columns: &[ColumnRow]) -> impl IntoElement + use<> {
        let (id, done) = (detail.task.id, detail.task.done);
        let ids: Vec<i64> = columns.iter().map(|column| column.id).collect();
        let current = if done {
            Some(ids.len())
        } else {
            ids.iter().position(|id| Some(*id) == detail.task.column_id)
        };
        let model = self.model.clone();
        dropdown("is-sutun", "Sütun", move |index, _, cx| {
            let column = ids.get(index).copied();
            model.update(cx, |model, cx| model.move_card(id, column, None, cx));
        })
        .items(columns.iter().map(|column| column.name.clone()))
        .item("Bitti")
        .selected(current)
    }

    /// Özel alanın türüne uygun giriş.
    fn field_input(
        &self,
        detail: &Detail,
        field: &Field,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let (task, id) = (detail.task.id, field.id);
        let value = detail.value(id);
        let model = self.model.clone();
        let set = move |value: Option<Value>, cx: &mut gpui_kit::App| {
            model.update(cx, |model, _| {
                model.edit(Edit::SetValue {
                    task,
                    field: id,
                    value,
                });
            });
        };
        Some(match field.kind {
            FieldKind::Text | FieldKind::Number | FieldKind::Date => {
                text_field(self.input(Slot::Value(id))?, field.name.clone(), cx).into_any_element()
            }
            FieldKind::Flag => {
                let on = value == Some(&Value::Flag(true));
                checkbox(
                    ("alan", id as u64),
                    field.name.clone(),
                    on,
                    cx,
                    move |_, cx| {
                        set((!on).then_some(Value::Flag(true)), cx);
                    },
                )
            }
            FieldKind::Select | FieldKind::MultiSelect => {
                let chosen = match value {
                    Some(Value::Options(ids)) => ids.clone(),
                    _ => Vec::new(),
                };
                let ids: Vec<i64> = field.options.iter().map(|option| option.id).collect();
                let places: Vec<usize> = (0..ids.len())
                    .filter(|index| chosen.contains(&ids[*index]))
                    .collect();
                let names = field.options.iter().map(|option| option.name.clone());
                let list_id = format!("alan-{id}");
                if field.kind == FieldKind::Select {
                    dropdown(list_id, field.name.clone(), move |index, _, cx| {
                        let option = index.checked_sub(1).map(|index| ids[index]);
                        set(option.map(|option| Value::Options(vec![option])), cx);
                    })
                    .item("Yok")
                    .items(names)
                    .selected(Some(places.first().map_or(0, |index| index + 1)))
                    .into_any_element()
                } else {
                    dropdown(list_id, field.name.clone(), move |index, _, cx| {
                        let mut next = chosen.clone();
                        match next.iter().position(|option| *option == ids[index]) {
                            Some(place) => drop(next.remove(place)),
                            None => next.push(ids[index]),
                        }
                        set((!next.is_empty()).then_some(Value::Options(next)), cx);
                    })
                    .items(names)
                    .multiple(places)
                    .into_any_element()
                }
            }
            FieldKind::Range { .. } => {
                let slider = self.slider(id)?;
                let roles = cx.skin().roles;
                // Kayıt gecikmelidir; sürüklerken kaydırıcının kendi değeri okunur.
                let shown = match value {
                    Some(Value::Number(_)) => {
                        let live = f64::from(slider.read(cx).value().end());
                        format_number(live)
                    }
                    _ => "yok".to_owned(),
                };
                div()
                    .h(px(cx.skin().shape.control))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().px(px(6.)).child(
                        controls::slider(slider, &roles).accessibility_label(field.name.clone()),
                    ))
                    .child(div().w(px(34.)).text_right().child(shown))
                    .child(small_close(
                        ("alan-temizle", id as u64),
                        format!("Temizle: {}", field.name),
                        cx,
                        move |_, cx| set(None, cx),
                    ))
                    .into_any_element()
            }
        })
    }

    fn task_buttons(&self, detail: &Detail, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let danger = skin.roles.danger;
        let pad = skin.pad();
        let id = detail.task.id;
        let model = self.model.read(cx);
        let (running, active) = (model.active.is_some(), model.is_active(id));
        let problem = self.shown_problem(cx);
        div()
            .flex_none()
            .px(pad)
            .pb(pad)
            .flex()
            .items_center()
            .gap_2()
            .child(
                button("detay-sil", "Sil")
                    .disabled(active)
                    .on_click(cx.listener(|this, _, window, cx| this.ask_delete(window, cx))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px_2()
                    .text_color(danger)
                    .children(problem),
            )
            .child(
                button("detay-kapat", "Kapat")
                    .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
            )
            .child(
                button("detay-basla", if active { "Odağa dön" } else { "Başla" })
                    .primary()
                    .disabled(!active && (running || detail.task.done))
                    .on_click(cx.listener(move |this, _, window, cx| this.start(id, window, cx))),
            )
    }
}

fn row(label: impl Into<SharedString>, control: impl IntoElement) -> AnyElement {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .flex_none()
                .w(px(LABEL_WIDTH))
                .truncate()
                .child(label.into()),
        )
        .child(div().flex_1().min_w_0().child(control))
        .into_any_element()
}
