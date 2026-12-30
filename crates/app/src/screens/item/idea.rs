//! Fikir penceresi: başlık, not, projeler ve bağlı işler.

use algodit_core::db::{
    board::Edit,
    ideas::{IdeaEdit, IdeaRow, LinkedTask},
    projects::ProjectRow,
    recorder::Shown,
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::{ItemWindow, lines::Slot};
use crate::{
    components::{
        controls::{button, chip},
        dropdown::dropdown,
        title_bar::small_close,
    },
    theme::ActiveSkin as _,
};

impl ItemWindow {
    pub(super) fn sync_idea(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        let model = self.model.read(cx);
        let title = model.idea(id)?.title.clone();
        let note = model.open_idea(id)?.body.clone();
        self.line(Slot::Title, title.clone(), "Başlık", window, cx);
        self.sync_note(&note, window, cx);
        Some(title.into())
    }

    pub(super) fn idea_content(&self, id: i64, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let model = self.model.read(cx);
        let tasks = model.open_idea(id)?.tasks.clone();
        let idea = model.idea(id)?.clone();
        let content = div()
            .flex_1()
            .min_h_0()
            .p(cx.skin().pad())
            .flex()
            .flex_col()
            .gap(cx.skin().gap())
            .children(self.title_and_note(cx))
            .children(self.idea_source(&idea, cx))
            .child(self.idea_projects(&idea, cx))
            .child(self.idea_tasks(id, &tasks, cx));
        let buttons = self.idea_buttons(&idea, cx);
        Some(vec![content.into_any_element(), buttons.into_any_element()])
    }

    /// Fikri kutudaki başlıkla işe çevirir ve pencereyi kapatır.
    fn turn_into_task(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(title) = self.input(Slot::Title) else {
            return;
        };
        let title = title.read(cx).value();
        if title.trim().is_empty() {
            return self.report("Ad boş kalamaz.", cx);
        }
        // Son yazılanlar önce kaydedilir; not işe veritabanından geçer.
        self.commit_all(window, cx);
        self.model
            .update(cx, |model, _| model.idea_to_task(id, &title));
        self.close(window, cx);
    }

    pub(super) fn link_task(&mut self, idea: i64, task: i64, linked: bool, cx: &mut Context<Self>) {
        let edit = IdeaEdit::SetTask { idea, task, linked };
        self.model
            .update(cx, |model, _| model.edit(Edit::Idea(edit)));
    }

    /// Hızlı notun alındığı program ve proje klasörü.
    fn idea_source(&self, idea: &IdeaRow, cx: &mut Context<Self>) -> Option<AnyElement> {
        let source = idea.source()?;
        let (id, model) = (idea.id, self.model.clone());
        let row = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(6.))
            .child("Alındığı yer:")
            .child(div().min_w_0().child(chip(source.label(), None, cx)))
            .child(small_close(
                "fikir-yeri-sil",
                "Program adını sil",
                cx,
                move |_, cx| {
                    let edit = Edit::Idea(IdeaEdit::ForgetSource(id));
                    model.update(cx, |model, _| model.edit(edit));
                },
            ));
        Some(row.into_any_element())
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
        let this = cx.entity();
        let linked: Vec<_> = tasks
            .iter()
            .map(|task| {
                let (id, this) = (task.id, this.clone());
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
                                this.open(Shown::Task(id), window, cx);
                            }))
                            .test_support(),
                    )
                    .child(small_close(
                        ("fikir-isi-ayir", id as u64),
                        format!("Bağı kaldır: {}", task.title),
                        cx,
                        move |_, cx| {
                            this.update(cx, |this, cx| this.link_task(idea, id, false, cx));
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
                    this.open_link_search(idea, window, cx);
                },
            )))
    }

    fn idea_buttons(&self, idea: &IdeaRow, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let (pad, roles) = (skin.pad(), skin.roles);
        let id = idea.id;
        let problem = self.shown_problem(cx);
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
            .child(
                button("fikir-penceresi-sil", "Sil")
                    .on_click(cx.listener(|this, _, window, cx| this.ask_delete(window, cx))),
            )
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
                    .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
            )
            .child(
                button("fikir-penceresi-cevir", "İşe çevir")
                    .primary()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.turn_into_task(id, window, cx);
                    })),
            )
    }
}

/// Fikrin işe çevrilince nereye gideceği.
pub fn target_note(idea: &IdeaRow, projects: &[ProjectRow]) -> SharedString {
    let target = idea.target();
    match projects.iter().find(|project| Some(project.id) == target) {
        Some(project) => format!("İşe çevrilince: {} projesi", project.name).into(),
        None => "İşe çevrilince: Bugün listesi".into(),
    }
}
