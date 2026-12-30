//! Site kilidi: kapalı siteler bağlı tarayıcılara bildirilir, izin kilit
//! sayfasında istenir.

use std::{collections::BTreeMap, path::PathBuf, time::SystemTime};

use algodit_core::{
    db::{locks::LockedSite, recorder::Change},
    lock::{Missing, Target, read_request},
    site,
};
use gpui_kit::{AppContext as _, Context, SharedString, Task};
use smol::channel::unbounded;

use super::Model;
use crate::{
    platform::{
        extension::{
            Said, Tell,
            server::{self, Event, Link},
            setup,
        },
        front_app,
    },
    theme::ActiveSkin as _,
};

#[derive(Default)]
pub struct Sites {
    links: Vec<Connected>,
    /// Tarayıcılara giden son durum.
    sent: String,
    /// Dinlenemiyorsa nedeni.
    problem: Option<SharedString>,
    listening: Option<Task<()>>,
}

struct Connected {
    link: Link,
    browser: SharedString,
    /// Eklentinin sürümü; daha söylemediyse boştur.
    build: Option<String>,
}

impl Model {
    pub fn locked_sites(&self) -> &[LockedSite] {
        &self.data.sites
    }

    /// Bağlı tarayıcılar ve eklentilerinin güncel olup olmadığı.
    pub fn browsers(&self) -> BTreeMap<SharedString, bool> {
        let mut browsers = BTreeMap::new();
        for connected in &self.sites.links {
            let is_current = connected.build.as_ref() == Some(&*setup::BUILD);
            *browsers.entry(connected.browser.clone()).or_insert(true) &= is_current;
        }
        browsers
    }

    pub fn browser_problem(&self) -> Option<SharedString> {
        self.sites.problem.clone()
    }

    /// Yazılan siteyi kilitler. Site adı anlaşılmadıysa `false` döner.
    pub fn lock_site(&self, text: &str) -> bool {
        let Some(name) = site::typed(text) else {
            return false;
        };
        self.change(Change::SetSite { name, locked: true });
        true
    }

    /// Süren kilit buradan kaldırılamaz, yoksa sebep yazmadan geçilirdi.
    pub fn free_site(&self, name: String) {
        if !self.is_lock_on() {
            let locked = false;
            self.change(Change::SetSite { name, locked });
        }
    }

    /// Eklentinin dosyalarını yazar; klasörü ya da hatayı döndürür.
    pub fn install_extension(&self, cx: &mut Context<Self>) -> Task<Result<PathBuf, String>> {
        cx.background_spawn(async { setup::install().map_err(|error| error.to_string()) })
    }

    pub(super) fn listen_browsers(&mut self, cx: &mut Context<Self>) {
        let (events, happening) = unbounded();
        let listening = cx.background_spawn(async move {
            if let Err(error) = setup::update() {
                eprintln!("tarayıcı eklentisi güncellenemedi: {error}");
            }
            server::listen(events).await
        });
        self.sites.listening = Some(cx.spawn(async move |this, cx| {
            while let Ok(event) = happening.recv().await {
                if this
                    .update(cx, |this, cx| this.on_browser(event, cx))
                    .is_err()
                {
                    return;
                }
            }
            let error = listening.await;
            this.update(cx, |this, cx| {
                this.sites.problem = Some(format!("Tarayıcılar dinlenemiyor: {error}").into());
                cx.notify();
            })
            .ok();
        }));
    }

    fn on_browser(&mut self, event: Event, cx: &mut Context<Self>) {
        match event {
            Event::Opened(link) => {
                link.lines.try_send(self.sites.sent.clone()).ok();
                let browser = front_app::name(link.pid).unwrap_or_else(|| "Tarayıcı".into());
                self.sites.links.push(Connected {
                    link,
                    browser: browser.into(),
                    build: None,
                });
            }
            Event::Closed(id) => {
                self.sites.links.retain(|known| known.link.id != id);
                self.on_browser_closed(id, cx);
            }
            Event::Said(id, Said::Hello { build }) => {
                if build != *setup::BUILD {
                    self.tell(id, &Tell::Reload);
                }
                let known = self
                    .sites
                    .links
                    .iter_mut()
                    .find(|known| known.link.id == id);
                if let Some(known) = known {
                    known.build = Some(build);
                }
            }
            Event::Said(
                link,
                Said::Unlock {
                    id,
                    site,
                    reason,
                    length,
                },
            ) => {
                let missing = self.unlock_site(&site, &reason, &length, cx).err();
                let answer = Tell::Answer {
                    id,
                    problem: missing.map(Missing::message),
                    field: missing.map(|missing| match missing {
                        Missing::Reason => "reason",
                        Missing::Length => "length",
                    }),
                };
                self.tell(link, &answer);
            }
            Event::Said(link, Said::Page { url, title }) => {
                self.keep_page(link, &url, &title, cx);
            }
            Event::Said(link, Said::Image { id, url, title }) => {
                self.on_image((link, id), &url, &title, cx);
            }
            Event::Said(link, Said::Part { id, data, last }) => {
                self.on_image_part((link, id), &data, last, cx);
            }
            Event::Said(link, Said::Lost { id, problem }) => {
                self.on_image_lost((link, id), problem.into(), cx);
            }
            Event::Said(_, Said::Browser { .. }) => {}
        }
        cx.notify();
    }

    pub(super) fn tell(&self, id: u64, message: &Tell) {
        if let Some(known) = self.sites.links.iter().find(|known| known.link.id == id) {
            // Bağlantı o arada kapanmış olabilir.
            known.link.lines.try_send(message.line()).ok();
        }
    }

    fn unlock_site(
        &mut self,
        name: &str,
        reason: &str,
        length: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), Missing> {
        let (reason, length) = read_request(reason, length)?;
        let site = self.data.sites.iter().find(|site| site.name == name);
        // Kilit o arada kalktıysa sayfa siteye kendisi döner.
        if let (Some(site), true) = (site, self.is_lock_on()) {
            self.permit(Target::Site(site.id), reason, length);
            self.update_lock(cx);
        }
        Ok(())
    }

    /// Şu anda girilemeyen siteler: kilit sürüyor ve izinleri yok.
    pub(super) fn closed_sites(&self) -> impl Iterator<Item = &str> {
        let now = SystemTime::now();
        let is_on = self.is_lock_on();
        let closed = self.data.sites.iter().filter(move |site| {
            is_on && self.lock.permits.left(Target::Site(site.id), now).is_none()
        });
        closed.map(|site| site.name.as_str())
    }

    /// Kapalı siteler ya da tema değiştiyse bağlı tarayıcılara bildirir.
    pub(super) fn tell_browsers(&mut self, cx: &mut Context<Self>) {
        let closed: Vec<_> = self.closed_sites().collect();
        let state = Tell::State {
            sites: &closed,
            theme: Some(&cx.skin().page),
        };
        let state = state.line();
        if state != self.sites.sent {
            for known in &self.sites.links {
                known.link.lines.try_send(state.clone()).ok();
            }
            self.sites.sent = state;
        }
    }
}
