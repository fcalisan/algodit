//! Fikirler: hızlı ekleme ve liste. Fikrin penceresi `item`'dedir.

use algodit_core::{
    db::{
        board::Edit,
        ideas::{IdeaEdit, IdeaRow},
        projects::ProjectRow,
    },
    note::{self, Origin, Source},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement as _, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::input::InputState, div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, list_heading, text_field},
        dropdown::dropdown,
    },
    screens::{
        Shell,
        item::{delete_idea_message, target_note},
        overlay::Kind,
    },
    theme::ActiveSkin as _,
};

const PROJECT_WIDTH: f32 = 200.;
const SOURCE_WIDTH: f32 = 200.;

pub(super) struct IdeasState {
    pub(super) add: Entity<InputState>,
    pub(super) selected: Option<i64>,
    pub(super) focus: FocusHandle,
    scroll: ScrollHandle,
    newest: Option<i64>,
    /// Yalnızca buranın notları görünür; boşsa hepsi. Adı da durur, çünkü son
    /// notu silinince süzgeç kalkmaz: seçim ilgisiz bir nota geçerdi.
    origin: Option<(Origin, String)>,
}

impl IdeasState {
    pub(super) fn new(add: Entity<InputState>, focus: FocusHandle) -> Self {
        Self {
            add,
            selected: None,
            focus,
            scroll: ScrollHandle::new(),
            newest: None,
            origin: None,
        }
    }

    /// Yeni fikri seçer; silinen ya da işe çevrilen fikri unutur. Seçim hep
    /// görünen fikirlerdendir, düğmeler gizli olana dokunmaz.
    pub(super) fn sync(&mut self, ideas: &[IdeaRow]) {
        let shown: Vec<_> = self.shown(ideas).map(|idea| idea.id).collect();
        let newest = shown.iter().copied().max();
        let added = newest > self.newest;
        self.newest = newest;
        if added || !self.selected.is_some_and(|id| shown.contains(&id)) {
            self.selected = shown.first().copied();
            self.scroll.scroll_to_item(0);
        }
    }

    /// Süzülünce kalan fikirler.
    fn shown<'a>(&self, ideas: &'a [IdeaRow]) -> impl Iterator<Item = &'a IdeaRow> + use<'a> {
        let origin = self.origin.clone();
        ideas
            .iter()
            .filter(move |idea| origin.as_ref().is_none_or(|(origin, _)| origin.holds(idea)))
    }

    fn show_only(&mut self, origin: Option<(Origin, String)>, ideas: &[IdeaRow]) {
        self.origin = origin;
        self.selected = None;
        self.sync(ideas);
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
        let all = data.ideas.len();
        let count = match self.ideas.origin {
            Some(_) => format!("{}/{all} fikir", self.ideas.shown(&data.ideas).count()),
            None => format!("{all} fikir"),
        };
        let mut cells = vec![count.into()];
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
            // Burada yazılan fikrin programı yoktur, süzülürken görünmezdi.
            self.ideas.origin = None;
            self.ideas
                .add
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    /// Fikri siler; notu varsa önce sorar.
    pub(super) fn ask_delete_idea(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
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

    pub(super) fn turn_into_task(&mut self, id: i64, _: &mut Window, cx: &mut Context<Self>) {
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
            .children(self.origin_list(cx))
    }

    /// Notun alındığı yere göre süzme. Yeri olan not yoksa görünmez.
    fn origin_list(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mut origins = note::origins(&self.model.read(cx).data.ideas);
        let mut picked = 0;
        if let Some(current) = &self.ideas.origin {
            let index = origins.iter().position(|(origin, _)| *origin == current.0);
            picked = 1 + index.unwrap_or(origins.len());
            if index.is_none() {
                origins.push(current.clone());
            }
        }
        if origins.is_empty() {
            return None;
        }
        let names: Vec<_> = origins.iter().map(|(_, name)| name.clone()).collect();
        let shell = cx.weak_entity();
        let list = dropdown(
            "fikir-yeri",
            "Alındığı yer",
            move |index, window, cx| {
                let origin = index.checked_sub(1).map(|index| origins[index].clone());
                shell
                    .update(cx, |shell, cx| {
                        shell
                            .ideas
                            .show_only(origin, &shell.model.read(cx).data.ideas);
                        // Fareyle seçince ok tuşları listede gezsin; yoksa süzgeci
                        // değiştirir, Sil görmediğin nota giderdi.
                        if !window.last_input_was_keyboard() {
                            window.focus(&shell.ideas.focus, cx);
                        }
                        cx.notify();
                    })
                    .ok();
            },
        )
        .item("Bütün programlar")
        .items(names)
        .selected(Some(picked));
        Some(
            div()
                .flex_none()
                .w(px(SOURCE_WIDTH))
                .child(list)
                .into_any_element(),
        )
    }

    fn idea_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let skin = cx.skin().clone();
        let heading = |label| list_heading(label, &skin);
        let ideas = &self.model.read(cx).data.ideas;
        let has_sources = ideas.iter().any(|idea| idea.bundle_id.is_some());
        let shown: Vec<_> = self.ideas.shown(ideas).cloned().collect();
        let rows = shown
            .iter()
            .map(|idea| self.idea_row(idea, has_sources, cx));
        let rows: Vec<_> = rows.collect();
        let empty = match self.ideas.origin {
            Some(_) => "Burada alınan not kalmadı. Hepsini görmek için Bütün programlar'ı seç.",
            None => {
                "Henüz fikir yok. Aklına geleni yukarıya yazıp Enter'a bas, \
                 sonra detaylandırırsın."
            }
        };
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
                    .when(has_sources, |this| {
                        this.child(heading("Alındığı yer").w(px(SOURCE_WIDTH)))
                    })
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
                        this.child(div().p(px(24.)).text_color(roles.ink_muted).child(empty))
                    })
                    .children(rows),
            )
    }

    fn idea_row(&self, idea: &IdeaRow, has_sources: bool, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let id = idea.id;
        let selected = self.ideas.selected == Some(id);
        let projects = project_names(idea, &self.model.read(cx).data.projects);
        let cell = |width: f32, text: String| {
            div()
                .flex_none()
                .w(px(width))
                .px(px(10.))
                .truncate()
                .child(text)
        };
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
            .when(has_sources, |this| {
                let source = idea.source().as_ref().map(Source::label);
                this.child(cell(SOURCE_WIDTH, source.unwrap_or_default()))
            })
            .child(cell(PROJECT_WIDTH, projects))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.ideas.selected = Some(id);
                window.focus(&this.ideas.focus, cx);
                if event.click_count() == 2 {
                    this.open_idea(id, window, cx);
                }
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.ideas.selected = Some(id);
                    window.focus(&this.ideas.focus, cx);
                    this.open_idea_menu(id, event.position, window, cx);
                }),
            )
            .test_support()
            .into_any_element()
    }

    /// Ok tuşları seçimi taşır, Enter fikri açar.
    fn on_idea_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ideas: Vec<_> = self.ideas.shown(&self.model.read(cx).data.ideas).collect();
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
        if let Some(id) = ideas.get(next).map(|idea| idea.id) {
            self.ideas.selected = Some(id);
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
