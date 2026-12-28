//! Arama penceresi: `⌘O` ile her şeyde, fikir penceresinden yalnızca işlerde arar.

use algodit_core::db::{
    board::Edit,
    ideas::IdeaEdit,
    search::{Hit, Search, Target},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    ScrollHandle, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::input::{InputEvent, MoveDown, MoveUp},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, text_field},
        window_frame::child_window,
    },
    model::Connection,
    screens::{
        Screen, Shell,
        overlay::{Kind, Slot},
    },
    theme::ActiveSkin as _,
};

#[derive(Default)]
pub(super) struct SearchState {
    /// Listede seçili satır.
    picked: usize,
    /// Enter'a sonuç gelmeden basıldı; sonuç gelince açılır.
    waiting: bool,
    scroll: ScrollHandle,
}

impl Shell {
    /// `idea` verilirse seçilen iş açılmaz, o fikre bağlanır.
    pub(super) fn open_search(
        &mut self,
        idea: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.model.read(cx).connection, Connection::Ready) {
            return;
        }
        self.open_overlay(idea.map_or(Kind::Search, Kind::LinkTask), window, cx);
        let hint = "Başlıkta ve notta ara";
        let input = self.line(Slot::Search, String::new(), hint, window, cx);
        input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// Kutudaki arama. Pencere arama penceresi değilse boştur.
    fn typed_search(&self, cx: &Context<Self>) -> Option<Search> {
        let overlay = self.overlay.as_ref()?;
        let input = overlay.input(Slot::Search)?;
        Some(Search {
            text: input.read(cx).value().trim().to_owned(),
            only_tasks: matches!(overlay.kind, Kind::LinkTask(_)),
        })
    }

