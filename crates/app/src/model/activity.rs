//! Aktivite takibi: öndeki program seçilenlerdense süresini sayar.

use std::time::Duration;

use algodit_core::{
    activity::{Span, Tracker},
    db::{
        self,
        activity::AppTime,
        recorder::{Change, is_connection_error},
    },
};
use gpui_kit::{AppContext as _, Context, SharedString, Task};
use jiff::ZonedDateTime;

use super::Model;
use crate::platform::{activity::KeepAwake, front_app};

const LOOK_EVERY: Duration = Duration::from_secs(5);
/// Süren aralık kaç bakışta bir yazılır: 15 saniye.
const LOOKS_PER_SAVE: u32 = 3;

#[derive(Default)]
pub struct Activity {
    /// Bugünün süreleri; yalnızca Aktivite sekmesi açıkken okunur.
    pub today: Vec<AppTime>,
    /// Son okuma ya da yazma hatası.
    pub problem: Option<SharedString>,
    is_shown: bool,
    tracker: Tracker,
    looks: u32,
    /// Yazılmayı bekleyen aralıklar; her birinin yalnızca son hâli durur.
    waiting: Vec<Span>,
    saving: Option<Task<()>>,
    reading: Option<Task<()>>,
    watching: Option<Watching>,
}

/// Program arkadayken de saat geç kalmasın diye App Nap engellenir.
struct Watching {
    _awake: KeepAwake,
    _task: Task<()>,
}

impl Activity {
    /// Aralığın eski hâlinin yerine yenisini koyar.
    fn wait(&mut self, span: Span) {
        self.waiting.retain(|old| !old.is_same(&span));
        self.waiting.push(span);
    }

    /// Yazılmamış her şey, süren aralık dahil.
    pub(super) fn unsaved(&mut self) -> Vec<Span> {
        if let Some(span) = self.tracker.current().cloned() {
            self.wait(span);
        }
        std::mem::take(&mut self.waiting)
    }
}

impl Model {
    pub fn set_tracked(&mut self, bundle_id: String, name: String, enabled: bool) {
        self.change(Change::SetTracked {
            bundle_id,
            name,
            enabled,
        });
    }

    /// Aktivite sekmesi açıldı ya da kapandı.
    pub fn show_activity(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.activity.is_shown = shown;
        self.read_activity(cx);
    }

    /// Seçilen program varsa takibi başlatır, kalmadıysa durdurur.
    pub(super) fn on_apps_loaded(&mut self, cx: &mut Context<Self>) {
        let wanted = self.data.apps.iter().any(|app| app.enabled);
        if wanted && self.activity.watching.is_none() {
            let task = cx.spawn(async move |this, cx| {
                while this.update(cx, Self::look_around).is_ok() {
                    cx.background_executor().timer(LOOK_EVERY).await;
                }
            });
            self.activity.watching = Some(Watching {
                _awake: KeepAwake::begin("Aktivite takibi açık"),
                _task: task,
            });
        } else if !wanted && self.activity.watching.is_some() {
            // Son bakış süren aralığı kapatır.
            self.look_around(cx);
            self.activity.watching = None;
        }
        self.read_activity(cx);
    }

    fn look_around(&mut self, cx: &mut Context<Self>) {
        let front = front_app::front();
        let app = self
            .data
            .apps
            .iter()
            .find(|app| app.enabled && Some(&app.bundle_id) == front.as_ref());
        let app = app.map(|app| app.id);
        let activity = &mut self.activity;
        let over = activity
            .tracker
            .look(&ZonedDateTime::now(), app, front_app::idle());
        activity.looks += 1;
        let is_time = activity.looks >= LOOKS_PER_SAVE;
        if !over.is_empty() || is_time {
            activity.looks = 0;
            let current = activity.tracker.current().cloned();
            for span in over.into_iter().chain(current) {
                activity.wait(span);
            }
        }
        self.save_activity(cx);
    }

    /// Bekleyenleri yazar. Bağlantı yoksa sonraki bakışta yeniden dener.
    fn save_activity(&mut self, cx: &mut Context<Self>) {
        let Some(pool) = self.pool.clone() else {
            return;
        };
        if self.activity.saving.is_some() || self.activity.waiting.is_empty() {
            return;
        }
        let spans = self.activity.waiting.clone();
        let saving = cx.background_spawn(async move {
            let result = save_all(&pool, &spans).await;
            (spans, result)
        });
        self.activity.saving = Some(cx.spawn(async move |this, cx| {
            let (spans, result) = saving.await;
            this.update(cx, |this, cx| {
                this.activity.saving = None;
                let is_settled = !matches!(&result, Err(error) if is_connection_error(error));
                if is_settled {
                    // Yazılırken uzayan aralık beklemede kalır.
                    this.activity.waiting.retain(|span| !spans.contains(span));
                }
                this.activity.problem = result.err().map(|error| problem(&error));
                this.read_activity(cx);
            })
            .ok();
        }));
    }

    fn read_activity(&mut self, cx: &mut Context<Self>) {
        let Some(pool) = self.pool.clone().filter(|_| self.activity.is_shown) else {
            return;
        };
        let reading = cx.background_spawn(async move { db::activity::today(&pool).await });
        self.activity.reading = Some(cx.spawn(async move |this, cx| {
            let result = reading.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(today) => this.activity.today = today,
                    Err(error) => this.activity.problem = Some(problem(&error)),
                }
                cx.notify();
            })
            .ok();
        }));
    }
}

fn problem(error: &db::Error) -> SharedString {
    if is_connection_error(error) {
        return "Veritabanına ulaşılamıyor. Süre sayılıyor, bağlanınca yazılacak.".into();
    }
    format!("Süreler yazılamadı ya da okunamadı: {error}").into()
}

/// Bir aralık yazılamazsa ötekiler yine yazılır; ilk hata döner.
pub(super) async fn save_all(pool: &db::Pool, spans: &[Span]) -> Result<(), db::Error> {
    let mut result = Ok(());
    for span in spans {
        let saved = db::activity::save(pool, span).await;
        if matches!(&saved, Err(error) if is_connection_error(error)) {
            return saved;
        }
        result = result.and(saved);
    }
    result
}
