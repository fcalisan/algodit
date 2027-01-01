//! İşin, fikrin ve proje özelliklerinin kendi penceresi. Birkaçı birlikte açık
//! durabilir; her biri yalnızca gösterdiği şeyin kutularını tutar.

mod drawings;
mod idea;
mod images;
mod lines;
mod project;
mod task;

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use algodit_core::{
    db::{board::Edit, ideas::IdeaEdit, recorder::Shown, search::Target, tasks::TaskRow},
    drawing::Drawing,
};
use algodit_editor::{EditorEvent, EditorView};
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, Render, SharedString, Styled as _, Subscription, Window,
    WindowBounds, base::FocusTrapElement as _, component::slider::SliderState, div,
};

use crate::{
    components::{
        image_toolbar::image_toolbar,
        menu::{Entry, Menu},
        note_toolbar::note_toolbar,
        table_menu::OpenMenu,
        window_frame::{confirm_delete, window_frame},
    },
    model::{Model, NewImage},
    platform::window::{open_item, with_main_window},
    screens::{
        CloseOverlay, CloseWindow, ShowDetail,
        menus::act,
        notes::{is_web_link, note_field, note_view, title_field},
        on_main_keys,
        search::{Purpose, SearchBox, SearchEvent},
    },
    theme::ActiveSkin as _,
};

use images::Preview;
use lines::{Line, Slot};

pub use idea::target_note;

/// Silinmeden önce sorulanlar.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Doomed {
    /// Pencerenin gösterdiği iş, fikir ya da proje.
    Item,
    Field(i64),
}

pub struct ItemWindow {
    model: Entity<Model>,
    shown: Shown,
    focus: FocusHandle,
    /// Üstte açılan soru ya da arama; sekme tuşu altına geçmesin.
    layer_focus: FocusHandle,
    title: SharedString,
    body: Option<Entity<EditorView>>,
    /// Not okunmadan gelen görseller.
    arriving: Vec<NewImage>,
    /// Not editörünün çizildiği tema.
    skin: &'static str,
    lines: HashMap<Slot, Line>,
    sliders: HashMap<i64, (Entity<SliderState>, Subscription)>,
    /// Elle değiştirilen ama henüz bırakılmayan kutular.
    dirty: HashSet<Slot>,
    problem: Option<SharedString>,
    /// Adı yerinde değiştirilen alt iş.
    renaming: Option<i64>,
    /// Sağ tık menüsü.
    menu: Option<Entity<Menu>>,
    /// Yeni alanın türü.
    new_kind: usize,
    /// Onay bekleyen silme.
    doomed: Option<Doomed>,
    /// Notta çizili duran şemalar.
    sketches: HashMap<i64, Rc<Drawing>>,
    /// Nottaki resmin önizlemesi.
    preview: Option<Preview>,
    /// Fikre bağlanacak iş aranıyor.
    search: Option<(Entity<SearchBox>, Subscription)>,
    subscriptions: Vec<Subscription>,
}

