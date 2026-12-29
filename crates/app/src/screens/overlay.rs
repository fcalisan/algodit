//! Ana pencerenin üstünde açılan pencereler ve içlerindeki giriş kutuları.

use std::collections::{HashMap, HashSet};

use algodit_core::{
    day::{format_day, parse_day},
    db::{board::Edit, ideas::IdeaEdit, recorder::Shown},
    fields::{Field, FieldKind, Value, format_number, parse_names, parse_number, parse_range},
    images,
    repeat::{format_repeat, parse_repeat},
    task::{format_estimate, parse_estimate},
};
use algodit_editor::{EditorEvent, EditorView, document::Node};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, Styled as _, Subscription, Window,
    base::FocusTrapElement as _,
    component::{
        input::{InputEvent, InputState},
        slider::{SliderEvent, SliderState},
    },
    div,
};

use crate::{
    components::controls::checkbox_face,
    model::{TypedKey, today},
    screens::{Screen, Shell, note_images::Preview, records::RecordLine, search::SearchState},
    theme::ActiveSkin as _,
};

/// Bir giriş kutusunun neyi değiştirdiği.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Slot {
    Title,
    Estimate,
    Day,
    Repeat,
    NewSubtask,
    /// Özel alanın değeri.
    Value(i64),
    /// Nottaki seçili resmin alt yazısı.
    Caption,
    Search,

    ProjectName,
    Column(i64),
    NewColumn,
    Options(i64),
    NewField,
    /// Yeni alanın seçenekleri ya da aralığı.
    NewFieldExtra,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// İş detayı.
    Task(i64),
    /// Notu, alt işi ya da tekrarı olan iş silinmeden önce sorulur.
    DeleteTask(i64),
    Idea(i64),
    /// Notu olan fikir silinmeden önce sorulur.
    DeleteIdea(i64),
    NewProject,
    Project(i64),
    Search,
    /// Fikre bağlanacak iş aranıyor.
    LinkTask(i64),
    /// Kasadaki kayıt.
    Secret(i64),
    DeleteSecret(i64),
    /// Süresi sayılacak programlar.
    Apps,
    /// Programda geçen sürenin ayrıntısı.
    AppTime(i64),
    /// Aynısı, son tur için.
    ReportApp(i64),
    DeleteActivity(i64),
}

/// Proje özelliklerinde silinmeden önce sorulanlar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Doomed {
    Project,
    Field(i64),
}

struct Line {
    input: Entity<InputState>,
    _subscription: Subscription,
}

pub(super) struct Overlay {
    pub(super) kind: Kind,
    pub(super) body: Option<Entity<EditorView>>,
    lines: HashMap<Slot, Line>,
    sliders: HashMap<i64, (Entity<SliderState>, Subscription)>,
    /// Elle değiştirilen ama henüz bırakılmayan kutular.
    dirty: HashSet<Slot>,
    pub(super) problem: Option<SharedString>,
    /// Yeni alanın türü.
    pub(super) new_kind: usize,
    /// Onay bekleyen silme.
    pub(super) doomed: Option<Doomed>,
    /// Nottaki resmin önizlemesi.
    pub(super) preview: Option<Preview>,
    pub(super) search: SearchState,
    /// Kasa kaydının satırları.
    pub(super) record_lines: Vec<RecordLine>,
    pub(super) subscriptions: Vec<Subscription>,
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

impl Overlay {
    pub(super) fn input(&self, slot: Slot) -> Option<&Entity<InputState>> {
        self.lines.get(&slot).map(|line| &line.input)
    }

    pub(super) fn slider(&self, field: i64) -> Option<&Entity<SliderState>> {
        self.sliders.get(&field).map(|(state, _)| state)
    }
}

impl Shell {
    pub(super) fn open_task(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.open_overlay(Kind::Task(id), window, cx);
        // Kutular, iş okununca `sync_overlay` içinde kurulur.
        self.model
            .update(cx, |model, _| model.show(Some(Shown::Task(id))));
    }

    pub(super) fn open_idea(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.open_overlay(Kind::Idea(id), window, cx);
        self.model
            .update(cx, |model, _| model.show(Some(Shown::Idea(id))));
    }

