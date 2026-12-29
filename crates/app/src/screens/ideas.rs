//! Fikirler: hızlı ekleme ve liste. Fikrin penceresi `item`'dedir.

use algodit_core::db::{
    board::Edit,
    ideas::{IdeaEdit, IdeaRow},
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
        controls::{button, list_heading, text_field},
    },
    screens::{
        Shell,
        item::{delete_idea_message, target_note},
        overlay::Kind,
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
        self.model.update(cx, |model, _| {
            model.edit(Edit::Idea(IdeaEdit::Delete(id)));
        });
    }

    fn turn_into_task(&mut self, id: i64, _: &mut Window, cx: &mut Context<Self>) {
        let title = self.model.read(cx).idea(id).map(|idea| idea.title.clone());
        if let Some(title) = title {
            self.model
                .update(cx, |model, _| model.idea_to_task(id, &title));
        }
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
        let skin = cx.skin().clone();
        let heading = |label| list_heading(label, &skin);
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

    pub(super) fn delete_idea_window(&self, id: i64, cx: &mut Context<Self>) -> AnyElement {
        let title = self.model.read(cx).idea(id).map(|idea| idea.title.clone());
        let title = title.unwrap_or_default();
        self.confirm_delete(
            "Fikri sil",
            delete_idea_message(&title),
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