impl ItemWindow {
    pub fn new(
        shown: Shown,
        model: Entity<Model>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            this.update(cx, |this, cx| this.put_away(window, cx)).ok();
            true
        });
        let subscriptions = vec![
            cx.observe_in(&model, window, |this, _, window, cx| this.sync(window, cx)),
            // Odaktaki öğe ekrandan kalkınca kısayollar ana pencereye kaçmasın.
            cx.on_focus_lost(window, |this, window, cx| {
                window.focus(&this.focus, cx);
            }),
        ];
        model.update(cx, |model, _| model.show(shown));
        Self {
            model,
            shown,
            focus,
            layer_focus: cx.focus_handle(),
            title: SharedString::default(),
            body: None,
            arriving: Vec::new(),
            skin: cx.skin().id,
            lines: HashMap::new(),
            sliders: HashMap::new(),
            dirty: HashSet::new(),
            problem: None,
            renaming: None,
            menu: None,
            new_kind: 0,
            doomed: None,
            sketches: HashMap::new(),
            preview: None,
            search: None,
            subscriptions,
        }
    }

    /// Kutuları okunan veriye göre kurar. Yazılmakta olan kutuya dokunmaz.
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.read(cx).is_gone(self.shown) {
            return self.leave(window, cx);
        }
        let title = match self.shown {
            Shown::Task(id) => self.sync_task(id, window, cx),
            Shown::Idea(id) => self.sync_idea(id, window, cx),
            Shown::Project(id) => self.sync_project(id, window, cx),
        };
        if let Some(title) = title.filter(|title| *title != self.title) {
            window.set_window_title(&title);
            self.title = title;
        }
        if self.skin != cx.skin().id {
            self.skin = cx.skin().id;
            if let Some(body) = &self.body {
                body.update(cx, |body, cx| body.set_theme(cx.skin().editor(), cx));
            }
            self.sketches.clear();
        }
        self.sync_drawings(cx);
        cx.notify();
    }

    /// Not editörünü bir kez kurar; sonra not yalnızca buradan değişir.
    fn sync_note(&mut self, note: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.body.is_some() {
            return;
        }
        let body = note_view(note, Some(&self.model), cx);
        let changes = |this: &mut Self,
                       body: &Entity<EditorView>,
                       event: &EditorEvent,
                       window: &mut Window,
                       cx: &mut Context<Self>| match event {
            // Açılışta gelmez: not yalnızca değiştirilince yazılır.
            EditorEvent::Changed => {
                let body = body.read(cx).doc().to_markdown();
                let (key, edit) = match this.shown {
                    Shown::Task(task) => (("not", task, 0), Edit::SetBody { task, body }),
                    Shown::Idea(idea) => {
                        let edit = IdeaEdit::SetBody { idea, body };
                        (("fikir-notu", idea, 0), Edit::Idea(edit))
                    }
                    Shown::Project(_) => return,
                };
                this.model
                    .update(cx, |model, cx| model.edit_typed(key, edit, cx));
            }
            EditorEvent::LinkClicked(url) if is_web_link(url) => cx.open_url(url),
            EditorEvent::ImageWanted => this.pick_images(window, cx),
            EditorEvent::ImagesGiven(images) => this.add_images(images.clone(), window, cx),
            EditorEvent::DrawingWanted => this.add_drawing(window, cx),
            EditorEvent::ImageOpened => match this.selected_drawing(cx) {
                Some(id) => this.open_drawing(id, window, cx),
                None => this.open_preview(window, cx),
            },
            _ => {}
        };
        self.subscriptions.extend([
            cx.subscribe_in(&body, window, changes),
            cx.observe_in(&body, window, |this, _, window, cx| {
                this.sync_caption(window, cx);
            }),
        ]);
        self.body = Some(body);
        for image in std::mem::take(&mut self.arriving) {
            self.append_image(&image, cx);
        }
    }

    // ----- Kapanma -----

    /// Yazılanları kaydeder ve pencereyi kapatır.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.put_away(window, cx);
        window.remove_window();
    }

    /// Gösterilen artık yok: kutularda kalan yazılmadan kapanır.
    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dirty.clear();
        self.close(window, cx);
    }

    /// Pencere kapanmadan ya da programdan çıkılmadan önce.
    pub fn put_away(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_all(window, cx);
        let size = match window.window_bounds() {
            // Büyütülmüş boy hatırlansaydı her yeni pencere ekranı kaplardı.
            WindowBounds::Windowed(bounds) if !window.is_maximized() => Some(bounds.size),
            _ => None,
        };
        let shown = self.shown;
        self.model.update(cx, |model, _| {
            if let Some(size) = size {
                model.keep_size(shown, [size.width.into(), size.height.into()]);
            }
            model.hide(shown);
        });
    }

    /// `Esc` en üsttekini kapatır: önizleme, arama, soru, alt işin kutusu, sonra
    /// pencere.
    fn step_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.close_preview(window, cx) {
            return;
        }
        if self.search.take().is_some() || self.doomed.take().is_some() {
            window.focus(&self.focus, cx);
            return cx.notify();
        }
        if let Some(subtask) = self.renaming {
            return self.forget_subtask_name(subtask, window, cx);
        }
        self.close(window, cx);
    }

    fn open_menu(
        &mut self,
        at: Point<Pixels>,
        entries: Vec<Entry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let close = act(cx, |this, _, cx| {
            this.menu = None;
            cx.notify();
        });
        self.menu = Some(Menu::open(at, entries, close, window, cx));
        cx.notify();
    }

    // ----- Başka pencereler -----

    fn open(&mut self, shown: Shown, window: &mut Window, cx: &mut Context<Self>) {
        open_item(shown, &self.model, window, cx);
    }

    /// İşi ana pencerede başlatır; bu pencere açık kalır.
    fn start(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_all(window, cx);
        with_main_window(&self.model, cx, move |shell, window, cx| {
            shell.start_task(id, window, cx);
        });
    }

    fn open_link_search(&mut self, idea: i64, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.layer_focus, cx);
        let search = SearchBox::open(&self.model, Purpose::LinkTask, window, cx);
        let events = cx.subscribe_in(&search, window, move |this, _, event, window, cx| {
            this.search = None;
            window.focus(&this.focus, cx);
            if let SearchEvent::Picked(Target::Task(task)) = event {
                this.link_task(idea, *task, true, cx);
            }
            cx.notify();
        });
        self.search = Some((search, events));
        cx.notify();
    }

    // ----- Silme -----

    fn set_doomed(&mut self, doomed: Option<Doomed>, window: &mut Window, cx: &mut Context<Self>) {
        self.doomed = doomed;
        // Proje, soruyu alt satırında sorar.
        let asks = doomed.is_some() && !matches!(self.shown, Shown::Project(_));
        window.focus(if asks { &self.layer_focus } else { &self.focus }, cx);
        cx.notify();
    }

    /// Siler; geri getirilemeyecek bir şey varsa önce sorar.
    fn ask_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_all(window, cx);
        let model = self.model.read(cx);
        // Son yazılan not henüz okunmamış olabilir.
        let has_notes = self
            .body
            .as_ref()
            .is_some_and(|body| !body.read(cx).doc().to_markdown().trim().is_empty());
        let asks = match self.shown {
            Shown::Task(id) if model.is_active(id) => return,
            Shown::Task(id) => model
                .task(id)
                .is_some_and(|task| has_notes || task.subtasks > 0 || task.repeats_on()),
            Shown::Idea(_) => has_notes,
            Shown::Project(_) => true,
        };
        if asks {
            self.set_doomed(Some(Doomed::Item), window, cx);
        } else {
            self.delete(window, cx);
        }
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown;
        self.leave(window, cx);
        self.model.update(cx, |model, _| match shown {
            Shown::Task(id) => model.delete_task(id),
            Shown::Idea(id) => model.edit(Edit::Idea(IdeaEdit::Delete(id))),
            Shown::Project(id) => model.edit(Edit::DeleteProject(id)),
        });
    }

    // ----- Çizim -----

    fn title_and_note(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let title = self.input(Slot::Title).map(|input| title_field(input, cx));
        let note = self.body.as_ref().map(|editor| {
            let this = cx.weak_entity();
            let open_menu: OpenMenu = Rc::new(move |entries, at, window, cx| {
                this.update(cx, |this, cx| this.open_menu(at, entries, window, cx))
                    .ok();
            });
            let toolbar = match editor.read(cx).selected_image() {
                Some(image) => {
                    let caption = self.input(Slot::Caption);
                    let edit = self.selected_drawing(cx).map(|id| {
                        cx.listener(move |this, _: &(), window, cx| {
                            this.open_drawing(id, window, cx);
                        })
                    });
                    image_toolbar(&image, editor, caption, edit, cx)
                }
                None => {
                    let image = cx.listener(|this, _, window, cx| this.pick_images(window, cx));
                    let drawing = cx.listener(|this, _, window, cx| this.add_drawing(window, cx));
                    let add = (image, drawing);
                    note_toolbar(editor, Some(add), open_menu.clone(), cx)
                }
            };
            note_field(editor, toolbar, open_menu, cx)
        });
        title.into_iter().chain(note).collect()
    }

    /// Alt satırdaki sorun: kutununki, yoksa son kayıt hatası.
    fn shown_problem(&self, cx: &App) -> Option<SharedString> {
        self.problem.clone().or_else(|| {
            let error = self.model.read(cx).error.as_ref()?;
            Some(format!("Kaydedilemedi: {error}").into())
        })
    }

    fn delete_question(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.doomed != Some(Doomed::Item) {
            return None;
        }
        let model = self.model.read(cx);
        let (title, message) = match self.shown {
            Shown::Task(id) => ("İşi sil", delete_message(model.task(id)?)),
            Shown::Idea(_) => ("Fikri sil", delete_idea_message(&self.title)),
            Shown::Project(_) => return None,
        };
        let (cancel, delete) = (cx.weak_entity(), cx.weak_entity());
        let question = confirm_delete(
            title,
            message,
            cx,
            move |window, cx| {
                cancel
                    .update(cx, |this, cx| this.set_doomed(None, window, cx))
                    .ok();
            },
            move |window, cx| {
                delete.update(cx, |this, cx| this.delete(window, cx)).ok();
            },
        );
        Some(question.into_any_element())
    }

    /// Pencerenin üstünde açılan soru ya da arama.
    fn layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let content = match &self.search {
            Some((search, _)) => search.clone().into_any_element(),
            None => self.delete_question(cx)?,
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
                .focus_trap("soru", &self.layer_focus)
                .into_any_element(),
        )
    }
}

