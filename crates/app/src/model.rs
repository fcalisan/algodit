//! Uygulamanın tek durumu: günün işleri, süren odak ve veritabanı sırası.
//!
//! Ekranlar bu modeli okur ve yöntemlerini çağırır. Model değişiklikleri
//! veritabanı sırasına yazar; ekran hiçbir zaman veritabanını beklemez.

mod activity;
mod backup;
mod board;
mod clips;
mod drawings;
mod export;
mod guard;
mod lock;
mod note;
mod records;
mod sites;
mod sound;
mod vault;

use std::{
    collections::HashMap,
    time::{Duration, Instant, SystemTime},
};

use algodit_core::{
    config,
    db::{
        self,
        board::Edit,
        focus::Unfinished,
        recorder::{Change, Extra, Recorder, Shown, Snapshot, is_connection_error},
        vault::SealedRecord,
    },
    focus::{Event, Focus, Phase},
    report::Run,
    scoring,
    settings::Settings,
    task::{self, Draft},
};
use gpui_kit::{AppContext as _, Context, EntityId, SharedString, Task};
use smol::channel::{Receiver, Sender, unbounded};

use crate::{
    platform::{activity::KeepAwake, notify},
    theme,
};

use activity::Activity;
use clips::Clips;
use guard::Guard;
use lock::Lock;
use sites::Sites;
use sound::Music;

pub use activity::Period;
pub use backup::Backup;
pub use board::TypedKey;
pub use clips::{AskPlace, AskedImage, NewImage, Place};
pub use drawings::Sketch;
pub use export::Format;
pub use lock::AskReason;
pub use sound::OpenPlayer;
pub use vault::{Vault, VaultView};

/// Program aniden kapanırsa en çok bu kadar süre kaybolur.
const SAVE_EVERY: Duration = Duration::from_secs(15);
const RETRY_EVERY: Duration = Duration::from_secs(3);
/// Kapanışta kayıtların bitmesi için en uzun bekleme.
const QUIT_WAIT: Duration = Duration::from_secs(3);
const DAY_CHECK_EVERY: Duration = Duration::from_secs(60);

pub enum Connection {
    Connecting,
    Failed(SharedString),
    Ready,
}

/// Üzerinde çalışılan iş.
pub struct Active {
    pub task_id: i64,
    pub title: SharedString,
    pub focus: Focus,
    last_tick: Instant,
    last_saved: Duration,
    /// Süren çalışmanın başı; sayaç dururken boştur.
    run_started: Option<SystemTime>,
}

enum Job {
    Change(Change),
    Reload,
    /// Kasanın kayıtlarını okur. Sıradan geçtiği için kilitlemeden önceki son
    /// yazılan da gelir.
    ReadVault,
    /// Sıradaki her şey yazılınca haber verir.
    Flush(Sender<()>),
}

enum Report {
    Loaded(Box<Snapshot>),
    VaultRead(Result<Vec<SealedRecord>, String>),
    /// Okunamadı ya da bağlantı bekleniyor.
    Error(String),
    /// Bu değişiklik yazılamadı ve bir daha denenmeyecek.
    Lost(String, Box<Change>),
}

pub struct Model {
    pub connection: Connection,
    pub data: Snapshot,
    pub active: Option<Active>,
    /// Son kayıt hatası. Kayıt başarılı olunca silinir.
    pub error: Option<SharedString>,
    pub vault: Vault,
    guard: Guard,
    lock: Lock,
    sites: Sites,
    clips: Clips,
    music: Music,
    /// Okunmuş şemalar.
    drawings: HashMap<i64, Sketch>,
    /// `⌃⌥F` kurulamadıysa nedeni.
    pub hotkey_problem: Option<SharedString>,
    /// Son yedek. Program açıldığından beri alınmadıysa boştur.
    pub backup: Option<Backup>,
    pub activity: Activity,
    day: jiff::civil::Date,
    /// Yedek ve aktivite için; değişiklikler `jobs` sırasından geçer.
    pool: Option<db::Pool>,
    jobs: Option<Sender<Job>>,
    ticker: Option<Task<()>>,
    keep_awake: Option<KeepAwake>,
    /// Yazılmakta olan kutular ve bekleme süresi.
    typed: Vec<(TypedKey, Edit)>,
    /// Kutusu bırakılınca kaydedilecek yazılar.
    held: Vec<(TypedKey, Edit)>,
    /// Penceresi açık olanlar.
    shown: Vec<Shown>,
    /// Süren aramanın kutusu.
    searcher: Option<EntityId>,
    typing: Option<Task<()>>,
    _tasks: Vec<Task<()>>,
}

