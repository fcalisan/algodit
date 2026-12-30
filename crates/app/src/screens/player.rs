//! Müzik bağlantısının penceresi: üstte YouTube'un ya da SoundCloud'un kendi
//! oynatıcısı, altta durumu.

use gpui_kit::{
    Bounds, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, Render, SharedString, Styled as _, Subscription, Task, Window, base::ElementExt as _,
    div, px,
};
use smol::channel::unbounded;

use crate::{
    components::{controls::button, window_frame::window_frame},
    model::Model,
    platform::{
        player::{Page, Said},
        window::with_main_window,
    },
    screens::{CloseOverlay, CloseWindow, ShowDetail, notes::is_web_link, on_main_keys},
    theme::ActiveSkin as _,
};

/// Oynatıcının çevresindeki boşluk; pencere kenarından tutulabilsin.
const MARGIN: f32 = 8.;

pub struct Player {
    model: Entity<Model>,
    /// Açık olan bağlantı.
    url: String,
    page: Option<Page>,
    area: Bounds<Pixels>,
    /// Sayfaya en son söylenenler. Kullanıcı oynatıcıyı elle durdurursa model
    /// değişince yeniden başlatılmaz.
    is_playing: bool,
    level: Option<u32>,
    title: SharedString,
    focus: FocusHandle,
    listening: Option<Task<()>>,
    _subscriptions: [Subscription; 2],
}

impl Player {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let subscriptions = [
            cx.observe_in(&model, window, |this, _, window, cx| this.sync(window, cx)),
            // Pencere nasıl kapanırsa kapansın müzik biter.
            cx.on_release(|this, cx| {
                this.page = None;
                this.model.update(cx, |model, cx| model.player_closed(cx));
            }),
        ];
        let mut this = Self {
            model,
            url: String::new(),
            page: None,
            area: Bounds::default(),
            is_playing: false,
            level: None,
            title: SharedString::default(),
            focus,
            listening: None,
            _subscriptions: subscriptions,
        };
        this.sync(window, cx);
        this
    }

    /// Oynatıcıyı seçime, sayaca ve düzeye uydurur.
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let Some(link) = model.link() else {
            return window.remove_window();
        };
        let (is_wanted, level) = (model.is_link_wanted(), model.link_level());
        let title = SharedString::from(link.shown_name().to_owned());
        if self.url != link.url && model.is_link_settling() {
            // Eski sayfanın haberi yeni bağlantıya yazılmasın.
            self.page = None;
            self.listening = None;
            self.url.clear();
        } else if self.url != link.url {
            let (url, track) = (link.url.clone(), link.track());
            self.open(url, track, window, cx);
        }
        if self.title != title {
            window.set_window_title(&title);
            self.title = title;
        }
        let Some(page) = &self.page else {
            return cx.notify();
        };
        if self.level != Some(level) {
            self.level = Some(level);
            page.set_level(level);
        }
        if self.is_playing != is_wanted {
            self.is_playing = is_wanted;
            match is_wanted {
                true => page.play(),
                false => page.pause(),
            }
        }
        cx.notify();
    }

    fn open(
        &mut self,
        url: String,
        track: Option<algodit_core::link::Track>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (sender, said) = unbounded();
        self.url = url;
        self.is_playing = false;
        self.level = None;
        self.page = track.and_then(|track| Page::new(&track, window, sender));
        if let Some(page) = &self.page {
            page.place(self.area, window);
        }
        self.listening = Some(cx.spawn_in(window, async move |this, cx| {
            while let Ok(said) = said.recv().await {
                if this.update(cx, |this, cx| this.on_said(said, cx)).is_err() {
                    break;
                }
            }
        }));
    }

    fn on_said(&mut self, said: Said, cx: &mut Context<Self>) {
        match said {
            Said::Open(url) if is_web_link(&url) => cx.open_url(&url),
            Said::Open(_) => {}
            Said::Loaded | Said::Seen => {
                let Some(page) = &self.page else {
                    return;
                };
                let is_shrunk = page.is_minimized();
                if said == Said::Loaded {
                    page.catch_up();
                }
                self.model
                    .update(cx, |model, cx| model.player_shrunk(is_shrunk, cx));
            }
            said => self
                .model
                .update(cx, |model, cx| model.on_player_said(said, cx)),
        }
    }
}

impl Render for Player {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let status = self.model.read(cx).sound_status();
        let url = self.url.clone();
        let this = cx.weak_entity();
        let frame = window_frame(Some(self.title.clone()), cx, |window, _| {
            window.remove_window();
        })
        .track_focus(&self.focus)
        .on_action(|_: &CloseWindow, window, _| window.remove_window())
        .on_action(|_: &CloseOverlay, _, _| {})
        .on_action(|_: &ShowDetail, _, _| {})
        .child(
            div()
                .flex_1()
                .min_h_0()
                .m(px(MARGIN))
                .mb_0()
                .bg(roles.field)
                .on_prepaint(move |area, window, cx| {
                    this.update(cx, |this, _| {
                        if this.area != area {
                            this.area = area;
                            if let Some(page) = &this.page {
                                page.place(area, window);
                            }
                        }
                    })
                    .ok();
                }),
        )
        .child(
            div()
                .flex_none()
                .p(px(MARGIN))
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(roles.ink_muted)
                        .children(status),
                )
                .child(
                    button("tarayicida-ac", "Tarayıcıda aç").on_click(move |_, _, cx| {
                        if is_web_link(&url) {
                            cx.open_url(&url);
                        }
                    }),
                ),
        );
        let model = self.model.clone();
        on_main_keys(frame, move |action, _, cx| {
            with_main_window(&model, cx, move |_, window, cx| {
                window.dispatch_action(action, cx);
            });
        })
    }
}
