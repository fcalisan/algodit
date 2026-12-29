//! Arama penceresi: `⌘O` ile ve görsele yer seçerken her şeyde, fikir penceresinden
//! yalnızca işlerde arar.

use algodit_core::db::{
    search::{Hit, Search, Target},
    tasks::TaskRow,
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, EventEmitter, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _, Window,
    component::input::{InputEvent, InputState, MoveDown, MoveUp},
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
    model::{AskedImage, Model},
    theme::ActiveSkin as _,
};

/// Seçilen ne yapılacak?
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Purpose {
    Open,
    /// Fikre bağlanacak iş.
    LinkTask,
    /// Tarayıcıdan gelen görselin yeri.
    PlaceImage,
}

pub(super) enum SearchEvent {
    Picked(Target),
    /// Görsel yeni bir fikre eklensin.
    NewIdea,
    /// Kullanıcı vazgeçti ya da başka bir pencerede arama başladı.
    Closed,
}

/// Bulunduğu pencerenin üstünde açılan arama.
pub(super) struct SearchBox {
    model: Entity<Model>,
    input: Entity<InputState>,
    purpose: Purpose,
    /// Listede seçili satır.
    picked: usize,
    /// Enter'a sonuç gelmeden basıldı; sonuç gelince açılır.
    waiting: bool,
    scroll: ScrollHandle,
    _subscriptions: [Subscription; 3],
}

impl EventEmitter<SearchEvent> for SearchBox {}

impl SearchBox {
    pub(super) fn open(
        model: &Entity<Model>,
        purpose: Purpose,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let model = model.clone();
        cx.new(|cx| {
            let input =
                cx.new(|cx| InputState::new(window, cx).placeholder("Başlıkta ve notta ara"));
            input.update(cx, |input, cx| input.focus(window, cx));
            let id = cx.entity_id();
            model.update(cx, |model, cx| model.begin_search(id, cx));
            let subscriptions = [
                cx.subscribe(&input, |this: &mut Self, _, event, cx| {
                    this.on_input(event, cx)
                }),
                cx.observe(&model, |this, _, cx| this.sync(cx)),
                cx.on_release(move |this: &mut Self, cx| {
                    this.model.update(cx, |model, _| model.end_search(id));
                }),
            ];
            Self {
                model,
                input,
                purpose,
                picked: 0,
                waiting: false,
                scroll: ScrollHandle::new(),
                _subscriptions: subscriptions,
            }
        })
    }

    /// Kutudaki arama.
    fn typed(&self, cx: &App) -> Search {
        Search {
            text: self.input.read(cx).value().trim().to_owned(),
            only_tasks: self.purpose == Purpose::LinkTask,
        }
    }

    fn on_input(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        match event {
            InputEvent::Change => {
                (self.picked, self.waiting) = (0, false);
                self.scroll = ScrollHandle::new();
                let search = self.typed(cx);
                self.model.update(cx, |model, _| model.search(search));
                cx.notify();
            }
            InputEvent::PressEnter { .. } => self.open_picked(cx),
            _ => {}
        }
    }

    /// Yeni sonuç gelince çalışır.
    fn sync(&mut self, cx: &mut Context<Self>) {
        if !self.model.read(cx).is_searching(cx.entity_id()) {
            return cx.emit(SearchEvent::Closed);
        }
        self.picked = self.picked.min(self.hits(cx).len().saturating_sub(1));
        if self.waiting {
            self.open_picked(cx);
        }
        cx.notify();
    }

    /// Ekrandaki sonuçlar. Yazarken yenisi gelene kadar eskisi durur.
    fn hits(&self, cx: &App) -> Vec<Hit> {
        let typed = self.typed(cx);
        match &self.model.read(cx).data.found {
            _ if typed.text.is_empty() => self.suggested(cx),
            Some(found) if found.search.only_tasks == typed.only_tasks => found.hits.clone(),
            _ => Vec::new(),
        }
    }

    /// Kutu boşken görsel için: çalışılan iş, sonra bugünün açık işleri.
    fn suggested(&self, cx: &App) -> Vec<Hit> {
        if self.purpose != Purpose::PlaceImage {
            return Vec::new();
        }
        let model = self.model.read(cx);
        let tasks = model.data.tasks.iter();
        let mut tasks: Vec<_> = tasks
            .filter(|task| !task.done || model.is_active(task.id))
            .collect();
        tasks.sort_by_key(|task| !model.is_active(task.id));
        let hit = |task: &TaskRow| Hit {
            target: Target::Task(task.id),
            title: task.title.clone(),
            project: task.project.clone(),
            done: task.done,
        };
        tasks.into_iter().map(hit).collect()
    }

    /// Yeri seçilen görsel.
    fn image(&self, cx: &App) -> Option<AskedImage> {
        let is_image = self.purpose == Purpose::PlaceImage;
        is_image.then(|| self.model.read(cx).asked_image())?
    }

