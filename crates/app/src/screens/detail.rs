//! İş detayı: başlık, notlar, alt işler ve işin alanları.

use algodit_core::{
    db::{
        board::{Detail, Edit},
        projects::ColumnRow,
    },
    fields::{Field, FieldKind, Value, format_number},
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::slider::Slider, div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, checkbox, chip, text_field},
        dropdown::dropdown,
        image_toolbar::image_toolbar,
        note_toolbar::note_toolbar,
        title_bar::small_close,
        window_frame::child_window,
    },
    model::Model,
    screens::{
        Shell,
        overlay::{Kind, Slot},
    },
    theme::ActiveSkin as _,
};

const LABEL_WIDTH: f32 = 84.;
const SIDE_WIDTH: f32 = 316.;

impl Shell {
    /// İş okunana kadar pencere çizilmez; yerel veritabanında bu bir andır.
    pub(super) fn task_window(
        &self,
        id: i64,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let detail = self.model.read(cx).detail(id)?.clone();
        let skin = cx.skin();
        let (gap, pad) = (skin.gap(), skin.pad());
        let view = window.viewport_size();
        let shell = cx.entity();
        let content = child_window(detail.task.title.clone(), cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w((view.width - px(48.)).min(px(1000.)))
        .h((view.height - px(48.)).min(px(760.)))
        .child(
            div()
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
                        .children(self.title_and_body(cx))
                        .child(self.subtasks(&detail, cx)),
                )
                .child(self.task_fields(&detail, cx)),
        )
        .child(self.task_buttons(&detail, cx));
        Some(content.into_any_element())
    }

    pub(super) fn title_and_body(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let roles = cx.skin().roles;
        let overlay = self.overlay.as_ref();
        let title = overlay.and_then(|overlay| overlay.input(Slot::Title));
        let body = overlay.and_then(|overlay| overlay.body.as_ref());
        let title = title.map(|input| {
            text_field(input, "Başlık", cx)
                .flex_none()
                .font_weight(FontWeight::BOLD)
                .into_any_element()
        });
        let caption = overlay.and_then(|overlay| overlay.input(Slot::Caption));
        let body = body.map(|editor| {
            let toolbar = match editor.read(cx).selected_image() {
                Some(image) => image_toolbar(&image, editor, caption, cx).into_any_element(),
                None => {
                    let images = !overlay.is_some_and(|o| matches!(o.kind, Kind::Secret(_)));
                    let add = images
                        .then(|| cx.listener(|this, _, window, cx| this.pick_images(window, cx)));
                    note_toolbar(editor, add, cx)
                }
            };
            let notes = div()
                .id("notlar")
                .flex_1()
                .min_h_0()
                .p(px(2.))
                .bg(roles.field)
                .sunken(&roles)
                .child(editor.clone())
                .test_support();
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(toolbar)
                .child(notes)
                .into_any_element()
        });
        title.into_iter().chain(body).collect()
    }

    fn subtasks(&self, detail: &Detail, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let (all, done) = (detail.task.subtasks, detail.task.subtasks_done);
        let rows = detail.subtasks.iter().map(|subtask| {
            let (id, done) = (subtask.id, subtask.done);
            let (toggle, delete) = (self.model.clone(), self.model.clone());
            div()
                .flex_none()
                .h(px(30.))
                .px(px(8.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(checkbox(
                    ("alt-bitti", id as u64),
                    format!("Bitti: {}", subtask.title),
                    done,
                    cx,
                    move |_, cx| {
                        toggle.update(cx, |model, _| model.set_subtask_done(id, !done));
                    },
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .when(done, |this| this.line_through().text_color(roles.ink_muted))
                        .child(subtask.title.clone()),
                )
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
        let add = self
            .overlay
            .as_ref()
            .and_then(|overlay| overlay.input(Slot::NewSubtask));
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(div().font_weight(FontWeight::BOLD).child(heading))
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

    fn task_fields(&self, detail: &Detail, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let task = &detail.task;
        let id = task.id;
        let model = self.model.read(cx);
        let data = &model.data;
        let line = |slot, label| {
            let input = self.overlay.as_ref()?.input(slot)?;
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
                .on_click(cx.listener(move |this, _, window, cx| this.open_idea(id, window, cx)))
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
        let overlay = self.overlay.as_ref()?;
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
                text_field(overlay.input(Slot::Value(id))?, field.name.clone(), cx)
                    .into_any_element()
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
                let slider = overlay.slider(id)?;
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
                    .child(
                        div().flex_1().min_w_0().px(px(6.)).child(
                            Slider::new(slider)
                                .accessibility_label(field.name.clone())
                                .bg(roles.selection)
                                .text_color(roles.surface),
                        ),
                    )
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
        let problem = self.overlay.as_ref().and_then(|o| o.problem.clone());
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
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.ask_delete(id, window, cx);
                    })),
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
                    .on_click(cx.listener(|this, _, window, cx| this.close_overlay(window, cx))),
            )
            .child(
                button("detay-basla", if active { "Odağa dön" } else { "Başla" })
                    .primary()
                    .disabled(!active && (running || detail.task.done))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.close_overlay(window, cx);
                        this.start_task(id, window, cx);
                    })),
            )
    }

    pub(super) fn delete_task_window(&self, id: i64, cx: &mut Context<Self>) -> Option<AnyElement> {
        let task = self.model.read(cx).task(id)?;
        let title = task.title.clone();
        let loss = match (task.has_notes, task.subtasks) {
            (true, 0) => "Notları da silinir.".to_owned(),
            (true, count) => format!("Notları ve {count} alt işi de silinir."),
            (false, count) => format!("{count} alt işi de silinir."),
        };
        let message = format!("“{title}” silinsin mi? {loss}");
        Some(self.confirm_delete("İşi sil", message, move |model| model.delete_task(id), cx))
    }

    /// Silmeden önce sorulan pencere.
    pub(super) fn confirm_delete(
        &self,
        title: &'static str,
        message: String,
        delete: impl Fn(&mut Model) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pad = cx.skin().pad();
        let shell = cx.entity();
        child_window(title, cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w(px(440.))
        .child(
            div()
                .p(px(20.))
                .flex()
                .flex_col()
                .gap(pad)
                .child(message)
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(button("vazgec", "Vazgeç").on_click(
                            cx.listener(|this, _, window, cx| this.close_overlay(window, cx)),
                        ))
                        .child(button("sil-onay", "Sil").primary().on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.close_overlay(window, cx);
                                this.model.update(cx, |model, _| delete(model));
                            },
                        ))),
                ),
        )
        .into_any_element()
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
