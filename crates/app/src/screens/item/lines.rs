//! Penceredeki giriş kutuları: kurma, okuma ve kaydetme.

use algodit_core::{
    day::{format_day, parse_day},
    db::{board::Edit, ideas::IdeaEdit, recorder::Shown},
    fields::{Field, FieldKind, Value, format_number, parse_names, parse_number, parse_range},
    repeat::{format_repeat, parse_repeat},
    task::{format_estimate, parse_estimate},
};
use gpui_kit::{
    AppContext as _, Context, Entity, SharedString, Subscription, Window,
    component::{
        input::{InputEvent, InputState},
        slider::{SliderEvent, SliderState},
    },
};

use super::ItemWindow;
use crate::model::{TypedKey, today};

/// Bir giriş kutusunun neyi değiştirdiği.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Slot {
    Title,
    Estimate,
    Day,
    Repeat,
    NewSubtask,
    /// Alt işin adı; yalnızca değiştirilirken vardır.
    Subtask(i64),
    /// Özel alanın değeri.
    Value(i64),
    /// Nottaki seçili resmin alt yazısı.
    Caption,

    ProjectName,
    Column(i64),
    NewColumn,
    Options(i64),
    NewField,
    /// Yeni alanın seçenekleri ya da aralığı.
    NewFieldExtra,
}

pub(super) struct Line {
    input: Entity<InputState>,
    _subscription: Subscription,
}

/// Yeni alan için seçilebilen türler.
pub(super) const KINDS: [FieldKind; 7] = [
    FieldKind::Text,
    FieldKind::Number,
    FieldKind::Date,
    FieldKind::Flag,
    FieldKind::Select,
    FieldKind::MultiSelect,
    FieldKind::Range {
        min: 1.0,
        max: 10.0,
    },
];

impl ItemWindow {
    pub(super) fn input(&self, slot: Slot) -> Option<&Entity<InputState>> {
        self.lines.get(&slot).map(|line| &line.input)
    }

    pub(super) fn slider(&self, field: i64) -> Option<&Entity<SliderState>> {
        self.sliders.get(&field).map(|(state, _)| state)
    }

