//! Fikirler: hızlı ekleme, liste ve fikir penceresi.

use algodit_core::db::{
    board::Edit,
    ideas::{IdeaEdit, IdeaRow, LinkedTask},
    projects::ProjectRow,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::input::InputState, div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, chip, text_field},
        dropdown::dropdown,
        window_frame::{child_window, small_close},
    },
    screens::{
        Shell,
        overlay::{Kind, Slot},
    },
    theme::ActiveSkin as _,
};

const PROJECT_WIDTH: f32 = 220.;

pub(super) struct IdeasState {
    pub(super) add: Entity<InputState>,
    pub(super) selected: Option<i64>,
    pub(super) focus: FocusHandle,
    scroll: ScrollHandle,
    newest: Option<i64>,
}

impl IdeasState {
    pub(super) fn new(add: Entity<InputState>, focus: FocusHandle) -> Self {
        Self {
            add,
            selected: None,
            focus,
            scroll: ScrollHandle::new(),
            newest: None,
        }
    }

    /// Yeni fikri seçer; silinen ya da işe çevrilen fikri unutur.
    pub(super) fn sync(&mut self, ideas: &[IdeaRow]) {
        let known = |id| ideas.iter().any(|idea| idea.id == id);
        let newest = ideas.iter().map(|idea| idea.id).max();
        let added = newest > self.newest;
        self.newest = newest;
        if added || !self.selected.is_some_and(known) {
            self.selected = ideas.first().map(|idea| idea.id);
            self.scroll.scroll_to_item(0);
        }
    }
}

