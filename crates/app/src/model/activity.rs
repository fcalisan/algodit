//! Aktivite takibi: öndeki program seçilenlerdense süresini sayar.

use std::{collections::HashSet, time::Duration};

use algodit_core::{
    activity::{Detail, Span, Tracker},
    db::{
        self,
        activity::{AppTime, TrackedApp},
        recorder::{Change, is_connection_error},
    },
    editor_title,
    report::Report,
    site,
};
use gpui_kit::{AppContext as _, Context, SharedString, Task};
use jiff::{ToSpan as _, ZonedDateTime, civil::Date};

use super::{Model, today};
use crate::platform::{
    accessibility,
    activity::KeepAwake,
    browser::{self, Tab},
    front_app::{self, Front},
    is_driven,
};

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
    /// Takip edilen editör var ama başlığını okuma izni yok.
    is_blind: bool,
    /// Sitesi izin olmadığı için okunamayan son tarayıcı.
    blocked_browser: Option<String>,
    /// Başlıklardan öğrenilen projeler. Dosya açık değilken de tanınırlar.
    projects: HashSet<String>,
    tracker: Tracker,
    looks: u32,
    /// Yazılmayı bekleyen aralıklar; her birinin yalnızca son hâli durur.
    waiting: Vec<Span>,
    saving: Option<Task<()>>,
    /// Süreleri silinecek programlar. Süren yazma bitince silinir, yoksa
    /// silinen aralık geri gelirdi.
    doomed: Vec<i64>,
    reading: Option<Task<()>>,
    /// Son turun karnesi; yalnızca Odak sekmesi açıkken okunur.
    report: Option<Report>,
    is_report_shown: bool,
    reading_report: Option<Task<()>>,
    watching: Option<Watching>,
}

/// Öndeki programda bakılacak yer; süreç numarasıyla.
enum Look {
    Nothing,
    Title(i32),
    Tab(i32),
}

enum Seen {
    Nothing,
    Title(String),
    Tab(Tab),
}

impl Look {
    /// Yanıt vermeyen program 1,5 saniyeye kadar bekletir.
    fn read(self) -> Seen {
        match self {
            Self::Nothing => Seen::Nothing,
            Self::Title(pid) => accessibility::window_title(pid).map_or(Seen::Nothing, Seen::Title),
            Self::Tab(pid) => Seen::Tab(browser::open_tab(pid)),
        }
    }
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
            is_blind: false,
            blocked_browser: None,
            projects: HashSet::new(),
            tracker: Tracker::default(),
            looks: 0,
            waiting: Vec::new(),
            saving: None,
            doomed: Vec::new(),
            reading: None,
            report: None,
            is_report_shown: false,
            reading_report: None,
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

    pub fn report(&self) -> Option<&Report> {
        self.report.as_ref()
    }

    /// Editör başlıklarından öğrenilen projeler.
    pub(super) fn projects(&self) -> impl Iterator<Item = &String> {
        self.projects.iter()
    }

    /// Süren aralığı sıradaki bakışta yazdırır.
    pub(super) fn save_soon(&mut self) {
        self.looks = LOOKS_PER_SAVE;
    }

