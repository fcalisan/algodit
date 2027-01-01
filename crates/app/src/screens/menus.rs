//! Ana penceredeki sağ tık menüleri: iş, fikir ve proje.

use algodit_core::db::{board::Edit, ideas::IdeaEdit, projects::View, recorder::Shown};
use gpui_kit::{AnyElement, App, Context, Entity, Pixels, Point, Window};

use crate::{
    components::menu::{Entry, Item, Menu, item, more},
    model::{Format, Model, today},
    platform::window::open_item,
    screens::{Screen, Shell, item::delete_project_message, overlay::Kind},
    theme::ActiveSkin as _,
};

impl Shell {
    pub(super) fn open_menu(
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

    /// Bugün'deki ya da Board'daki işin menüsü.
    pub(super) fn open_task_menu(
        &mut self,
        id: i64,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let model = self.model.read(cx);
        let Some(task) = model.task(id).cloned() else {
            return;
        };
        let (data, active) = (&model.data, model.is_active(id));
        let start = if model.active.is_some() {
            item(
                "Odağa dön",
                act(cx, |this, window, cx| this.show(Screen::Focus, window, cx)),
            )
        } else {
            let start = act(cx, move |this, window, cx| this.start_task(id, window, cx));
            item("Başla", start).disabled(task.done)
        };
        let detail = act(cx, move |this, window, cx| this.open_task(id, window, cx));
        let toggle = act(cx, move |this, _, cx| {
            this.model.update(cx, |model, cx| model.toggle_done(id, cx));
        });
        let done = if task.done { "Bitmedi yap" } else { "Bitir" };
        let mut entries = vec![
            start.into(),
            item("Detay", detail).into(),
            item(done, toggle).into(),
            Entry::Line,
        ];

        let day = task.planned_for();
        let on_day = |label: &'static str, to| {
            let edit = Edit::SetDay { task: id, day: to };
            item(label, self.edit_act(edit)).disabled(task.done || day == to)
        };
        entries.push(on_day("Bugüne al", Some(today())).into());
        entries.push(on_day("Yarına al", today().tomorrow().ok()).into());
        // Projesiz iş günsüz kalamaz.
        if task.project_id.is_some() && day.is_some() {
            entries.push(on_day("Gününü kaldır", None).into());
        }
        entries.push(Entry::Line);

        let board = model.board().filter(|board| {
            self.screen == Screen::Board && task.project_id == Some(board.project.id)
        });
        if let Some(board) = board {
            let columns = board.columns.iter().map(|column| {
                let to = column.id;
                let move_card = act(cx, move |this, _, cx| {
                    this.model
                        .update(cx, |model, cx| model.move_card(id, Some(to), None, cx));
                });
                let is_here = !task.done && task.column_id == Some(to);
                item(column.name.clone(), move_card)
                    .ticked(is_here)
                    .disabled(is_here)
            });
            entries.push(more("Sütun", columns).into());
        }
        let project = |name: String, project| {
            let edit = Edit::SetProject { task: id, project };
            item(name, self.edit_act(edit)).ticked(task.project_id == project)
        };
        let projects = data
            .projects
            .iter()
            .map(|row| project(row.name.clone(), Some(row.id)));
        entries.push(
            more(
                "Proje",
                [project("Yok".into(), None)].into_iter().chain(projects),
            )
            .into(),
        );
        let category = |name: String, category| {
            let edit = Edit::SetCategory { task: id, category };
            item(name, self.edit_act(edit)).ticked(task.category_id == category)
        };
        let categories = data
            .categories
            .iter()
            .map(|row| category(row.name.clone(), Some(row.id)).tagged(cx.skin().tag(row.color)));
        let categories = [category("Yok".into(), None)].into_iter().chain(categories);
        entries.push(more("Kategori", categories).into());
        let export = more("Dışa aktar", export_items(id, &self.model));
        entries.extend([Entry::Line, export.into()]);

        let delete = act(cx, move |this, window, cx| this.ask_delete(id, window, cx));
        entries.extend([Entry::Line, item("Sil", delete).disabled(active).into()]);
        self.open_menu(at, entries, window, cx);
    }