    /// Gelemeyen görsele yer seçilmez.
    fn problem(&self, cx: &App) -> Option<SharedString> {
        self.image(cx)?.problem
    }

    /// Seçili sonucu açar. Ekrandaki sonuç eskiyse yenisini bekler.
    fn open_picked(&mut self, cx: &mut Context<Self>) {
        let typed = self.typed(cx);
        if self.problem(cx).is_some() {
            return;
        }
        let found = self.model.read(cx).data.found.as_ref();
        let fresh = typed.text.is_empty() || found.is_some_and(|found| found.search == typed);
        self.waiting = !fresh;
        if fresh && let Some(target) = self.hits(cx).get(self.picked).map(|hit| hit.target) {
            cx.emit(SearchEvent::Picked(target));
        }
    }

    fn image_title(&self, cx: &App) -> SharedString {
        match self.image(cx).map(|image| image.site) {
            Some(site) if !site.is_empty() => format!("Görseli ekle: {site}").into(),
            _ => "Görseli ekle".into(),
        }
    }

    fn move_pick(&mut self, down: bool, cx: &mut Context<Self>) {
        let last = self.hits(cx).len().saturating_sub(1);
        self.picked = if down {
            (self.picked + 1).min(last)
        } else {
            self.picked.saturating_sub(1)
        };
        self.scroll.scroll_to_item(self.picked);
        cx.stop_propagation();
        cx.notify();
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
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(SearchEvent::Picked(target))))
            .test_support()
            .into_any_element()
    }
}

impl Render for SearchBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let typed = self.typed(cx);
        let skin = cx.skin();
        let (roles, gap, pad) = (skin.roles, skin.gap(), skin.pad());
        let problem = self.problem(cx);
        // Gelemeyen görsele yer seçilmez, nedeni listenin yerinde yazar.
        let has_problem = problem.is_some();
        let hits = match has_problem {
            true => Vec::new(),
            false => self.hits(cx),
        };
        let found = self.model.read(cx).data.found.as_ref();
        let note = if has_problem {
            problem
        } else if typed.text.is_empty() && hits.is_empty() {
            Some(match self.purpose {
                Purpose::PlaceImage => "Bugün açık iş yok. İş, fikir ya da proje ara.".into(),
                _ => "Başlıklarda ve notlarda arar. Alt işler aranmaz.".into(),
            })
        } else if hits.is_empty() && found.is_some_and(|found| found.search == typed) {
            Some("Sonuç yok.".into())
        } else {
            None
        };
        let (title, act) = match self.purpose {
            Purpose::Open => ("Ara".into(), "Aç"),
            Purpose::LinkTask => ("İşe bağla".into(), "Bağla"),
            Purpose::PlaceImage => (self.image_title(cx), "Ekle"),
        };
        let is_image = self.purpose == Purpose::PlaceImage;
        let rows: Vec<_> = hits
            .iter()
            .enumerate()
            .map(|(index, hit)| self.hit_row(index, hit, index == self.picked, cx))
            .collect();
        let view = window.viewport_size();
        let this = cx.weak_entity();
        child_window(title, cx, move |_, cx| {
            this.update(cx, |_, cx| cx.emit(SearchEvent::Closed)).ok();
        })
        .map(|this| match is_image {
            // Kendi penceresini doldurur.
            true => this.size_full(),
            false => this
                .w((view.width - px(48.)).min(px(620.)))
                .h((view.height - px(48.)).min(px(460.))),
        })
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
                .child(text_field(&self.input, "Aranan", cx).flex_none())
                .child(
                    div()
                        .id("sonuclar")
                        .role(Role::ListBox)
                        .aria_label("Sonuçlar")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .p(px(2.))
                        .bg(roles.field)
                        .sunken(&roles)
                        .children(note.map(|note| {
                            div()
                                .p(px(20.))
                                .text_color(match has_problem {
                                    true => roles.danger,
                                    false => roles.ink_muted,
                                })
                                .child(note)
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
                                .when(!has_problem, |this| {
                                    this.child("Ok tuşlarıyla seç, Enter'a bas.")
                                }),
                        )
                        .when(is_image, |this| {
                            this.child(
                                button("ara-yeni-fikir", "Yeni fikir")
                                    .disabled(has_problem)
                                    .on_click(
                                        cx.listener(|_, _, _, cx| cx.emit(SearchEvent::NewIdea)),
                                    ),
                            )
                        })
                        .child(
                            button("ara-vazgec", "Vazgeç")
                                .on_click(cx.listener(|_, _, _, cx| cx.emit(SearchEvent::Closed))),
                        )
                        .child(
                            button("ara-ac", act)
                                .primary()
                                .disabled(hits.is_empty())
                                .on_click(cx.listener(|this, _, _, cx| this.open_picked(cx))),
                        ),
                ),
        )
    }
}
