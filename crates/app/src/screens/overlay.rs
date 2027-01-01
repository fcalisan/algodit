//! Ana pencerenin üstünde açılan kısa pencereler. İş, fikir ve proje kendi
//! penceresinde açılır (`item`).

use algodit_core::db::{board::Edit, recorder::Shown, search::Target};
use algodit_editor::EditorView;
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, Styled as _, Subscription, Window,
    base::FocusTrapElement as _,
    component::input::{InputEvent, InputState},
    div, px,
};

use crate::{
    components::{
        controls::{button, text_field},
        window_frame::{child_window, confirm_delete},
    },
    model::{Connection, Model},
    platform::window::open_item,
    screens::{
        Screen, Shell,
        item::delete_message,
        records::RecordLine,
        search::{Purpose, SearchBox, SearchEvent},
    },
    theme::ActiveSkin as _,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// Notu, alt işi ya da tekrarı olan iş silinmeden önce sorulur.
    DeleteTask(i64),
    /// Notu olan fikir silinmeden önce sorulur.
    DeleteIdea(i64),
    DeleteProject(i64),
    NewProject,
    Search,
    /// Kasadaki kayıt.
    Secret(i64),
    DeleteSecret(i64),
    /// Süresi sayılacak programlar.
    Apps,
    /// Kilitli siteler.
    Sites,
    /// Müzik bağlantıları.
    Links,
    /// Programda geçen sürenin ayrıntısı.
    AppTime(i64),
    /// Aynısı, son tur için.
    ReportApp(i64),
    DeleteActivity(i64),
}

pub(super) struct Overlay {
    pub(super) kind: Kind,
    /// Yeni projenin adı, kasa kaydının başlığı, kilitlenecek site ya da müzik
    /// bağlantısı.
    pub(super) name: Option<Entity<InputState>>,
    pub(super) body: Option<Entity<EditorView>>,
    pub(super) problem: Option<SharedString>,
    search: Option<Entity<SearchBox>>,
    /// Kasa kaydının satırları.
    pub(super) record_lines: Vec<RecordLine>,
    pub(super) subscriptions: Vec<Subscription>,
}

impl Shell {
    pub(super) fn open_task(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        open_item(Shown::Task(id), &self.model, window, cx);
    }

    pub(super) fn open_idea(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        open_item(Shown::Idea(id), &self.model, window, cx);
    }

    pub(super) fn open_overlay(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        self.close_overlay(window, cx);
        self.overlay = Some(Overlay {
            kind,
            name: None,
            body: None,
            problem: None,
            search: None,
            record_lines: Vec::new(),
            subscriptions: Vec::new(),
        });
        window.focus(&self.overlay_focus, cx);
        self.sync_overlay(window, cx);
        cx.notify();
    }