    pub(super) fn open_idea_menu(
        &mut self,
        id: i64,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let model = self.model.read(cx);
        let Some(idea) = model.idea(id) else {
            return;
        };
        let projects = model.data.projects.iter().map(|project| {
            let linked = idea.project_ids.contains(&project.id);
            let edit = Edit::Idea(IdeaEdit::SetProject {
                idea: id,
                project: project.id,
                linked: !linked,
            });
            item(project.name.clone(), self.edit_act(edit)).ticked(linked)
        });
        let entries = vec![
            item(
                "Detay",
                act(cx, move |this, window, cx| this.open_idea(id, window, cx)),
            )
            .into(),
            item(
                "İşe çevir",
                act(cx, move |this, window, cx| {
                    this.turn_into_task(id, window, cx);
                }),
            )
            .into(),
            more("Projeler", projects).into(),
            Entry::Line,
            item(
                "Sil",
                act(cx, move |this, window, cx| {
                    this.ask_delete_idea(id, window, cx);
                }),
            )
            .into(),
        ];
        self.open_menu(at, entries, window, cx);
    }

    /// Board'da açık olan projenin menüsü.
    pub(super) fn open_project_menu(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let model = self.model.read(cx);
        let Some(project) = model.board().map(|board| &board.project) else {
            return;
        };
        let (id, view) = (project.id, project.view());
        let show = |label: &'static str, to: View| -> Item {
            let edit = Edit::SetView { id, view: to };
            item(label, self.edit_act(edit)).ticked(view == to)
        };
        let entries = vec![
            item(
                "Proje özellikleri",
                act(cx, move |this, window, cx| {
                    open_item(Shown::Project(id), &this.model, window, cx);
                }),
            )
            .into(),
            show("Kanban", View::Board).into(),
            show("Liste", View::List).into(),
            Entry::Line,
            item("Yeni proje", act(cx, Self::open_new_project)).into(),
            Entry::Line,
            item(
                "Projeyi sil",
                act(cx, move |this, window, cx| {
                    this.open_overlay(Kind::DeleteProject(id), window, cx);
                }),
            )
            .disabled(!model.can_delete_project(id))
            .into(),
        ];
        self.open_menu(at, entries, window, cx);
    }

    pub(super) fn delete_project_window(
        &self,
        id: i64,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let projects = &self.model.read(cx).data.projects;
        let name = &projects.iter().find(|project| project.id == id)?.name;
        let message = delete_project_message(name);
        let delete = move |model: &mut Model| model.edit(Edit::DeleteProject(id));
        Some(self.confirm_delete("Projeyi sil", message, delete, cx))
    }

    fn edit_act(&self, edit: Edit) -> impl Fn(&mut Window, &mut App) + 'static + use<> {
        let model = self.model.clone();
        move |_, cx| model.update(cx, |model, _| model.edit(edit.clone()))
    }
}

/// İşi dosyaya yazan iki satır.
pub(super) fn export_items(id: i64, model: &Entity<Model>) -> [Item; 2] {
    [
        ("PDF olarak", Format::Pdf),
        ("Markdown olarak", Format::Markdown),
    ]
    .map(|(label, format)| {
        let model = model.clone();
        item(label, move |_, cx| {
            model.update(cx, |model, cx| model.export_task(id, format, cx));
        })
    })
}

/// Menüden seçilince ekranda çalışan eylem.
pub(super) fn act<T, F>(
    cx: &Context<T>,
    act: F,
) -> impl Fn(&mut Window, &mut App) + 'static + use<T, F>
where
    T: 'static,
    F: Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
{
    let screen = cx.weak_entity();
    move |window, cx| {
        screen.update(cx, |this, cx| act(this, window, cx)).ok();
    }
}