impl Shell {
    pub(super) fn ideas_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(cx.skin().gap())
            .child(self.add_idea_row(cx))
            .child(self.idea_list(cx))
            .child(self.idea_list_buttons(cx))
    }

    pub(super) fn ideas_status(&self, cx: &App) -> Vec<SharedString> {
        let data = &self.model.read(cx).data;
        let mut cells = vec![format!("{} fikir", data.ideas.len()).into()];
        let selected = self
            .ideas
            .selected
            .and_then(|id| self.model.read(cx).idea(id));
        cells.extend(selected.map(|idea| target_note(idea, &data.projects)));
        cells
    }

    pub(super) fn add_idea(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.ideas.add.read(cx).value().trim().to_owned();
        if title.is_empty() {
            return;
        }
        if self.model.update(cx, |model, cx| model.add_idea(title, cx)) {
            self.ideas
                .add
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    /// Fikri siler; notu varsa önce sorar.
    fn ask_delete_idea(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .model
            .read(cx)
            .idea(id)
            .is_some_and(|idea| idea.has_notes)
        {
            return self.open_overlay(Kind::DeleteIdea(id), window, cx);
        }
        self.close_overlay(window, cx);
        self.model.update(cx, |model, _| {
            model.edit(Edit::Idea(IdeaEdit::Delete(id)));
        });
    }

    /// Fikri işe çevirir. Penceresi açıksa oradaki başlığı kullanır.
    fn turn_into_task(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.overlay.as_ref().and_then(|o| o.input(Slot::Title));
        let title = match typed {
            Some(input) => input.read(cx).value().to_string(),
            None => match self.model.read(cx).idea(id) {
                Some(idea) => idea.title.clone(),
                None => return,
            },
        };
        if title.trim().is_empty() {
            return self.report("Ad boş kalamaz.", cx);
        }
        // Kapanırken son yazılanlar kaydedilir; not işe veritabanından geçer.
        self.close_overlay(window, cx);
        self.model
            .update(cx, |model, _| model.idea_to_task(id, &title));
    }

    fn add_idea_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child("Yeni fikir:")
            .child(
                text_field(&self.ideas.add, "Yeni fikir", cx)
                    .flex_1()
                    .min_w_0(),
            )
            .child(
                button("fikir-ekle", "Ekle")
                    .on_click(cx.listener(|this, _, window, cx| this.add_idea(window, cx))),
            )
    }

    fn idea_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let heading = |label: &'static str| {
            div()
                .px(px(10.))
                .py(px(6.))
                .bg(roles.surface)
                .raised(&roles)
                .child(label)
        };
        let ideas = self.model.read(cx).data.ideas.clone();
        let rows: Vec<_> = ideas.iter().map(|idea| self.idea_row(idea, cx)).collect();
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
                    .child(heading("Fikir").flex_1())
                    .child(heading("Proje").w(px(PROJECT_WIDTH))),
            )
            .child(
                div()
                    .id("fikir-listesi")
                    .role(Role::ListBox)
                    .aria_label("Fikirler")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.ideas.scroll)
                    .track_focus(&self.ideas.focus)
                    .tab_index(0)
                    .on_key_down(cx.listener(Self::on_idea_key))
                    .when(rows.is_empty(), |this| {
                        this.child(div().p(px(24.)).text_color(roles.ink_muted).child(
                            "Henüz fikir yok. Aklına geleni yukarıya yazıp Enter'a bas, \
                             sonra detaylandırırsın.",
                        ))
                    })
                    .children(rows),
            )
    }

    fn idea_row(&self, idea: &IdeaRow, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let id = idea.id;
        let selected = self.ideas.selected == Some(id);
        let projects = project_names(idea, &self.model.read(cx).data.projects);
        div()
            .id(("fikir", id as u64))
            .role(Role::ListBoxOption)
            .aria_label(idea.title.clone())
            .aria_selected(selected)
            .h(px(skin.shape.row))
            .flex()
            .items_center()
            .when(selected, |this| {
                this.bg(roles.selection).text_color(roles.selection_ink)
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(10.))
                    .truncate()
                    .child(idea.title.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(PROJECT_WIDTH))
                    .px(px(10.))
                    .truncate()
                    .child(projects),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.ideas.selected = Some(id);
                window.focus(&this.ideas.focus, cx);
                if event.click_count() == 2 {
                    this.open_idea(id, window, cx);
                }
                cx.notify();
            }))
            .test_support()
            .into_any_element()
    }

    /// Ok tuşları seçimi taşır, Enter fikri açar.
    fn on_idea_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ideas = &self.model.read(cx).data.ideas;
        let Some(current) = ideas
            .iter()
            .position(|idea| Some(idea.id) == self.ideas.selected)
        else {
            return;
        };
        let next = match event.keystroke.key.as_str() {
            "down" => current + 1,
            "up" => current.saturating_sub(1),
            "enter" => {
                let id = ideas[current].id;
                cx.stop_propagation();
                return self.open_idea(id, window, cx);
            }
            _ => return,
        };
        if let Some(idea) = ideas.get(next) {
            self.ideas.selected = Some(idea.id);
            self.ideas.scroll.scroll_to_item(next);
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn idea_list_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let selected = self.ideas.selected;
        let on_selected = |act: fn(&mut Self, i64, &mut Window, &mut Context<Self>)| {
            cx.listener(move |this, _: &ClickEvent, window, cx| {
                if let Some(id) = this.ideas.selected {
                    act(this, id, window, cx);
                }
            })
        };
        div()
            .flex_none()
            .flex()
            .justify_end()
            .gap_2()
            .child(
                button("fikir-sil", "Sil")
                    .disabled(selected.is_none())
                    .on_click(on_selected(Self::ask_delete_idea)),
            )
            .child(
                button("fikir-detay", "Detay")
                    .disabled(selected.is_none())
                    .on_click(on_selected(Self::open_idea)),
            )
            .child(
                button("fikir-cevir", "İşe çevir")
                    .primary()
                    .disabled(selected.is_none())
                    .on_click(on_selected(Self::turn_into_task)),
            )
    }

    // ----- Fikir penceresi -----

    pub(super) fn sync_idea(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let (Some(idea), Some(open)) = (model.idea(id), model.open_idea(id)) else {
            return;
        };
        let (title, note) = (idea.title.clone(), open.body.clone());
        self.line(Slot::Title, title, "Başlık", window, cx);
        self.sync_note(&note, window, cx);
    }

    /// Fikir okunana kadar pencere çizilmez; yerel veritabanında bu bir andır.
    pub(super) fn idea_window(
        &self,
        id: i64,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let model = self.model.read(cx);
        let tasks = model.open_idea(id)?.tasks.clone();
        let idea = model.idea(id)?.clone();
        let skin = cx.skin();
        let (gap, pad) = (skin.gap(), skin.pad());
        let view = window.viewport_size();
        let shell = cx.entity();
        let content = child_window(idea.title.clone(), cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w((view.width - px(48.)).min(px(720.)))
        .h((view.height - px(48.)).min(px(640.)))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p(pad)
                .flex()
                .flex_col()
                .gap(gap)
                .children(self.title_and_body(cx))
                .child(self.idea_projects(&idea, cx))
                .child(self.idea_tasks(id, &tasks, cx)),
        )
        .child(self.idea_buttons(&idea, cx));
        Some(content.into_any_element())
    }

    /// Fikrin bağlı olduğu projeler; birden çok seçilebilir.
    fn idea_projects(&self, idea: &IdeaRow, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let muted = cx.skin().roles.ink_muted;
        let projects = &self.model.read(cx).data.projects;
        let row = div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child("Projeler:");
        if projects.is_empty() {
            return row.child(
                div()
                    .text_color(muted)
                    .child("Henüz proje yok, Board'da ekleyebilirsin."),
            );
        }
        let ids: Vec<i64> = projects.iter().map(|project| project.id).collect();
        let linked: Vec<usize> = (0..ids.len())
            .filter(|index| idea.project_ids.contains(&ids[*index]))
            .collect();
        let names = projects.iter().map(|project| project.name.clone());
        let (id, chosen, model) = (idea.id, linked.clone(), self.model.clone());
        let list = dropdown("fikir-projeler", "Projeler", move |index, _, cx| {
            let edit = IdeaEdit::SetProject {
                idea: id,
                project: ids[index],
                linked: !chosen.contains(&index),
            };
            model.update(cx, |model, _| model.edit(Edit::Idea(edit)));
        })
        .items(names)
        .multiple(linked);
        row.child(div().flex_1().min_w_0().child(list))
    }

    /// Fikrin bağlı olduğu işler; tıklanınca açılır.
    fn idea_tasks(
        &self,
        idea: i64,
        tasks: &[LinkedTask],
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let shell = cx.entity();
        let linked: Vec<_> = tasks
            .iter()
            .map(|task| {
                let (id, shell) = (task.id, shell.clone());
                div()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .id(("fikir-isi", id as u64))
                            .role(Role::Button)
                            .aria_label(format!("İşi aç: {}", task.title))
                            .min_w_0()
                            .max_w(px(220.))
                            .cursor_pointer()
                            .when(task.done, |this| this.line_through())
                            .child(chip(task.title.clone(), None, cx))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_task(id, window, cx);
                            }))
                            .test_support(),
                    )
                    .child(small_close(
                        ("fikir-isi-ayir", id as u64),
                        format!("Bağı kaldır: {}", task.title),
                        cx,
                        move |_, cx| {
                            shell.update(cx, |this, cx| this.link_task(idea, id, false, cx));
                        },
                    ))
            })
            .collect();
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child("İşler:")
            .child(
                div()
                    .id("fikir-isleri")
                    .flex_1()
                    .min_w_0()
                    .max_h(px(52.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .children(linked),
            )
            .child(button("fikir-ise-bagla", "İşe bağla").on_click(cx.listener(
                move |this, _, window, cx| {
                    this.open_search(Some(idea), window, cx);
                },
            )))
    }

    fn idea_buttons(&self, idea: &IdeaRow, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let (pad, roles) = (skin.pad(), skin.roles);
        let id = idea.id;
        let problem = self.overlay.as_ref().and_then(|o| o.problem.clone());
        let (note, color) = match problem {
            Some(problem) => (problem, roles.danger),
            None => {
                let projects = &self.model.read(cx).data.projects;
                (target_note(idea, projects), roles.ink_muted)
            }
        };
        div()
            .flex_none()
            .px(pad)
            .pb(pad)
            .flex()
            .items_center()
            .gap_2()
            .child(button("fikir-penceresi-sil", "Sil").on_click(cx.listener(
                move |this, _, window, cx| {
                    this.ask_delete_idea(id, window, cx);
                },
            )))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px_2()
                    .truncate()
                    .text_color(color)
                    .child(note),
            )
            .child(
                button("fikir-kapat", "Kapat")
                    .on_click(cx.listener(|this, _, window, cx| this.close_overlay(window, cx))),
            )
            .child(
                button("fikir-penceresi-cevir", "İşe çevir")
                    .primary()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.turn_into_task(id, window, cx);
                    })),
            )
    }

    pub(super) fn delete_idea_window(&self, id: i64, cx: &mut Context<Self>) -> AnyElement {
        let title = self.model.read(cx).idea(id).map(|idea| idea.title.clone());
        let title = title.unwrap_or_default();
        let message = format!("“{title}” silinsin mi? Notları da silinir.");
        self.confirm_delete(
            "Fikri sil",
            message,
            move |model| model.edit(Edit::Idea(IdeaEdit::Delete(id))),
            cx,
        )
    }
}

fn project_names(idea: &IdeaRow, projects: &[ProjectRow]) -> String {
    let linked = projects.iter().filter(|p| idea.project_ids.contains(&p.id));
    let names: Vec<_> = linked.map(|project| project.name.as_str()).collect();
    names.join(", ")
}

/// Fikrin işe çevrilince nereye gideceği.
fn target_note(idea: &IdeaRow, projects: &[ProjectRow]) -> SharedString {
    let target = idea.target();
    match projects.iter().find(|project| Some(project.id) == target) {
        Some(project) => format!("İşe çevrilince: {} projesi", project.name).into(),
        None => "İşe çevrilince: Bugün listesi".into(),
    }
}