impl Model {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.on_app_quit(Self::on_quit).detach();
        let model = cx.weak_entity();
        cx.on_system_sleep(move |cx| {
            model.update(cx, Self::on_sleep).ok();
        })
        .detach();
        let mut model = Self {
            connection: Connection::Connecting,
            data: Snapshot::default(),
            active: None,
            error: None,
            vault: Vault::default(),
            guard: Guard::default(),
            lock: Lock::default(),
            sites: Sites::default(),
            clips: Clips::default(),
            music: Music::default(),
            drawings: HashMap::new(),
            hotkey_problem: None,
            backup: None,
            activity: Activity::default(),
            day: today(),
            pool: None,
            jobs: None,
            ticker: None,
            keep_awake: None,
            typed: Vec::new(),
            typing: None,
            held: Vec::new(),
            shown: Vec::new(),
            searcher: None,
            _tasks: Vec::new(),
        };
        model.connect(cx);
        model
    }

    // ----- Veritabanı -----

    pub fn connect(&mut self, cx: &mut Context<Self>) {
        self.connection = Connection::Connecting;
        cx.notify();
        let opening = cx.background_spawn(open_database());
        let connecting = cx.spawn(async move |this, cx| {
            let result = opening.await;
            this.update(cx, |this, cx| match result {
                Ok((pool, snapshot, unfinished)) => {
                    this.on_connected(pool, snapshot, unfinished, cx);
                }
                Err(message) => {
                    this.connection = Connection::Failed(message.into());
                    cx.notify();
                }
            })
            .ok();
        });
        self._tasks = vec![connecting];
    }

    fn on_connected(
        &mut self,
        pool: db::Pool,
        snapshot: Snapshot,
        unfinished: Option<Unfinished>,
        cx: &mut Context<Self>,
    ) {
        let session = unfinished.as_ref().map(|unfinished| match unfinished {
            Unfinished::Session { id, .. } => *id,
            Unfinished::Break { session_id, .. } => *session_id,
        });
        let (jobs, job_queue) = unbounded();
        let (reports, report_queue) = unbounded();
        self.pool = Some(pool.clone());
        let writer =
            cx.background_spawn(write_loop(Recorder::new(pool, session), job_queue, reports));
        let reader = cx.spawn(async move |this, cx| {
            while let Ok(report) = report_queue.recv().await {
                if this
                    .update(cx, |this, cx| this.on_report(report, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let day_check = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(DAY_CHECK_EVERY).await;
                if this
                    .update(cx, |this, _| this.reload_if_day_changed())
                    .is_err()
                {
                    break;
                }
            }
        });

        self.jobs = Some(jobs);
        self._tasks.extend([writer, reader, day_check]);
        self.connection = Connection::Ready;
        self.data = snapshot;
        theme::apply(&self.data.settings.theme, cx);
        self.music.choice = self.data.settings.sound.clone();
        self.prepare_sounds(cx);
        self.on_apps_loaded(cx);
        if let Some(unfinished) = unfinished {
            self.restore(unfinished, cx);
        }
        self.update_lock(cx);
        self.listen_browsers(cx);
        cx.notify();
    }

    fn on_report(&mut self, report: Report, cx: &mut Context<Self>) {
        match report {
            Report::Loaded(snapshot) => {
                self.data = *snapshot;
                self.error = None;
                self.on_vault_loaded();
                self.on_apps_loaded(cx);
                self.update_lock(cx);
                // Süren işin adı detayda değişmiş olabilir.
                let title = self.active.as_ref().and_then(|a| self.task(a.task_id));
                let title = title.map(|task| task.title.clone());
                if let (Some(active), Some(title)) = (&mut self.active, title) {
                    active.title = title.into();
                }
            }
            Report::VaultRead(records) => self.on_vault_read(records),
            Report::Error(message) => self.error = Some(message.into()),
            Report::Lost(message, change) => {
                self.error = Some(message.into());
                if let Change::Edit(Edit::Vault(edit)) = *change {
                    self.on_vault_lost(&edit);
                }
            }
        }
        cx.notify();
    }

    fn send(&self, job: Job) {
        if let Some(jobs) = &self.jobs {
            // Kanal sınırsızdır; yalnızca yazıcı durduysa hata verir.
            jobs.try_send(job).ok();
        }
    }

    fn change(&self, change: Change) {
        self.send(Job::Change(change));
    }

    pub fn reload_if_day_changed(&mut self) {
        let day = today();
        if self.day != day {
            self.day = day;
            self.send(Job::Reload);
        }
    }

    /// Uyuyan bilgisayarda süre de işlemez: ikisi de şimdi yapılır.
    fn on_sleep(&mut self, cx: &mut Context<Self>) {
        self.lock_vault(cx);
        self.clear_copied();
    }

    fn on_quit(&mut self, cx: &mut Context<Self>) -> impl Future<Output = ()> + use<> {
        self.music.hush();
        // Oynatıcının penceresi duyup durur.
        cx.notify();
        self.flush_typed();
        self.vault = Vault::default();
        self.clear_copied();
        if let Some(active) = &mut self.active
            && matches!(active.focus.phase(), Phase::Focus | Phase::Paused)
        {
            active.focus.pause();
            let elapsed = active.focus.elapsed();
            let run = active.run();
            self.change(Change::SaveSession {
                elapsed,
                paused: true,
                run,
            });
        }
        let (done, flushed) = unbounded();
        self.send(Job::Flush(done));
        let spans = self.activity.unsaved();
        let pool = self.pool.clone();
        // GPUI kapanışta yalnızca 200 ms bekler; yavaş bir anda son yazılanlar
        // kaybolmasın diye burada beklenir.
        smol::block_on(smol::future::or(
            async {
                flushed.recv().await.ok();
                if let Some(pool) = pool {
                    activity::save_all(&pool, &spans).await.ok();
                }
            },
            async {
                smol::Timer::after(QUIT_WAIT).await;
            },
        ));
        std::future::ready(())
    }

    // ----- İşler ve ayarlar -----

    /// Süresi de ritmi de yazılmamış iş ilk ritimle çalışır.
    pub fn parse(&self, line: &str) -> Option<Draft> {
        let names = self.data.rhythms.iter().map(|r| r.name.as_str());
        let mut draft = task::parse_quick_add(line, names.clone(), today())?;
        if draft.estimate.is_none() && draft.rhythm.is_none() {
            draft.rhythm = names.into_iter().next().map(str::to_owned);
        }
        Some(draft)
    }

    /// Bütün işler listesi açıldı ya da kapandı.
    pub fn show_all(&mut self, all: bool) {
        self.change(Change::ShowAll(all));
    }

    /// Tarlayı okutur ya da okumayı bırakır.
    pub fn show_farm(&mut self, shown: bool) {
        self.change(Change::ShowFarm(shown));
    }

    pub fn add_task(&mut self, draft: Draft) {
        self.change(Change::AddTask(draft));
    }

    pub fn toggle_done(&mut self, task_id: i64, cx: &mut Context<Self>) {
        // Tekrar eden işin devamına son yazılan da geçsin.
        self.flush_typed();
        let done = !self.task(task_id).is_some_and(|task| task.done);
        if self.is_active(task_id) {
            self.stop(cx);
            if let Some(active) = &mut self.active {
                if active.focus.phase() == Phase::AskDone {
                    return self.confirm_done(cx);
                }
                active.focus.mark_done(done);
            }
            self.close_if_idle();
            self.update_ticker(cx);
        }
        self.change(Change::SetDone { task_id, done });
    }

    pub fn delete_task(&mut self, task_id: i64) {
        self.flush_typed();
        if !self.is_active(task_id) {
            self.change(Change::DeleteTask(task_id));
        }
    }

    pub fn save_settings(&mut self, settings: Settings, cx: &mut Context<Self>) {
        theme::apply(&settings.theme, cx);
        self.tell_browsers(cx);
        self.store_settings(settings);
        cx.notify();
    }

    /// Kutulardaki kopya eski olabilir; ses her zaman şimdiki seçimdir.
    fn store_settings(&mut self, settings: Settings) {
        self.data.settings = Settings {
            sound: self.music.choice.clone(),
            ..settings
        };
        self.change(Change::SaveSettings(self.data.settings.clone()));
    }

    pub fn add_rhythm(&mut self, work_min: i32, rest_min: i32) {
        self.change(Change::AddRhythm { work_min, rest_min });
    }

    pub fn delete_rhythm(&mut self, id: i64) {
        self.change(Change::DeleteRhythm(id));
    }

    pub fn is_active(&self, task_id: i64) -> bool {
        self.active.as_ref().is_some_and(|a| a.task_id == task_id)
    }

    // ----- Odak döngüsü -----

    /// İşi başlatır. Başka bir iş sürüyorsa hiçbir şey yapmaz.
    pub fn start(&mut self, task_id: i64, cx: &mut Context<Self>) {
        if self.active.is_some() {
            return;
        }
        self.flush_typed();
        let ratio = self.data.settings.rest_ratio();
        let Some(task) = self.task(task_id).filter(|task| !task.done) else {
            return;
        };
        let focus = Focus::start(task.plan(ratio));
        self.active = Some(Active::new(task_id, task.title.clone(), focus));
        self.lock.enter(task_id);
        self.plan_for_today(task_id);
        self.on_round_started(cx);
    }

    pub fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        match active.focus.phase() {
            Phase::Focus => active.focus.pause(),
            Phase::Paused => active.resume(),
            Phase::Ready => {
                active.resume();
                return self.on_round_started(cx);
            }
            _ => return,
        }
        let change = Change::SaveSession {
            elapsed: active.focus.elapsed(),
            paused: active.focus.phase() == Phase::Paused,
            run: active.run(),
        };
        self.change(change);
        self.update_ticker(cx);
    }

    /// Turu erken bitirir, ardından "bitti mi?" sorulur.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        if matches!(active.focus.phase(), Phase::Focus | Phase::Paused) {
            active.focus.stop();
            self.save_finished_round();
            self.update_ticker(cx);
        }
    }

    pub fn confirm_done(&mut self, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        if active.focus.phase() != Phase::AskDone {
            return;
        }
        active.focus.confirm_done(SystemTime::now());
        let task_id = active.task_id;
        self.change(Change::SetDone {
            task_id,
            done: true,
        });
        self.on_break_changed(cx);
    }

    /// `false` dönerse ek süre girilmesi gerekir.
    pub fn not_done(&mut self, extra: Duration, cx: &mut Context<Self>) -> bool {
        let Some(active) = &mut self.active else {
            return false;
        };
        if !active.focus.not_done(extra, SystemTime::now()) {
            return false;
        }
        let task_id = active.task_id;
        if !extra.is_zero() {
            self.change(Change::ExtendTask { task_id, extra });
        }
        self.on_break_changed(cx);
        true
    }

    pub fn change_break(&mut self, minutes: i64, cx: &mut Context<Self>) {
        if let Some(active) = &mut self.active {
            active.focus.change_break(minutes, SystemTime::now());
            self.on_break_changed(cx);
        }
    }

    /// Molayı atlar; iş sürüyorsa sıradaki tur hemen başlar.
    pub fn skip_break(&mut self, cx: &mut Context<Self>) {
        if let Some(active) = &mut self.active
            && matches!(active.focus.phase(), Phase::Break { .. })
        {
            active.focus.skip_break();
            self.change(Change::EndBreak { skipped: true });
            self.go_on(cx);
        }
    }

    /// Bekleyen tur varsa başlatır, iş bittiyse sayacı kapatır.
    fn go_on(&mut self, cx: &mut Context<Self>) {
        if let Some(active) = &mut self.active
            && active.focus.phase() == Phase::Ready
        {
            active.resume();
            return self.on_round_started(cx);
        }
        self.close_if_idle();
        self.update_ticker(cx);
    }

    /// Bitmemiş işi sonraya bırakır; kalan süresi işte durur.
    pub fn leave(&mut self, cx: &mut Context<Self>) {
        self.stop(cx);
        if let Some(active) = self.active.take()
            && matches!(active.focus.phase(), Phase::Break { .. })
        {
            self.change(Change::EndBreak { skipped: true });
        }
        self.update_ticker(cx);
    }

    fn restore(&mut self, unfinished: Unfinished, cx: &mut Context<Self>) {
        let ratio = self.data.settings.rest_ratio();
        let (Unfinished::Session { task_id, .. } | Unfinished::Break { task_id, .. }) = unfinished;
        let Some(task) = self.task(task_id) else {
            // İş bugünün listesinde değil: oturumu puanıyla kapat.
            if let Unfinished::Session { elapsed, .. } = unfinished {
                let points = scoring::points(elapsed, self.data.settings.points_per_minute);
                self.change(Change::FinishSession {
                    elapsed,
                    points,
                    run: None,
                });
            }
            return;
        };
        let plan = task.plan(ratio);
        let focus = match unfinished {
            Unfinished::Session {
                planned, elapsed, ..
            } => Focus::restore(plan, planned, elapsed),
            Unfinished::Break {
                planned, ends_at, ..
            } => Focus::restore_break(plan, planned, ends_at, task.done),
        };
        self.active = Some(Active::new(task_id, task.title.clone(), focus));
        self.update_ticker(cx);
    }

    fn on_round_started(&mut self, cx: &mut Context<Self>) {
        cx.background_spawn(async { notify::request_permission() })
            .detach();
        if let Some(active) = &self.active
            && active.focus.phase() == Phase::Focus
        {
            self.change(Change::StartSession {
                task_id: active.task_id,
                planned: active.focus.planned(),
            });
        }
        self.update_ticker(cx);
    }

    fn save_finished_round(&mut self) {
        if let Some(active) = &mut self.active {
            let elapsed = active.focus.elapsed();
            let run = active.run();
            let points = scoring::points(elapsed, self.data.settings.points_per_minute);
            self.change(Change::FinishSession {
                elapsed,
                points,
                run,
            });
            self.activity.save_soon();
        }
    }

    fn on_break_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(active) = &self.active
            && let Phase::Break { planned, ends_at } = active.focus.phase()
        {
            self.change(Change::SaveBreak { planned, ends_at });
        }
        // Hiç çalışılmadıysa mola da yoktur; beklemeden sürer.
        self.go_on(cx);
    }

    fn close_if_idle(&mut self) {
        if self
            .active
            .as_ref()
            .is_some_and(|a| a.focus.phase() == Phase::Idle)
        {
            self.active = None;
        }
    }

    // ----- Zaman -----

    /// Sayaç yalnızca odak ve mola sırasında çalışır. Evre değişince kilit ve ses
    /// de değişir.
    fn update_ticker(&mut self, cx: &mut Context<Self>) {
        self.update_lock(cx);
        self.update_sound(cx);
        let phase = self.active.as_ref().map(|active| active.focus.phase());
        if !matches!(phase, Some(Phase::Focus | Phase::Break { .. })) {
            self.ticker = None;
            self.keep_awake = None;
        } else if self.ticker.is_none() {
            self.keep_awake = Some(KeepAwake::begin("Odak sayacı çalışıyor"));
            self.ticker = Some(cx.spawn(async move |this, cx| {
                while let Ok(wait) = this.update(cx, |this, _| this.until_next_second()) {
                    cx.background_executor().timer(wait).await;
                    if this.update(cx, Self::tick).is_err() {
                        break;
                    }
                }
            }));
        }
        cx.notify();
    }

    /// Ekrandaki saniyenin değişeceği an; gereksiz uyanmayı önler.
    fn until_next_second(&self) -> Duration {
        let left = self
            .active
            .as_ref()
            .map_or(Duration::ZERO, |a| a.focus.time_left(SystemTime::now()));
        let rest = Duration::from_nanos(u64::from(left.subsec_nanos()));
        if rest < Duration::from_millis(5) {
            Duration::from_secs(1)
        } else {
            rest
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        // `Instant` macOS'ta uykuda ilerlemez: kapalı kapak süre yazdırmaz.
        let worked = active.last_tick.elapsed();
        active.last_tick = Instant::now();
        let event = active.focus.tick(worked, SystemTime::now());
        let elapsed = active.focus.elapsed();

        if active.focus.phase() == Phase::Focus
            && elapsed.saturating_sub(active.last_saved) >= SAVE_EVERY
        {
            active.last_saved = elapsed;
            let run = active.run();
            self.change(Change::SaveSession {
                elapsed,
                paused: false,
                run,
            });
        }
        if let Some(event) = event {
            self.on_event(event, cx);
        }
        cx.notify();
    }

    fn on_event(&mut self, event: Event, cx: &mut Context<Self>) {
        let title = self
            .active
            .as_ref()
            .map(|a| a.title.clone())
            .unwrap_or_default();
        match event {
            Event::RoundOver => {
                self.save_finished_round();
                self.on_break_changed(cx);
                notify::show("Tur bitti, mola zamanı", title, cx);
            }
            Event::TimeUp => {
                self.save_finished_round();
                self.update_ticker(cx);
                notify::show("Süre doldu. İş bitti mi?", title, cx);
            }
            Event::BreakOver => {
                self.change(Change::EndBreak { skipped: false });
                self.close_if_idle();
                self.update_ticker(cx);
                let body = if self.active.is_some() {
                    title
                } else {
                    "Sıradaki işi seç".into()
                };
                notify::show("Mola bitti", body, cx);
                self.music.ring();
            }
        }
    }
}

