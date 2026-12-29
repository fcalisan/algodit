//! Kilit: odak sürerken kilitli programlar ve siteler kapalıdır, açmak için
//! sebep yazılır. Siteler `sites` içindedir.

use std::{
    collections::HashSet,
    time::{Duration, SystemTime},
};

use algodit_core::{
    db::{activity::TrackedApp, recorder::Change},
    lock::{self, Permits, Target},
};
use gpui_kit::{AsyncApp, Context, EventEmitter, Task};
use smol::channel::unbounded;

use super::Model;
use crate::platform::{
    activity::KeepAwake,
    front_app,
    locker::{self, Locker},
};

const COUNT_EVERY: Duration = Duration::from_secs(1);
/// Programın gizlenmesi ve öne gelmesi bu aralıkla, en çok bu kadar kez beklenir.
const LOOK_AGAIN: Duration = Duration::from_millis(20);
const LOOKS: usize = 25;

/// Kilitli bir program açılmak istendi: sebebi sorulmalı.
pub struct AskReason;

impl EventEmitter<AskReason> for Model {}

#[derive(Default)]
pub struct Lock {
    pub(super) permits: Permits,
    /// Sebebi sorulan program.
    asked: Option<i64>,
    /// Kilit sürerken doludur.
    guarding: Option<Guarding>,
    /// Süreli izin varken sayar.
    counting: Option<Task<()>>,
}

/// Tur duraklatılınca sayaç durur, kilit sürer: App Nap'i kendisi engeller.
struct Guarding {
    locker: Locker,
    _awake: KeepAwake,
    _listener: Task<()>,
}

impl Lock {
    /// İş başladı; başka işin izinleri biter.
    pub(super) fn enter(&mut self, task: i64) {
        self.permits.enter(task);
    }
}

impl Model {
    /// Kilit şu anda sürüyor mu?
    pub fn is_lock_on(&self) -> bool {
        let phase = self.active.as_ref().map(|active| active.focus.phase());
        phase.is_some_and(lock::is_on)
    }

    pub fn locked_apps(&self) -> impl Iterator<Item = &TrackedApp> {
        self.data.apps.iter().filter(|app| app.locked)
    }

    /// Süren izinler: ad ve kalan süre. Süresi boşsa iş bitene kadardır.
    pub fn permits(&self) -> impl Iterator<Item = (&str, Option<Duration>)> {
        let now = SystemTime::now();
        let apps = self.locked_apps();
        let apps = apps.map(|app| (Target::App(app.id), app.name.as_str()));
        let sites = self.data.sites.iter();
        let sites = sites.map(|site| (Target::Site(site.id), site.name.as_str()));
        apps.chain(sites)
            .filter_map(move |(target, name)| Some((name, self.lock.permits.left(target, now)?)))
    }

    fn is_closed(&self, app: &TrackedApp, now: SystemTime) -> bool {
        self.lock.permits.left(Target::App(app.id), now).is_none()
    }

    /// Sebebi sorulan program.
    pub fn asked_app(&self) -> Option<&TrackedApp> {
        let id = self.lock.asked?;
        self.data.apps.iter().find(|app| app.id == id)
    }

    /// Süren kilit buradan kaldırılamaz, yoksa sebep yazmadan geçilirdi.
    pub fn set_locked(&mut self, bundle_id: String, name: String, locked: bool) {
        if locked || !self.is_lock_on() {
            self.change(Change::SetLocked {
                bundle_id,
                name,
                locked,
            });
        }
    }