    pub(super) fn on_search(
        &mut self,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                if let Some(overlay) = &mut self.overlay {
                    overlay.search = SearchState::default();
                }
                let search = self.typed_search(cx);
                self.model.update(cx, |model, _| model.search(search));
                cx.notify();
            }
            InputEvent::PressEnter { .. } => self.open_picked(window, cx),
            _ => {}
        }
    }

    /// Yeni sonuç gelince çalışır.
    pub(super) fn sync_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.hits(cx).len();
        if let Some(overlay) = &mut self.overlay {
            overlay.search.picked = overlay.search.picked.min(count.saturating_sub(1));
            if overlay.search.waiting {
                self.open_picked(window, cx);
            }
        }
    }

    /// Ekrandaki sonuçlar. Yazarken yenisi gelene kadar eskisi durur.
    fn hits<'a>(&self, cx: &'a Context<Self>) -> &'a [Hit] {
        match (self.typed_search(cx), &self.model.read(cx).data.found) {
            (Some(typed), Some(found)) if !typed.text.is_empty() => &found.hits,
            _ => &[],
        }
    }

    /// Seçili sonucu açar. Ekrandaki sonuç eskiyse yenisini bekler.
    fn open_picked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(typed) = self.typed_search(cx) else {
            return;
        };
        let found = self.model.read(cx).data.found.as_ref();
        let fresh = found.is_some_and(|found| found.search == typed);
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        overlay.search.waiting = !fresh && !typed.text.is_empty();
        let picked = overlay.search.picked;
        if fresh && let Some(target) = self.hits(cx).get(picked).map(|hit| hit.target) {
            self.open_hit(target, window, cx);
        }
    }

    fn open_hit(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let kind = self.overlay.as_ref().map(|overlay| overlay.kind);
        match (kind, target) {
            (Some(Kind::LinkTask(idea)), Target::Task(task)) => {
                self.link_task(idea, task, true, cx);
                self.open_idea(idea, window, cx);
            }
            (_, Target::Task(id)) => self.open_task(id, window, cx),
            (_, Target::Idea(id)) => self.open_idea(id, window, cx),
            (_, Target::Project(id)) => {
                self.model
                    .update(cx, |model, _| model.edit(Edit::OpenProject(id)));
                self.show(Screen::Board, window, cx);
            }
        }
    }

    pub(super) fn link_task(&mut self, idea: i64, task: i64, linked: bool, cx: &mut Context<Self>) {
        let edit = IdeaEdit::SetTask { idea, task, linked };
        self.model
            .update(cx, |model, _| model.edit(Edit::Idea(edit)));
    }

    fn move_pick(&mut self, down: bool, cx: &mut Context<Self>) {
        let last = self.hits(cx).len().saturating_sub(1);
        if let Some(SearchState { picked, scroll, .. }) =
            self.overlay.as_mut().map(|overlay| &mut overlay.search)
        {
            *picked = if down {
                (*picked + 1).min(last)
            } else {
                picked.saturating_sub(1)
            };
            scroll.scroll_to_item(*picked);
        }
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn search_window(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let typed = self.typed_search(cx)?;
        let overlay = self.overlay.as_ref()?;
        let input = overlay.input(Slot::Search)?;
        let skin = cx.skin();
        let (roles, gap, pad) = (skin.roles, skin.gap(), skin.pad());
        let hits = self.hits(cx).to_vec();
        let found = self.model.read(cx).data.found.as_ref();
        let note = if typed.text.is_empty() {
            Some("Başlıklarda ve notlarda arar. Alt işler aranmaz.")
        } else if hits.is_empty() && found.is_some_and(|found| found.search == typed) {
            Some("Sonuç yok.")
        } else {
            None
        };
        let (title, act) = if typed.only_tasks {
            ("İşe bağla", "Bağla")
        } else {
            ("Ara", "Aç")
        };
        let rows: Vec<_> = hits
            .iter()
            .enumerate()
            .map(|(index, hit)| self.hit_row(index, hit, index == overlay.search.picked, cx))
            .collect();
        let view = window.viewport_size();
        let shell = cx.entity();
        let content =
            child_window(title, cx, move |window, cx| {
                shell.update(cx, |this, cx| this.cancel_overlay(window, cx));
            })
            .w((view.width - px(48.)).min(px(620.)))
            .h((view.height - px(48.)).min(px(460.)))
            // Kutu ok tuşlarını kendine almasın.
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| this.move_pick(true, cx)))
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| this.move_pick(false, cx)))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(pad)
                    .flex()
                    .flex_col()
                    .gap(gap)
                    .child(text_field(input, "Aranan", cx).flex_none())
                    .child(
                        div()
                            .id("sonuclar")
                            .role(Role::ListBox)
                            .aria_label("Sonuçlar")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&overlay.search.scroll)
                            .p(px(2.))
                            .bg(roles.field)
                            .sunken(&roles)
                            .children(note.map(|note| {
                                div().p(px(20.)).text_color(roles.ink_muted).child(note)
                            }))
                            .children(rows),
                    )
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(roles.ink_muted)
                                    .child("Ok tuşlarıyla seç, Enter'a bas."),
                            )
                            .child(button("ara-vazgec", "Vazgeç").on_click(
                                cx.listener(|this, _, window, cx| this.cancel_overlay(window, cx)),
                            ))
                            .child(
                                button("ara-ac", act)
                                    .primary()
                                    .disabled(hits.is_empty())
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_picked(window, cx)
                                    })),
                            ),
                    ),
            );
        Some(content.into_any_element())
    }

    fn hit_row(&self, index: usize, hit: &Hit, picked: bool, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let target = hit.target;
        let kind = match target {
            Target::Task(_) if hit.done => "Biten iş",
            Target::Task(_) => "İş",
            Target::Idea(_) => "Fikir",
            Target::Project(_) => "Proje",
        };
        div()
            .id(("sonuc", index))
            .role(Role::ListBoxOption)
            .aria_label(format!("{kind}: {}", hit.title))
            .aria_selected(picked)
            .flex_none()
            .h(px(skin.shape.row))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .map(|this| match (picked, hit.done) {
                (true, _) => this.bg(roles.selection).text_color(roles.selection_ink),
                (_, true) => this.text_color(roles.ink_muted),
                _ => this,
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(hit.done, |this| this.line_through())
                    .child(hit.title.clone()),
            )
            .children(hit.project.clone().map(|project| {
                div()
                    .flex_none()
                    .max_w(px(160.))
                    .truncate()
                    .when(!picked, |this| this.text_color(roles.ink_muted))
                    .child(project)
            }))
            .child(div().flex_none().w(px(64.)).text_right().child(kind))
            .on_click(cx.listener(move |this, _, window, cx| this.open_hit(target, window, cx)))
            .test_support()
            .into_any_element()
    }
}