impl Active {
    fn new(task_id: i64, title: String, focus: Focus) -> Self {
        Self {
            task_id,
            title: title.into(),
            last_tick: Instant::now(),
            last_saved: focus.elapsed(),
            run_started: (focus.phase() == Phase::Focus).then(SystemTime::now),
            focus,
        }
    }

    fn resume(&mut self) {
        self.focus.resume();
        self.last_tick = Instant::now();
        self.last_saved = self.focus.elapsed();
        self.run_started = Some(SystemTime::now());
    }

    /// Süren çalışmanın şimdiki hâli. Sayaç durduysa son hâlidir ve bir kez döner:
    /// duraklatılmış tur bitirilince çalışma uzamaz.
    fn run(&mut self) -> Option<Run> {
        let started = self.run_started?;
        if self.focus.phase() != Phase::Focus {
            self.run_started = None;
        }
        Some(Run {
            started,
            ended: SystemTime::now().max(started),
        })
    }
}

/// Bilgisayarın saat dilimine göre bugün.
pub fn today() -> jiff::civil::Date {
    jiff::ZonedDateTime::now().date()
}

async fn open_database() -> Result<(db::Pool, Snapshot, Option<Unfinished>), String> {
    let url = config::database_url().map_err(|error| error.to_string())?;
    let open = async {
        let pool = db::connect(&url).await?;
        let unfinished = db::focus::unfinished(&pool).await?;
        let snapshot = Snapshot::load(&pool, &Extra::default()).await?;
        Ok((pool, snapshot, unfinished))
    };
    open.await.map_err(|error: db::Error| error.to_string())
}