    pub(super) fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(overlay) = self.overlay.take() else {
            return;
        };
        if matches!(overlay.kind, Kind::Secret(_)) {
            self.model.update(cx, |model, _| {
                model.flush_typed();
                model.drop_draft();
            });
        }
        self.focus_screen_keys(window, cx);
        cx.notify();
    }

    /// Kasa kaydının kutularını okunan veriye göre kurar. Silinmesi sorulan şey
    /// bu arada kendi penceresinden silindiyse soru kapanır.
    pub(super) fn sync_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = self.overlay.as_ref().map(|overlay| overlay.kind) else {
            return;
        };
        let model = self.model.read(cx);
        match kind {
            Kind::Secret(id) | Kind::DeleteSecret(id) => self.sync_record(id, window, cx),
            Kind::DeleteTask(id) if model.task(id).is_none() => self.close_overlay(window, cx),
            Kind::DeleteIdea(id) if model.idea(id).is_none() => self.close_overlay(window, cx),
            Kind::DeleteProject(id) if !model.can_delete_project(id) => {
                self.close_overlay(window, cx);
            }
            _ => {}
        }
    }

    pub(super) fn report(&mut self, problem: impl Into<SharedString>, cx: &mut Context<Self>) {
        if let Some(overlay) = &mut self.overlay {
            overlay.problem = Some(problem.into());
        }
        cx.notify();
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
            return self.open_overlay(Kind::DeleteTask(id), window, cx);
        }
        self.model.update(cx, |model, _| model.delete_task(id));
    }

    // ----- Arama -----

    pub(super) fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.model.read(cx).connection, Connection::Ready) {
            return;
        }
        self.open_overlay(Kind::Search, window, cx);
        let search = SearchBox::open(&self.model, Purpose::Open, window, cx);
        let events = cx.subscribe_in(&search, window, |this, _, event, window, cx| {
            this.close_overlay(window, cx);
            match event {
                SearchEvent::Picked(Target::Task(id)) => this.open_task(*id, window, cx),
                SearchEvent::Picked(Target::Idea(id)) => this.open_idea(*id, window, cx),
                SearchEvent::Picked(Target::Project(id)) => {
                    let open = Edit::OpenProject(*id);
                    this.model.update(cx, |model, _| model.edit(open));
                    this.show(Screen::Board, window, cx);
                }
                SearchEvent::NewIdea | SearchEvent::Closed => {}
            }
        });
        if let Some(overlay) = &mut self.overlay {
            overlay.search = Some(search);
            overlay.subscriptions.push(events);
        }
    }

    // ----- Yeni proje -----

    pub(super) fn open_new_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_overlay(Kind::NewProject, window, cx);
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Projenin adı"));
        name.update(cx, |name, cx| name.focus(window, cx));
        let events = cx.subscribe_in(&name, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.add_project(window, cx);
            }
        });
        if let Some(overlay) = &mut self.overlay {
            overlay.name = Some(name);
            overlay.subscriptions.push(events);
        }
    }

    fn add_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.overlay.as_ref().and_then(|o| o.name.as_ref());
        let name = name.map(|name| name.read(cx).value().trim().to_owned());
        let Some(name) = name.filter(|name| !name.is_empty()) else {
            return;
        };
        self.model
            .update(cx, |model, _| model.edit(Edit::AddProject(name)));
        self.show(Screen::Board, window, cx);
    }

    fn new_project_window(&self, cx: &mut Context<Self>) -> AnyElement {
        let name = self.overlay.as_ref().and_then(|o| o.name.as_ref());
        let shell = cx.entity();
        child_window("Yeni proje", cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w(px(440.))
        .child(
            div()
                .p(px(20.))
                .flex()
                .flex_col()
                .gap(cx.skin().pad())
                .children(name.map(|name| text_field(name, "Projenin adı", cx)))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(button("vazgec", "Vazgeç").on_click(
                            cx.listener(|this, _, window, cx| this.close_overlay(window, cx)),
                        ))
                        .child(button("proje-olustur", "Oluştur").primary().on_click(
                            cx.listener(|this, _, window, cx| this.add_project(window, cx)),
                        )),
                ),
        )
        .into_any_element()
    }

    // ----- Çizim -----

    fn delete_task_window(&self, id: i64, cx: &mut Context<Self>) -> Option<AnyElement> {
        let message = delete_message(self.model.read(cx).task(id)?);
        Some(self.confirm_delete("İşi sil", message, move |model| model.delete_task(id), cx))
    }

    pub(super) fn confirm_delete(
        &self,
        title: &'static str,
        message: String,
        delete: impl Fn(&mut Model) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let close = {
            let shell = cx.entity();
            move |window: &mut Window, cx: &mut gpui_kit::App| {
                shell.update(cx, |this, cx| this.close_overlay(window, cx));
            }
        };
        let (closed, model) = (close.clone(), self.model.clone());
        confirm_delete(title, message, cx, close, move |window, cx| {
            closed(window, cx);
            model.update(cx, |model, _| delete(model));
        })
        .into_any_element()
    }

    pub(super) fn overlay_layer(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let overlay = self.overlay.as_ref()?;
        let content = match overlay.kind {
            Kind::DeleteTask(id) => self.delete_task_window(id, cx)?,
            Kind::DeleteIdea(id) => self.delete_idea_window(id, cx),
            Kind::DeleteProject(id) => self.delete_project_window(id, cx)?,
            Kind::NewProject => self.new_project_window(cx),
            Kind::Search => overlay.search.clone()?.into_any_element(),
            Kind::Secret(id) => self.record_window(id, window, cx)?,
            Kind::DeleteSecret(id) => self.delete_record_window(id, cx)?,
            Kind::Apps => self.apps_window(cx),
            Kind::Sites => self.sites_window(cx)?,
            Kind::Links => self.links_window(cx)?,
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
                // Sekme tuşu alttaki ekrana geçmesin.
                .focus_trap("pencere", &self.overlay_focus)
                .into_any_element(),
        )
    }
}
