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
use jiff::{ToSpan as _, ZonedDateTime, civil::Date};

use super::{Model, today};
use crate::platform::{activity::KeepAwake, front_app};

const LOOK_EVERY: Duration = Duration::from_secs(5);
/// Süren aralık kaç bakışta bir yazılır: 15 saniye.
const LOOKS_PER_SAVE: u32 = 3;

/// Ekranda süreleri gösterilen günler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    /// Kaç gün önce. Gün dönünce bugün yine bugündür.
    Day(i32),
    /// Bugün ve önceki 6 gün.
    Week,
}

impl Period {
    pub const TODAY: Self = Self::Day(0);

    /// İlk ve son gün.
    pub fn days(self, today: Date) -> (Date, Date) {
        match self {
            Self::Day(ago) => {
                let day = today.saturating_sub(ago.days());
                (day, day)
            }
            Self::Week => (today.saturating_sub(6.days()), today),
        }
    }

    pub fn before(self) -> Self {
        match self {
            Self::Day(ago) => Self::Day(ago + 1),
            Self::Week => Self::Day(1),
        }
    }

    /// Bugünden sonrası yoktur.
    pub fn after(self) -> Option<Self> {
        match self {
            Self::Day(ago) if ago > 0 => Some(Self::Day(ago - 1)),
            _ => None,
        }
    }
}

pub struct Activity {
    period: Period,
    /// Seçili günlerin süreleri; yalnızca Aktivite sekmesi açıkken okunur.
    /// Henüz okunmadıysa boştur.
    times: Option<Vec<AppTime>>,
    save_problem: Option<SharedString>,
    read_problem: Option<SharedString>,
    is_shown: bool,
    tracker: Tracker,
    looks: u32,
    /// Yazılmayı bekleyen aralıklar; her birinin yalnızca son hâli durur.
    waiting: Vec<Span>,
    saving: Option<Task<()>>,
    /// Süreleri silinecek programlar. Süren yazma bitince silinir, yoksa
    /// silinen aralık geri gelirdi.
    doomed: Vec<i64>,
    reading: Option<Task<()>>,
    watching: Option<Watching>,
}

/// Program arkadayken de saat geç kalmasın diye App Nap engellenir.
struct Watching {
    _awake: KeepAwake,
    _task: Task<()>,
}

impl Default for Activity {
    fn default() -> Self {
        Self {
            period: Period::TODAY,
            times: None,
            save_problem: None,
            read_problem: None,
            is_shown: false,
            tracker: Tracker::default(),
            looks: 0,
            waiting: Vec::new(),
            saving: None,
            doomed: Vec::new(),
            reading: None,
            watching: None,
        }
    }
}

impl Activity {
    pub fn period(&self) -> Period {
        self.period
    }

    pub fn times(&self) -> &[AppTime] {
        self.times.as_deref().unwrap_or_default()
    }

    pub fn is_read(&self) -> bool {
        self.times.is_some()
    }

    pub fn problem(&self) -> Option<SharedString> {
        self.save_problem.clone().or(self.read_problem.clone())
    }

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

    /// Aktivite sekmesi açıldı ya da kapandı. Açılınca bugünü gösterir.
    pub fn show_activity(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.activity.is_shown = shown;
        self.show_period(Period::TODAY, cx);
    }

    pub fn show_period(&mut self, period: Period, cx: &mut Context<Self>) {
        if self.activity.period != period {
            self.activity.period = period;
            // Başka günün süreleri yeni günün adıyla görünmesin.
            self.activity.times = None;
        }
        self.read_activity(cx);
        cx.notify();
    }

    /// Programın bütün günlerdeki sürelerini siler.
    pub fn delete_activity(&mut self, app: i64) {
        self.activity.tracker.forget(app);
        self.activity.waiting.retain(|span| span.app != app);
        self.activity.doomed.push(app);
        self.send_doomed();
    }

    fn send_doomed(&mut self) {
        if self.activity.saving.is_none() {
            for app in std::mem::take(&mut self.activity.doomed) {
                self.change(Change::DeleteActivity(app));
            }
        }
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
                this.send_doomed();
                let is_settled = !matches!(&result, Err(error) if is_connection_error(error));
                if is_settled {
                    // Yazılırken uzayan aralık beklemede kalır.
                    this.activity.waiting.retain(|span| !spans.contains(span));
                }
                this.activity.save_problem = result.err().map(|error| problem(&error));
                this.read_activity(cx);
            })
            .ok();
        }));
    }

    fn read_activity(&mut self, cx: &mut Context<Self>) {
        let Some(pool) = self.pool.clone().filter(|_| self.activity.is_shown) else {
            return;
        };
        let (from, to) = self.activity.period.days(today());
        let reading =
            cx.background_spawn(async move { db::activity::times(&pool, from, to).await });
        self.activity.reading = Some(cx.spawn(async move |this, cx| {
            let result = reading.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(times) => {
                        this.activity.times = Some(times);
                        this.activity.read_problem = None;
                    }
                    Err(error) => this.activity.read_problem = Some(problem(&error)),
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