    /// Kilidi sayacın evresine, listeye ve izinlere uydurur.
    pub(super) fn update_lock(&mut self, cx: &mut Context<Self>) {
        let now = SystemTime::now();
        self.tell_browsers(cx);
        let is_empty = self.locked_apps().next().is_none() && self.data.sites.is_empty();
        let is_on = self.is_lock_on() && !is_empty;
        if !is_on {
            self.lock.guarding = None;
            self.lock.counting = None;
            return self.stop_asking(cx);
        }
        let closed = self.locked_apps().filter(|app| self.is_closed(app, now));
        let (ids, closed): (HashSet<_>, HashSet<_>) =
            closed.map(|app| (app.id, app.bundle_id.clone())).unzip();
        if self.lock.asked.is_some_and(|asked| !ids.contains(&asked)) {
            self.stop_asking(cx);
        }
        if self.lock.guarding.is_none() {
            self.lock.guarding = Some(Self::guard(cx));
        }
        if let Some(guarding) = &self.lock.guarding {
            guarding.locker.set_locked(closed);
        }
        if !self.lock.permits.is_counting(now) {
            self.lock.counting = None;
        } else if self.lock.counting.is_none() {
            self.lock.counting = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(COUNT_EVERY).await;
                    let counted = this.update(cx, |this, cx| {
                        this.update_lock(cx);
                        cx.notify();
                    });
                    if counted.is_err() {
                        break;
                    }
                }
            }));
        }
    }

    fn guard(cx: &mut Context<Self>) -> Guarding {
        let (opened, opening) = unbounded::<String>();
        let listener = cx.spawn(async move |this, cx| {
            while let Ok(mut bundle_id) = opening.recv().await {
                wait_until(cx, || locker::is_hidden(&bundle_id)).await;
                // Tek tıklama iki haber verebilir: gösterildi ve öne geldi.
                while let Ok(newer) = opening.try_recv() {
                    bundle_id = newer;
                }
                let Ok(back) = this.update(cx, |this, _| this.go_back(&bundle_id)) else {
                    break;
                };
                // Önce açılsaydı pencere klavyeyi önceki programa kaptırırdı.
                if let Some(back) = back {
                    wait_until(cx, || {
                        front_app::front().is_some_and(|front| front.pid == back)
                    })
                    .await;
                }
                let asked = this.update(cx, |this, cx| this.ask_reason(&bundle_id, cx));
                if asked.is_err() {
                    break;
                }
            }
        });
        Guarding {
            locker: Locker::new(opened),
            _awake: KeepAwake::begin("Program kilidi açık"),
            _listener: listener,
        }
    }

    /// Kilitliyse izni olmayan programın kaydı.
    fn closed_app(&self, bundle_id: &str) -> Option<&TrackedApp> {
        let now = SystemTime::now();
        self.locked_apps()
            .find(|app| app.bundle_id == bundle_id)
            .filter(|app| self.is_closed(app, now))
    }

    /// Önceki programı öne getirir; hangisi olduğunu döndürür.
    fn go_back(&self, bundle_id: &str) -> Option<i32> {
        self.closed_app(bundle_id)?;
        if !locker::is_hidden(bundle_id) {
            locker::hide(bundle_id);
        }
        self.lock.guarding.as_ref()?.locker.go_back()
    }

    fn ask_reason(&mut self, bundle_id: &str, cx: &mut Context<Self>) {
        let app = self.closed_app(bundle_id).map(|app| app.id);
        if app.is_some() && self.lock.guarding.is_some() {
            self.lock.asked = app;
            cx.emit(AskReason);
            cx.notify();
        }
    }

    /// Vazgeçildi ya da soracak bir şey kalmadı; program gizli kalır.
    pub fn stop_asking(&mut self, cx: &mut Context<Self>) {
        if self.lock.asked.take().is_some() {
            cx.notify();
        }
    }

    /// Süren işe izin verir ve sebebini kaydeder.
    pub(super) fn permit(&mut self, target: Target, reason: String, length: Option<Duration>) {
        let Some(task_id) = self.active.as_ref().map(|active| active.task_id) else {
            return;
        };
        self.change(Change::Unlock {
            target,
            task_id,
            reason,
            planned: length,
        });
        self.lock
            .permits
            .allow(task_id, target, length, SystemTime::now());
    }

    /// Sorulan programı açar. `length` boşsa izin iş bitene kadardır.
    pub fn unlock(&mut self, reason: String, length: Option<Duration>, cx: &mut Context<Self>) {
        let app = self.asked_app();
        let app = app.map(|app| (app.id, app.bundle_id.clone()));
        let Some((app_id, bundle_id)) = app else {
            return;
        };
        self.permit(Target::App(app_id), reason, length);
        self.update_lock(cx);
        locker::show(&bundle_id);
        cx.spawn(async move |_, cx| {
            let is_front = || front_app::front().is_some_and(|front| front.bundle_id == bundle_id);
            if wait_until(cx, is_front).await {
                return;
            }
            let open = async move { locker::open(&bundle_id) };
            cx.background_executor().spawn(open).await;
        })
        .detach();
        cx.notify();
    }
}

/// Koşulu en çok yarım saniye bekler; olduysa `true` döner.
async fn wait_until(cx: &AsyncApp, is_done: impl Fn() -> bool) -> bool {
    for _ in 0..LOOKS {
        if is_done() {
            return true;
        }
        cx.background_executor().timer(LOOK_AGAIN).await;
    }
    is_done()
}