    pub(super) fn open_overlay(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        self.close_overlay(window, cx);
        self.overlay = Some(Overlay {
            kind,
            body: None,
            lines: HashMap::new(),
            sliders: HashMap::new(),
            dirty: HashSet::new(),
            problem: None,
            new_kind: 0,
            doomed: None,
            preview: None,
            search: SearchState::default(),
            record_lines: Vec::new(),
            subscriptions: Vec::new(),
        });
        window.focus(&self.overlay_focus, cx);
        if kind == Kind::NewProject {
            let input = self.line(Slot::ProjectName, String::new(), "Projenin adı", window, cx);
            input.update(cx, |input, cx| input.focus(window, cx));
        }
        self.sync_overlay(window, cx);
        cx.notify();
    }

    pub(super) fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(overlay) = &self.overlay else {
            return;
        };
        let shows = matches!(
            overlay.kind,
            Kind::Task(_) | Kind::Idea(_) | Kind::DeleteTask(_)
        );
        let searches = matches!(overlay.kind, Kind::Search | Kind::LinkTask(_));
        let is_record = matches!(overlay.kind, Kind::Secret(_));
        for slot in overlay.dirty.clone() {
            self.commit(slot, window, cx);
        }
        self.overlay = None;
        self.model.update(cx, |model, _| {
            model.flush_typed();
            if shows {
                model.show(None);
            }
            if searches {
                model.search(None);
            }
            if is_record {
                model.drop_draft();
            }
        });
        self.focus_screen_keys(window, cx);
        cx.notify();
    }