impl Render for ItemWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Okunana kadar pencere boştur; yerel veritabanında bu bir andır.
        let content = match self.shown {
            Shown::Task(id) => self.task_content(id, cx),
            Shown::Idea(id) => self.idea_content(id, cx),
            Shown::Project(id) => self.project_content(id, cx),
        };
        let this = cx.weak_entity();
        let frame = window_frame(Some(self.title.clone()), cx, move |window, cx| {
            this.update(cx, |this, cx| this.close(window, cx)).ok();
        })
        .track_focus(&self.focus)
        .on_action(cx.listener(|this, _: &CloseOverlay, window, cx| this.step_back(window, cx)))
        .on_action(cx.listener(|this, _: &CloseWindow, window, cx| this.close(window, cx)))
        .on_action(|_: &ShowDetail, _, _| {})
        .children(content.into_iter().flatten())
        .children(self.layer(cx))
        .children(self.preview_layer(cx))
        .children(self.menu.clone());
        let model = self.model.clone();
        on_main_keys(frame, move |action, _, cx| {
            with_main_window(&model, cx, move |_, window, cx| {
                window.dispatch_action(action, cx);
            });
        })
    }
}

pub fn delete_message(task: &TaskRow) -> String {
    let mut message = format!("“{}” silinsin mi?", task.title);
    message += &match (task.has_notes, task.subtasks) {
        (false, 0) => String::new(),
        (true, 0) => " Notları da silinir.".to_owned(),
        (true, count) => format!(" Notları ve {count} alt işi de silinir."),
        (false, count) => format!(" {count} alt işi de silinir."),
    };
    if task.repeats_on() {
        message += " Bir daha tekrarlanmaz.";
    }
    message
}

pub fn delete_project_message(name: &str) -> String {
    format!("“{name}” silinsin mi? Bütün işleri ve notları da silinir. Puanların kalır.")
}

pub fn delete_idea_message(title: &str) -> String {
    format!("“{title}” silinsin mi? Notları da silinir.")
}
