//! Hızlı not: başka bir programdayken `⌃⌥F` ile açılan pencere. Notun alındığı
//! programı kendisi ekler, orada alınan eski notları altta gösterir.

use algodit_core::{
    db::{ideas::IdeaRow, recorder::Shown},
    note::{self, Origin, Source},
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, Task, TestSupportExt as _, Window,
    component::input::{InputEvent, TextareaState},
    div,
    prelude::FluentBuilder as _,
    px,
};

use super::{CloseOverlay, CloseWindow, ShowDetail, on_main_keys};
use crate::{
    components::{
        controls::{chip, text_area},
        title_bar::small_close,
        window_frame::child_window,
    },
    model::{Connection, Model},
    platform::{noted_app::NotedApp, window::open_item},
    theme::{ActiveSkin as _, Lettering as _},
};

/// Altta gösterilen eski not sayısı.
const EARLIER: usize = 5;

pub struct Capture {
    model: Entity<Model>,
    text: Entity<TextareaState>,
    /// Nota yazılacak yer. Algodit'teyken ya da kaldırılınca boştur.
    source: Option<Source>,
    /// Editörün başlığı okunuyor; proje klasörü ondan gelir.
    reading: Option<Task<()>>,
    /// Başlık okunurken kaydet denildi.
    save_when_read: bool,
    /// Kutunun dışına tıklanınca da `Esc` bu pencerede kalsın.
    focus: FocusHandle,
    /// Bağlantı olmadığı için kaydedilemedi; yazı kutuda durur.
    refused: bool,
    _subscriptions: [Subscription; 2],
}