    /// Kullanıcı pencereyi kapattı. Fikre iş aramaktan vazgeçince fikre dönülür.
    pub(super) fn cancel_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.overlay.as_ref().map(|overlay| overlay.kind) {
            Some(Kind::LinkTask(idea)) => self.open_idea(idea, window, cx),
            _ => self.close_overlay(window, cx),
        }
    }

    /// İşi siler; notu, alt işi ya da tekrarı varsa önce sorar.
    pub(super) fn ask_delete(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        if model.is_active(id) {
            return;
        }
        if model
            .task(id)
            .is_some_and(|task| task.has_notes || task.subtasks > 0 || task.repeats_on())
        {
            self.open_overlay(Kind::DeleteTask(id), window, cx);
            // Aramayla açılan iş hiçbir listede olmayabilir; adı ayrıntısından okunur.
            return self
                .model
                .update(cx, |model, _| model.show(Some(Shown::Task(id))));
        }
        self.close_overlay(window, cx);
        self.model.update(cx, |model, _| model.delete_task(id));
    }

    /// Kutuları okunan veriye göre kurar. Yazılmakta olan kutuya dokunmaz.
    pub(super) fn sync_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.overlay.as_ref().map(|overlay| overlay.kind) {
            Some(Kind::Task(id)) => self.sync_task(id, window, cx),
            Some(Kind::Idea(id)) => self.sync_idea(id, window, cx),
            Some(Kind::Project(id)) => self.sync_project(id, window, cx),
            Some(Kind::Search | Kind::LinkTask(_)) => self.sync_search(window, cx),
            Some(Kind::Secret(id) | Kind::DeleteSecret(id)) => self.sync_record(id, window, cx),
            _ => {}
        }
    }

    fn sync_task(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(detail) = self.model.read(cx).detail(id).cloned() else {
            return;
        };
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
            let dirty = self
                .overlay
                .as_ref()
                .is_some_and(|o| o.dirty.contains(&slot));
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
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        overlay
            .lines
            .retain(|slot, _| !matches!(slot, Slot::Value(field) if !known(*field)));
        overlay.sliders.retain(|field, _| known(*field));
        self.sync_note(&detail.body, window, cx);
    }

    /// Not editörünü bir kez kurar. Not, pencerenin gösterdiği işe ya da fikre yazılır.
    pub(super) fn sync_note(&mut self, note: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        let kind = overlay.kind;
        if overlay.body.is_none() {
            let body = note_view(note, true, cx);
            let changes = move |this: &mut Self,
                                body: &Entity<EditorView>,
                                event: &EditorEvent,
                                window: &mut Window,
                                cx: &mut Context<Self>| match event {
                // Açılışta gelmez: not yalnızca değiştirilince yazılır.
                EditorEvent::Changed => {
                    let text = body.read(cx).doc().to_markdown();
                    if let Some((key, edit)) = note_edit(kind, text) {
                        this.model
                            .update(cx, |model, cx| model.edit_typed(key, edit, cx));
                    }
                }
                EditorEvent::LinkClicked(url) if is_web_link(url) => cx.open_url(url),
                EditorEvent::ImageWanted => this.pick_images(window, cx),
                EditorEvent::ImagesGiven(images) => this.add_images(images.clone(), window, cx),
                EditorEvent::ImageOpened => this.open_preview(window, cx),
                _ => {}
            };
            let subscriptions = [
                cx.subscribe_in(&body, window, changes),
                cx.observe_in(&body, window, |this, _, window, cx| {
                    this.sync_caption(window, cx);
                }),
            ];
            overlay.body = Some(body);
            overlay.subscriptions.extend(subscriptions);
        }
    }

    fn sync_project(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(board) = self.model.read(cx).board().cloned() else {
            return;
        };
        if board.project.id != id {
            return;
        }
        self.line(
            Slot::ProjectName,
            board.project.name,
            "Projenin adı",
            window,
            cx,
        );
        self.line(Slot::NewColumn, String::new(), "Yeni sütun", window, cx);
        self.line(Slot::NewField, String::new(), "Alanın adı", window, cx);
        self.line(Slot::NewFieldExtra, String::new(), "", window, cx);
        for column in board.columns {
            self.line(
                Slot::Column(column.id),
                column.name,
                "Sütunun adı",
                window,
                cx,
            );
        }
        for field in board.fields.iter().filter(|field| field.kind.has_options()) {
            self.line(Slot::Options(field.id), option_names(field), "", window, cx);
        }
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
        if let Some(input) = self
            .overlay
            .as_ref()
            .and_then(|overlay| overlay.input(slot))
        {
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
        if let Some(overlay) = &mut self.overlay {
            overlay.lines.insert(
                slot,
                Line {
                    input: input.clone(),
                    _subscription: subscription,
                },
            );
        }
        input
    }

    fn add_slider(
        &mut self,
        task: i64,
        field: i64,
        (min, max): (f64, f64),
        start: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        if overlay.sliders.contains_key(&field) {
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
        overlay.sliders.insert(field, (state, subscription));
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
        if slot == Slot::Search {
            return self.on_search(event, window, cx);
        }
        if let Some(Kind::Secret(id)) = self.overlay.as_ref().map(|overlay| overlay.kind) {
            return self.on_record_title(id, event, cx);
        }
        match event {
            InputEvent::Change => {
                if let Some(overlay) = &mut self.overlay {
                    overlay.dirty.insert(slot);
                    overlay.problem = None;
                }
                // `her ayın 15'i` yazılırken `her ayın 1` de geçerlidir ve işe
                // yanlış gün verirdi. Tekrar, kutu bırakılınca kaydedilir.
                let line = self.read_line(slot, cx).ok().flatten();
                self.model.update(cx, |model, cx| match line {
                    line if slot == Slot::Repeat => model.hold(line.map(|(_, edit)| edit)),
                    Some((key, edit)) => model.edit_typed(key, edit, cx),
                    None => {}
                });
                cx.notify();
            }
            InputEvent::PressEnter { .. } => match slot {
                Slot::NewSubtask | Slot::NewColumn | Slot::NewField | Slot::NewFieldExtra => {
                    self.add_from(slot, window, cx);
                }
                Slot::ProjectName if self.overlay_is(Kind::NewProject) => {
                    self.add_from(slot, window, cx);
                }
                _ => self.commit(slot, window, cx),
            },
            InputEvent::Blur => self.commit(slot, window, cx),
            InputEvent::Focus => {}
        }
    }

    fn overlay_is(&self, kind: Kind) -> bool {
        self.overlay.as_ref().is_some_and(|o| o.kind == kind)
    }

    /// Bırakılan kutuyu kaydeder ve yazılanı anlaşıldığı biçimde gösterir.
    fn commit(&mut self, slot: Slot, window: &mut Window, cx: &mut Context<Self>) {
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        if !overlay.dirty.remove(&slot) {
            return;
        }
        let Some(input) = overlay.input(slot).cloned() else {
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
        if let Some(overlay) = &mut self.overlay {
            overlay.problem = Some(problem.into());
        }
        cx.notify();
    }

    fn field<'a>(&self, id: i64, cx: &'a Context<Self>) -> Option<&'a Field> {
        let detail = self.model.read(cx).data.detail.as_ref()?;
        detail.fields.iter().find(|field| field.id == id)
    }

    /// Kutudaki yazıdan değişikliği çıkarır. Yazarken kaydedilmeyen kutuda boştur.
    fn read_line(
        &self,
        slot: Slot,
        cx: &Context<Self>,
    ) -> Result<Option<(TypedKey, Edit)>, &'static str> {
        let Some(overlay) = &self.overlay else {
            return Ok(None);
        };
        let Some(input) = overlay.input(slot) else {
            return Ok(None);
        };
        let text = input.read(cx).value().trim().to_owned();
        Ok(match (overlay.kind, slot) {
            (
                Kind::Task(_) | Kind::Idea(_) | Kind::Project(_),
                Slot::Title | Slot::ProjectName | Slot::Column(_),
            ) if text.is_empty() => {
                return Err("Ad boş kalamaz; eskisi duruyor.");
            }
            (Kind::Task(task), Slot::Title) => {
                Some((("baslik", task, 0), Edit::SetTitle { task, title: text }))
            }
            (Kind::Idea(idea), Slot::Title) => {
                let edit = IdeaEdit::SetTitle { idea, title: text };
                Some((("fikir", idea, 0), Edit::Idea(edit)))
            }
            (Kind::Task(task), Slot::Estimate) => {
                let estimate = parse_estimate(&text)
                    .ok_or("Süre anlaşılmadı. Örnek: 40dk ya da 1 sa 30 dk")?;
                Some((("sure", task, 0), Edit::SetEstimate { task, estimate }))
            }
            (Kind::Task(task), Slot::Day) => {
                let day = read_day(&text)?;
                Some((("gun", task, 0), Edit::SetDay { task, day }))
            }
            (Kind::Task(task), Slot::Repeat) => {
                let repeat = match text.as_str() {
                    "" => None,
                    text => Some(
                        parse_repeat(text)
                            .ok_or("Tekrar anlaşılmadı. Örnek: her cuma ya da her ayın 5'i")?,
                    ),
                };
                Some((("tekrar", task, 0), Edit::SetRepeat { task, repeat }))
            }
            (Kind::Task(task), Slot::Value(field)) => {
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
            (Kind::Project(id), Slot::ProjectName) => {
                Some((("proje", id, 0), Edit::RenameProject { id, name: text }))
            }
            (Kind::Project(_), Slot::Column(id)) => {
                Some((("sutun", id, 0), Edit::RenameColumn { id, name: text }))
            }
            _ => None,
        })
    }

    /// "Yeni ..." kutusundakini ekler ve kutuyu boşaltır.
    pub(super) fn add_from(&mut self, slot: Slot, window: &mut Window, cx: &mut Context<Self>) {
        let Some(overlay) = &self.overlay else {
            return;
        };
        let read = |slot| {
            let input = overlay.input(slot)?;
            Some(input.read(cx).value().trim().to_owned()).filter(|text| !text.is_empty())
        };
        let edit = match (overlay.kind, slot) {
            (Kind::Task(parent), Slot::NewSubtask) => {
                read(slot).map(|title| Edit::AddSubtask { parent, title })
            }
            (Kind::NewProject, _) => read(Slot::ProjectName).map(Edit::AddProject),
            (Kind::Project(project), Slot::NewColumn) => {
                read(slot).map(|name| Edit::AddColumn { project, name })
            }
            (Kind::Project(project), _) => {
                let Some(name) = read(Slot::NewField) else {
                    return self.report("Alanın adı boş kalamaz.", cx);
                };
                let extra = read(Slot::NewFieldExtra).unwrap_or_default();
                let mut kind = KINDS[overlay.new_kind];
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
        let is_new_project = overlay.kind == Kind::NewProject;
        let emptied = match slot {
            Slot::NewField | Slot::NewFieldExtra => vec![Slot::NewField, Slot::NewFieldExtra],
            other => vec![other],
        };
        for slot in emptied {
            if let Some(input) = overlay.input(slot).cloned() {
                input.update(cx, |input, cx| input.set_value("", window, cx));
            }
        }
        if let Some(overlay) = &mut self.overlay {
            overlay.problem = None;
        }
        self.model.update(cx, |model, _| model.edit(edit));
        if is_new_project {
            self.close_overlay(window, cx);
            self.show(Screen::Board, window, cx);
        }
        cx.notify();
    }

    pub(super) fn overlay_layer(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let content = match self.overlay.as_ref()?.kind {
            Kind::Task(id) => self.task_window(id, window, cx)?,
            Kind::DeleteTask(id) => self.delete_task_window(id, cx)?,
            Kind::Idea(id) => self.idea_window(id, window, cx)?,
            Kind::DeleteIdea(id) => self.delete_idea_window(id, cx),
            Kind::NewProject => self.new_project_window(cx),
            Kind::Project(id) => self.project_window(id, window, cx)?,
            Kind::Search | Kind::LinkTask(_) => self.search_window(window, cx)?,
            Kind::Secret(id) => self.record_window(id, window, cx)?,
            Kind::DeleteSecret(id) => self.delete_record_window(id, cx)?,
            Kind::Apps => self.apps_window(cx),
            Kind::AppTime(id) => self.app_time_window(id, false, cx)?,
            Kind::ReportApp(id) => self.app_time_window(id, true, cx)?,
            Kind::DeleteActivity(id) => self.delete_activity_window(id, cx)?,
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .child(content)
                .children(self.preview_layer(cx))
                // Sekme tuşu alttaki ekrana geçmesin.
                .focus_trap("pencere", &self.overlay_focus)
                .into_any_element(),
        )
    }
}

/// Not editörü. `images` kapalıysa nottaki hiçbir resim adresi okunmaz.
pub(super) fn note_view(note: &str, images: bool, cx: &mut Context<Shell>) -> Entity<EditorView> {
    let note = Node::from_markdown(note);
    cx.new(|cx| {
        let mut editor = EditorView::new(note, cx.skin().editor(), cx);
        editor.set_accessible_label("Notlar", cx);
        editor.set_placeholder("Notlar. Blok eklemek için / yaz.", cx);
        editor.set_image_resolver(
            move |src| images.then(|| images::path(src))?.map(Into::into),
            cx,
        );
        editor.offer_images(images, cx);
        editor.set_checkbox(
            |checked, cx| checkbox_face(checked, cx).into_any_element(),
            cx,
        );
        editor
    })
}

/// Notu sahibine yazan değişiklik.
fn note_edit(kind: Kind, body: String) -> Option<(TypedKey, Edit)> {
    match kind {
        Kind::Task(task) => Some((("not", task, 0), Edit::SetBody { task, body })),
        Kind::Idea(idea) => {
            let edit = IdeaEdit::SetBody { idea, body };
            Some((("fikir-notu", idea, 0), Edit::Idea(edit)))
        }
        _ => None,
    }
}

/// Nottaki bağlantı yalnızca tarayıcıda ya da postada açılır; dosya ve program açmaz.
pub(super) fn is_web_link(url: &str) -> bool {
    ["https://", "http://", "mailto:"]
        .iter()
        .any(|scheme| url.starts_with(scheme))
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
fn written(value: &Value) -> String {
    match value {
        Value::Text(text) => text.clone(),
        Value::Number(number) => format_number(*number),
        Value::Date(day) => format_day(*day, today()),
        Value::Flag(_) | Value::Options(_) => String::new(),
    }
}

fn option_names(field: &Field) -> String {
    let names: Vec<_> = field.options.iter().map(|o| o.name.as_str()).collect();
    names.join(", ")
}