    /// Kutuyu döner, yoksa `value` ile kurar.
    pub(super) fn line(
        &mut self,
        slot: Slot,
        value: String,
        hint: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(input) = self.input(slot) {
            return input.clone();
        }
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(hint)
                .default_value(value)
        });
        let subscription = cx.subscribe_in(&input, window, move |this, _, event, window, cx| {
            this.on_line(slot, event, window, cx);
        });
        let line = Line {
            input: input.clone(),
            _subscription: subscription,
        };
        self.lines.insert(slot, line);
        input
    }

    pub(super) fn add_slider(
        &mut self,
        task: i64,
        field: i64,
        (min, max): (f64, f64),
        start: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.sliders.contains_key(&field) {
            return;
        }
        let whole = min.fract() == 0.0 && max.fract() == 0.0 && max - min >= 4.0;
        let step = if whole { 1.0 } else { (max - min) / 100.0 };
        let state = cx.new(|_| {
            SliderState::new()
                .min(min as f32)
                .max(max as f32)
                .step(step as f32)
                .default_value(start as f32)
        });
        let subscription = cx.subscribe_in(&state, window, move |this, _, event, _, cx| {
            let (SliderEvent::Change(value) | SliderEvent::Release(value)) = event;
            // Kaydırıcı f32 kullanır; fazla haneler atılır.
            let number = (f64::from(value.end()) * 100.0).round() / 100.0;
            let edit = Edit::SetValue {
                task,
                field,
                value: Some(Value::Number(number)),
            };
            this.model.update(cx, |model, cx| {
                model.edit_typed(("deger", task, field), edit, cx);
            });
            cx.notify();
        });
        self.sliders.insert(field, (state, subscription));
    }

    fn on_line(
        &mut self,
        slot: Slot,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if slot == Slot::Caption {
            return self.on_caption(event, window, cx);
        }
        match event {
            InputEvent::Change => {
                self.dirty.insert(slot);
                self.problem = None;
                // `her ayın 15'i` yazılırken `her ayın 1` de geçerlidir ve işe
                // yanlış gün verirdi. Tekrar, kutu bırakılınca kaydedilir. Alt işin
                // adından da `Esc` ile vazgeçilebilir.
                let line = self.read_line(slot, cx).ok().flatten();
                let waits = match slot {
                    Slot::Repeat => Some(repeat_key(self.shown)),
                    Slot::Subtask(id) => Some(title_key(id)),
                    _ => None,
                };
                self.model.update(cx, |model, cx| match (waits, line) {
                    (Some(key), line) => model.hold(key, line.map(|(_, edit)| edit)),
                    (None, Some((key, edit))) => model.edit_typed(key, edit, cx),
                    (None, None) => {}
                });
                cx.notify();
            }
            InputEvent::PressEnter { .. } => match slot {
                Slot::NewSubtask | Slot::NewColumn | Slot::NewField | Slot::NewFieldExtra => {
                    self.add_from(slot, window, cx);
                }
                Slot::Subtask(id) => {
                    self.commit(slot, window, cx);
                    self.close_subtask(id, cx);
                    window.focus(&self.focus, cx);
                }
                _ => self.commit(slot, window, cx),
            },
            InputEvent::Blur => {
                self.commit(slot, window, cx);
                if let Slot::Subtask(id) = slot {
                    self.close_subtask(id, cx);
                }
            }
            InputEvent::Focus => {}
        }
    }

    /// Alt işin adını yerinde değiştirmeye başlar.
    pub(super) fn rename_subtask(
        &mut self,
        id: i64,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.renaming {
            Some(other) if other == id => return,
            Some(other) => {
                self.commit(Slot::Subtask(other), window, cx);
                self.close_subtask(other, cx);
            }
            None => {}
        }
        let end = title.len();
        let input = self.line(Slot::Subtask(id), title, "Alt iş", window, cx);
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.set_selected_range(end..end, cx);
        });
        self.renaming = Some(id);
        cx.notify();
    }

    /// Alt iş eski adıyla kalır.
    pub(super) fn forget_subtask_name(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dirty.remove(&Slot::Subtask(id));
        self.model
            .update(cx, |model, _| model.hold(title_key(id), None));
        self.close_subtask(id, cx);
        window.focus(&self.focus, cx);
    }

    /// Kutunun yerine yine ad gelir. O arada başka alt işe geçildiyse ona dokunmaz.
    fn close_subtask(&mut self, id: i64, cx: &mut Context<Self>) {
        self.lines.remove(&Slot::Subtask(id));
        self.renaming = self.renaming.filter(|other| *other != id);
        cx.notify();
    }

    /// Yazılmakta olan her kutuyu bırakılmış gibi kaydeder.
    pub(super) fn commit_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for slot in self.dirty.clone() {
            self.commit(slot, window, cx);
        }
        self.model.update(cx, |model, _| model.flush_typed());
    }

    /// Bırakılan kutuyu kaydeder ve yazılanı anlaşıldığı biçimde gösterir.
    fn commit(&mut self, slot: Slot, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dirty.remove(&slot) {
            return;
        }
        let Some(input) = self.input(slot).cloned() else {
            return;
        };
        let text = input.read(cx).value();
        if let Slot::Options(field) = slot {
            let names = parse_names(&text);
            if names.is_empty() {
                return self.report("En az bir seçenek kalmalı.", cx);
            }
            return self
                .model
                .update(cx, |model, _| model.edit(Edit::SetOptions { field, names }));
        }
        if let Err(problem) = self.read_line(slot, cx) {
            return self.report(problem, cx);
        }
        self.model.update(cx, |model, _| model.flush_typed());
        let is_day = slot == Slot::Day
            || matches!(slot, Slot::Value(id) if self.field(id, cx).is_some_and(|f| f.kind == FieldKind::Date));
        let tidy = if is_day {
            parse_day(&text, today()).map(|day| format_day(day, today()))
        } else if slot == Slot::Estimate {
            parse_estimate(&text)
                .flatten()
                .map(|time| format_estimate(Some(time)))
        } else if slot == Slot::Repeat {
            parse_repeat(&text).map(format_repeat)
        } else {
            None
        };
        if let Some(tidy) = tidy {
            input.update(cx, |input, cx| input.set_value(tidy, window, cx));
        }
    }

    pub(super) fn report(&mut self, problem: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.problem = Some(problem.into());
        cx.notify();
    }

    fn field<'a>(&self, id: i64, cx: &'a Context<Self>) -> Option<&'a Field> {
        let Shown::Task(task) = self.shown else {
            return None;
        };
        let detail = self.model.read(cx).detail(task)?;
        detail.fields.iter().find(|field| field.id == id)
    }

    /// Kutudaki yazıdan değişikliği çıkarır. Yazarken kaydedilmeyen kutuda boştur.
    fn read_line(
        &self,
        slot: Slot,
        cx: &Context<Self>,
    ) -> Result<Option<(TypedKey, Edit)>, &'static str> {
        let Some(input) = self.input(slot) else {
            return Ok(None);
        };
        let text = input.read(cx).value().trim().to_owned();
        Ok(match (self.shown, slot) {
            (_, Slot::Title | Slot::ProjectName | Slot::Column(_) | Slot::Subtask(_))
                if text.is_empty() =>
            {
                return Err("Ad boş kalamaz; eskisi duruyor.");
            }
            (Shown::Task(task), Slot::Title) => {
                Some((title_key(task), Edit::SetTitle { task, title: text }))
            }
            (Shown::Task(_), Slot::Subtask(task)) => {
                Some((title_key(task), Edit::SetTitle { task, title: text }))
            }
            (Shown::Idea(idea), Slot::Title) => {
                let edit = IdeaEdit::SetTitle { idea, title: text };
                Some((("fikir", idea, 0), Edit::Idea(edit)))
            }
            (Shown::Task(task), Slot::Estimate) => {
                let estimate = parse_estimate(&text)
                    .ok_or("Süre anlaşılmadı. Örnek: 40dk ya da 1 sa 30 dk")?;
                Some((("sure", task, 0), Edit::SetEstimate { task, estimate }))
            }
            (Shown::Task(task), Slot::Day) => {
                let day = read_day(&text)?;
                Some((("gun", task, 0), Edit::SetDay { task, day }))
            }
            (Shown::Task(task), Slot::Repeat) => {
                let repeat = match text.as_str() {
                    "" => None,
                    text => Some(
                        parse_repeat(text)
                            .ok_or("Tekrar anlaşılmadı. Örnek: her cuma ya da her ayın 5'i")?,
                    ),
                };
                Some((repeat_key(self.shown), Edit::SetRepeat { task, repeat }))
            }
            (Shown::Task(task), Slot::Value(field)) => {
                let value = match self.field(field, cx).map(|field| field.kind) {
                    _ if text.is_empty() => None,
                    Some(FieldKind::Number) => {
                        let number = parse_number(&text).ok_or("Buraya sayı yazılmalı.")?;
                        Some(Value::Number(number))
                    }
                    Some(FieldKind::Date) => read_day(&text)?.map(Value::Date),
                    _ => Some(Value::Text(text)),
                };
                Some((
                    ("deger", task, field),
                    Edit::SetValue { task, field, value },
                ))
            }
            (Shown::Project(id), Slot::ProjectName) => {
                Some((("proje", id, 0), Edit::RenameProject { id, name: text }))
            }
            (Shown::Project(_), Slot::Column(id)) => {
                Some((("sutun", id, 0), Edit::RenameColumn { id, name: text }))
            }
            _ => None,
        })
    }

    /// "Yeni ..." kutusundakini ekler ve kutuyu boşaltır.
    pub(super) fn add_from(&mut self, slot: Slot, window: &mut Window, cx: &mut Context<Self>) {
        let read = |slot| {
            let input = self.input(slot)?;
            Some(input.read(cx).value().trim().to_owned()).filter(|text| !text.is_empty())
        };
        let edit = match (self.shown, slot) {
            (Shown::Task(parent), Slot::NewSubtask) => {
                read(slot).map(|title| Edit::AddSubtask { parent, title })
            }
            (Shown::Project(project), Slot::NewColumn) => {
                read(slot).map(|name| Edit::AddColumn { project, name })
            }
            (Shown::Project(project), _) => {
                let Some(name) = read(Slot::NewField) else {
                    return self.report("Alanın adı boş kalamaz.", cx);
                };
                let extra = read(Slot::NewFieldExtra).unwrap_or_default();
                let mut kind = KINDS[self.new_kind];
                let options = if kind.has_options() {
                    parse_names(&extra)
                } else {
                    Vec::new()
                };
                if kind.has_options() && options.is_empty() {
                    return self.report("Seçenekleri virgülle ayır: Düşük, Orta, Yüksek", cx);
                }
                if let FieldKind::Range { min, max } = &mut kind {
                    let Some(range) = parse_range(&extra) else {
                        return self.report("Aralığı en az ve en çok olarak yaz: 1-10", cx);
                    };
                    (*min, *max) = range;
                }
                Some(Edit::AddField {
                    project,
                    name,
                    kind,
                    options,
                })
            }
            _ => None,
        };
        let Some(edit) = edit else {
            return;
        };
        let emptied = match slot {
            Slot::NewField | Slot::NewFieldExtra => vec![Slot::NewField, Slot::NewFieldExtra],
            other => vec![other],
        };
        for slot in emptied {
            if let Some(input) = self.input(slot).cloned() {
                input.update(cx, |input, cx| input.set_value("", window, cx));
            }
        }
        self.problem = None;
        self.model.update(cx, |model, _| model.edit(edit));
        cx.notify();
    }
}

fn read_day(text: &str) -> Result<Option<jiff::civil::Date>, &'static str> {
    if text.is_empty() {
        return Ok(None);
    }
    parse_day(text, today())
        .map(Some)
        .ok_or("Gün anlaşılmadı. Örnek: yarın, cuma, 5.1 ya da 5 Ocak 2027")
}

/// Değerin giriş kutusundaki yazısı.
pub(super) fn written(value: &Value) -> String {
    match value {
        Value::Text(text) => text.clone(),
        Value::Number(number) => format_number(*number),
        Value::Date(day) => format_day(*day, today()),
        Value::Flag(_) | Value::Options(_) => String::new(),
    }
}

pub(super) fn option_names(field: &Field) -> String {
    let names: Vec<_> = field.options.iter().map(|o| o.name.as_str()).collect();
    names.join(", ")
}

fn title_key(task: i64) -> TypedKey {
    ("baslik", task, 0)
}

fn repeat_key(shown: Shown) -> TypedKey {
    let (Shown::Task(id) | Shown::Idea(id) | Shown::Project(id)) = shown;
    ("tekrar", id, 0)
}