impl Capture {
    /// `app`, kısayola basıldığında önde duran programdır.
    pub fn new(
        app: Option<NotedApp>,
        model: Entity<Model>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .submit_on_enter(true)
                .placeholder("Aklına ne geldi?")
        });
        text.update(cx, |text, cx| text.focus(window, cx));
        let subscriptions = [
            cx.subscribe_in(&text, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
                    this.save(window, cx);
                }
            }),
            cx.observe(&model, |_, _, cx| cx.notify()),
        ];
        let source = app.as_ref().map(|app| Source {
            bundle_id: app.bundle_id.clone(),
            app: app.name.clone(),
            folder: None,
        });
        let reading = app.filter(NotedApp::has_title).map(|app| {
            let title = cx.background_spawn(async move {
                let title = app.read_title();
                (app, title)
            });
            cx.spawn_in(window, async move |this, cx| {
                let (app, title) = title.await;
                this.update_in(cx, |this, window, cx| {
                    this.on_title(app, title.as_deref(), window, cx);
                })
                .ok();
            })
        });
        Self {
            model,
            text,
            source,
            reading,
            save_when_read: false,
            focus: cx.focus_handle(),
            refused: false,
            _subscriptions: subscriptions,
        }
    }

    fn on_title(
        &mut self,
        app: NotedApp,
        title: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reading = None;
        let known = self.model.read(cx).known_folders();
        self.source = Some(Source::read(app.bundle_id, app.name, title, &known));
        if self.save_when_read {
            self.save(window, cx);
        }
        cx.notify();
    }

    /// Program nota yazılmaz.
    fn forget_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.source = None;
        self.reading = None;
        self.text.update(cx, |text, cx| text.focus(window, cx));
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Klasörü en çok bir saniyede gelir; hızlı yazılan not onsuz kalmasın.
        self.save_when_read = self.reading.is_some();
        if self.save_when_read {
            return;
        }
        let Some((title, rest)) = note::split(&self.text.read(cx).value()) else {
            return window.remove_window();
        };
        let source = self.source.clone();
        if self
            .model
            .update(cx, |model, cx| model.add_note(title, &rest, source, cx))
        {
            return window.remove_window();
        }
        self.refused = true;
        cx.notify();
    }

    /// Eski notu kendi penceresinde açar. Yarım yazı varsa bu pencere kalır.
    fn open_earlier(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        open_item(Shown::Idea(id), &self.model, window, cx);
        cx.activate(true);
        if self.text.read(cx).value().trim().is_empty() {
            window.remove_window();
        }
    }

    /// Alt satır; ikinci değer sorun olduğunu söyler.
    fn hint(&self, cx: &App) -> (SharedString, bool) {
        match &self.model.read(cx).connection {
            _ if !self.refused => (
                "Enter kaydeder, ⇧Enter alt satıra geçer, Esc vazgeçer.".into(),
                false,
            ),
            Connection::Ready => ("Bağlandı. Kaydetmek için Enter'a bas.".into(), false),
            Connection::Connecting => ("Veritabanına bağlanılıyor…".into(), true),
            Connection::Failed(_) => (
                "Veritabanına ulaşılamıyor. Yazın duruyor, Enter yeniden dener.".into(),
                true,
            ),
        }
    }

    fn source_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let muted = cx.skin().roles.ink_muted;
        let row = div()
            .flex_none()
            .h(px(22.))
            .flex()
            .items_center()
            .gap(px(6.));
        let Some(source) = &self.source else {
            return row
                .text_color(muted)
                .child("Nota program adı yazılmayacak.");
        };
        let this = cx.weak_entity();
        row.child("Alındığı yer:")
            .child(div().min_w_0().child(chip(source.label(), None, cx)))
            .child(small_close(
                "not-yeri-kaldir",
                "Program adını yazma",
                cx,
                move |window, cx| {
                    this.update(cx, |this, cx| this.forget_source(window, cx))
                        .ok();
                },
            ))
    }

    /// Aynı yerde alınan son notlar.
    fn earlier(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let origin = Origin::of(self.source.as_ref()?);
        let roles = cx.skin().roles;
        let model = self.model.read(cx);
        let ideas = model.data.ideas.iter();
        let ideas: Vec<IdeaRow> = ideas
            .filter(|idea| origin.holds(idea))
            .take(EARLIER)
            .cloned()
            .collect();
        let heading = match ideas.is_empty() {
            // Bağlanmadan notların olup olmadığı bilinmez.
            true if !matches!(model.connection, Connection::Ready) => return None,
            true => "Burada daha önce not almadın.",
            false => "Burada aldığın son notlar:",
        };
        let rows = ideas.into_iter().map(|idea| {
            let id = idea.id;
            div()
                .id(("eski-not", id as u64))
                .role(Role::Button)
                .aria_label(format!("Notu aç: {}", idea.title))
                .h(px(24.))
                .px(px(8.))
                .flex()
                .items_center()
                .cursor_pointer()
                .hover(move |style| style.bg(roles.selection).text_color(roles.selection_ink))
                .child(div().min_w_0().truncate().child(idea.title))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_earlier(id, window, cx);
                }))
                .test_support()
        });
        let rows: Vec<_> = rows.collect();
        Some(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(div().pb(px(2.)).text_color(roles.ink_muted).child(heading))
                .children(rows)
                .into_any_element(),
        )
    }
}

impl Render for Capture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let (hint, problem) = self.hint(cx);
        let frame = child_window("Yeni fikir", cx, |window, _| window.remove_window())
            .size_full()
            .text_color(roles.ink)
            .plain(skin)
            .track_focus(&self.focus)
            .on_action(|_: &CloseOverlay, window, _| window.remove_window())
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .on_action(|_: &ShowDetail, _, _| {})
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(px(10.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(self.source_row(cx))
                    .child(text_area(&self.text, "Yeni fikir", cx).flex_1().min_h_0())
                    .children(self.earlier(cx))
                    .child(
                        div()
                            .flex_none()
                            .truncate()
                            .text_color(roles.ink_muted)
                            .when(problem, |this| this.text_color(roles.danger))
                            .child(hint),
                    ),
            );
        on_main_keys(frame, |_, _, _| {})
    }
}