    pub fn is_blind(&self) -> bool {
        self.is_blind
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
    /// İlk editör ve her tarayıcı seçilince macOS'un izin penceresi açılır.
    pub fn set_tracked(
        &mut self,
        bundle_id: String,
        name: String,
        enabled: bool,
        cx: &mut Context<Self>,
    ) {
        if enabled && editor_title::is_editor(&bundle_id) && !accessibility::is_allowed() {
            self.ask_accessibility();
        }
        if enabled && site::is_browser(&bundle_id) {
            self.ask_automation(bundle_id.clone(), cx).detach();
        }
        self.change(Change::SetTracked {
            bundle_id,
            name,
            enabled,
        });
    }

    pub fn ask_accessibility(&self) {
        if !is_driven() {
            accessibility::ask();
        }
    }

    /// İzin çıkmadıysa `false` döner; o zaman Sistem Ayarları'ndan verilir.
    pub fn ask_automation(&self, bundle_id: String, cx: &mut Context<Self>) -> Task<bool> {
        if is_driven() {
            return Task::ready(true);
        }
        cx.background_spawn(async move { browser::ask(&bundle_id) })
    }

    /// Sitesi okunamayan tarayıcının kimliği ve adı.
    pub fn blocked_browser(&self) -> Option<(&str, &str)> {
        let app = self.tracked(self.activity.blocked_browser.as_deref()?)?;
        Some((&app.bundle_id, &app.name))
    }

    /// Aktivite sekmesi açıldı ya da kapandı. Açılınca bugünü gösterir.
    pub fn show_activity(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.activity.is_shown = shown;
        self.show_period(Period::TODAY, cx);
    }

    /// Odak sekmesi açıldı ya da kapandı.
    pub fn show_report(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.activity.is_report_shown = shown;
        self.activity.report = None;
        self.read_report(cx);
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
                while let Ok((front, look)) = this.update(cx, |this, _| this.front()) {
                    let read = async move { look.read() };
                    let seen = cx.background_executor().spawn(read).await;
                    let done = this.update(cx, |this, cx| this.look_around(front, seen, cx));
                    if done.is_err() {
                        break;
                    }
                    cx.background_executor().timer(LOOK_EVERY).await;
                }
            });
            self.activity.watching = Some(Watching {
                _awake: KeepAwake::begin("Aktivite takibi açık"),
                _task: task,
            });
        } else if !wanted && self.activity.watching.is_some() {
            // Son bakış süren aralığı kapatır.
            self.look_around(None, Seen::Nothing, cx);
            self.activity.watching = None;
        }
        self.read_activity(cx);
        self.read_report(cx);
    }

    fn front(&self) -> (Option<Front>, Look) {
        let front = front_app::front();
        // Takip edilmeyen programın içine bakılmaz.
        let look = match &front {
            Some(Front { bundle_id, pid }) if self.tracked(bundle_id).is_some() => {
                if editor_title::is_editor(bundle_id) && accessibility::is_allowed() {
                    Look::Title(*pid)
                } else if site::is_browser(bundle_id) {
                    Look::Tab(*pid)
                } else {
                    Look::Nothing
                }
            }
            _ => Look::Nothing,
        };
        (front, look)
    }

    fn tracked(&self, bundle_id: &str) -> Option<&TrackedApp> {
        let mut apps = self.data.apps.iter();
        apps.find(|app| app.enabled && app.bundle_id == bundle_id)
    }

    fn look_around(&mut self, front: Option<Front>, seen: Seen, cx: &mut Context<Self>) {
        let app = front.and_then(|front| self.tracked(&front.bundle_id));
        let front = app.map(|app| {
            let detail = match &seen {
                Seen::Title(title) => {
                    let known = &self.activity.projects;
                    editor_title::read(title, &app.bundle_id, &app.name, known)
                }
                Seen::Tab(Tab::Url(url)) => Detail {
                    site: site::read(url),
                    ..Detail::default()
                },
                _ => Detail::default(),
            };
            (app.id, detail)
        });
        let blocked_browser = match &seen {
            Seen::Tab(Tab::NotAllowed) => app.map(|app| app.bundle_id.clone()),
            // İzinsiz tarayıcı başka yanıt vermez: izin gelmiş demektir.
            Seen::Tab(_) => None,
            _ => self.activity.blocked_browser.clone(),
        };
        let has_editor = self
            .data
            .apps
            .iter()
            .any(|app| app.enabled && editor_title::is_editor(&app.bundle_id));
        let is_blind = has_editor && !accessibility::is_allowed();
        let activity = &mut self.activity;
        if activity.is_blind != is_blind || activity.blocked_browser != blocked_browser {
            activity.is_blind = is_blind;
            activity.blocked_browser = blocked_browser;
            cx.notify();
        }
        if let Some((_, detail)) = &front {
            activity.projects.extend(detail.project.clone());
        }
        let over = activity
            .tracker
            .look(&ZonedDateTime::now(), front, front_app::idle());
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
                this.read_report(cx);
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

    /// Turun sonu veritabanına birkaç saniye geç yazılır; karne her yazmadan
    /// sonra yeniden okunur ve kendini düzeltir.
    fn read_report(&mut self, cx: &mut Context<Self>) {
        let Some(pool) = self.pool.clone().filter(|_| self.activity.is_report_shown) else {
            return;
        };
        let reading = cx.background_spawn(async move { db::focus::last_report(&pool).await });
        self.activity.reading_report = Some(cx.spawn(async move |this, cx| {
            // Okunamazsa eski hâli kalır; hatayı sıradaki kayıt zaten söyler.
            let Ok(report) = reading.await else { return };
            this.update(cx, |this, cx| {
                if this.activity.report != report {
                    this.activity.report = report;
                    cx.notify();
                }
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