/// Değişiklikleri sırayla yazar. Bağlantı koparsa aynı değişikliği tekrar dener.
async fn write_loop(mut recorder: Recorder, jobs: Receiver<Job>, reports: Sender<Report>) {
    while let Ok(job) = jobs.recv().await {
        // Yazılamayan değişikliğin hatası; sonraki değişikliğe kadar görünür.
        let mut lost = None;
        match job {
            Job::Flush(done) => {
                done.send(()).await.ok();
                continue;
            }
            Job::Reload => {}
            Job::ReadVault => {
                let records = loop {
                    match recorder.vault_records().await {
                        Err(error) if is_connection_error(&error) => {
                            reports.send(Report::Error(error.to_string())).await.ok();
                            smol::Timer::after(RETRY_EVERY).await;
                        }
                        read => break read.map_err(|error| error.to_string()),
                    }
                };
                reports.send(Report::VaultRead(records)).await.ok();
            }
            Job::Change(change) => {
                let mut failed = false;
                while let Err(error) = recorder.apply(&change).await {
                    failed = true;
                    if !is_connection_error(&error) {
                        lost = Some((error.to_string(), Box::new(change.clone())));
                        break;
                    }
                    reports.send(Report::Error(error.to_string())).await.ok();
                    smol::Timer::after(RETRY_EVERY).await;
                }
                // Sık kayıtta listeyi yeniden okumaya gerek yok; hata yazısı
                // kaldıysa okunur ve silinir.
                if !failed && matches!(change, Change::SaveSession { .. }) {
                    continue;
                }
            }
        }
        let report = match recorder.snapshot().await {
            Ok(snapshot) => Report::Loaded(Box::new(snapshot)),
            Err(error) => Report::Error(error.to_string()),
        };
        reports.send(report).await.ok();
        if let Some((message, change)) = lost {
            reports.send(Report::Lost(message, change)).await.ok();
        }
    }
}
