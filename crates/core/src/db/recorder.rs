//! Veritabanına giden bütün değişiklikler. Uygulama bunları tek sırada,
//! geliş sırasıyla uygular; böylece ekran veritabanını beklemez.

use std::time::{Duration, SystemTime};

use sqlx::PgPool;

use super::{
    Error,
    activity::{self, TrackedApp},
    board::{Board, Detail, Edit},
    challenges::{self, DayChallenge},
    farm, focus,
    ideas::{self, IdeaRow, OpenIdea},
    locks::{self, LockedSite},
    projects::{self, CategoryRow, ProjectRow},
    search::{self, Found, Search},
    settings, stats,
    tasks::{self, RhythmRow, TaskRow},
    vault::{self, SealedRecord},
};
use crate::{
    farm::Farm, lock::Target, report::Run, settings::Settings, stats::Stats, task::Draft,
    vault::Locks,
};

/// Penceresi açık olan iş, fikir ya da proje. Ayrıntı yalnızca bunlar için okunur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shown {
    Task(i64),
    Idea(i64),
    Project(i64),
}

/// Açık pencerenin okunan ayrıntısı.
#[derive(Clone, Debug)]
pub enum Opened {
    Task(Box<Detail>),
    Idea(OpenIdea),
    Project(Box<Board>),
}

#[derive(Clone, Debug)]
pub enum Change {
    AddTask(Draft),
    SetDone {
        task_id: i64,
        done: bool,
    },
    DeleteTask(i64),
    ExtendTask {
        task_id: i64,
        extra: Duration,
    },
    Edit(Edit),
    /// Değişiklik değildir, nelerin ayrıntısının okunacağını seçer.
    Show(Vec<Shown>),
    /// Bütün işler listesi okunsun mu? Bu da yalnızca okumayı seçer.
    ShowAll(bool),
    /// Tarla okunsun mu?
    ShowFarm(bool),
    /// Bu da değişiklik değildir: neyin aranacağını seçer.
    Search(Option<Search>),

    StartSession {
        task_id: i64,
        planned: Duration,
    },
    SaveSession {
        elapsed: Duration,
        paused: bool,
        /// Süren ya da yeni duran çalışma.
        run: Option<Run>,
    },
    FinishSession {
        elapsed: Duration,
        points: i32,
        run: Option<Run>,
    },
    SaveBreak {
        planned: Duration,
        ends_at: SystemTime,
    },
    EndBreak {
        skipped: bool,
    },

    SaveSettings(Settings),
    AddRhythm {
        work_min: i32,
        rest_min: i32,
    },
    DeleteRhythm(i64),

    /// Programın süresi sayılsın mı?
    SetTracked {
        bundle_id: String,
        name: String,
        enabled: bool,
    },
    /// Program odak sürerken kilitli mi?
    SetLocked {
        bundle_id: String,
        name: String,
        locked: bool,
    },
    /// Site odak sürerken kilitli mi?
    SetSite {
        name: String,
        locked: bool,
    },
    /// Kilitli olan sebep yazılarak açıldı. `planned` boşsa iş bitene kadardır.
    Unlock {
        target: Target,
        task_id: i64,
        reason: String,
        planned: Option<Duration>,
    },
    /// Programın bütün sürelerini siler.
    DeleteActivity(i64),
}

/// Ekranların gösterdiği her şey.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub tasks: Vec<TaskRow>,
    /// Bütün işler, `day::Place` sırasıyla. Yalnızca listesi açıkken okunur.
    pub all: Option<Vec<TaskRow>>,
    /// Bütün günlerin başakları. Yalnızca Tarla açıkken okunur.
    pub farm: Option<Farm>,
    /// İstatistik Tarla sekmesindedir, onunla birlikte okunur.
    pub stats: Option<Stats>,
    pub rhythms: Vec<RhythmRow>,
    pub settings: Settings,
    pub points: i32,
    pub challenges: Vec<DayChallenge>,
    pub projects: Vec<ProjectRow>,
    pub categories: Vec<CategoryRow>,
    /// En son açılan proje. Hiç proje yoksa boştur.
    pub board: Option<Board>,
    pub ideas: Vec<IdeaRow>,
    /// Açık pencereler. Silinmiş olanın ayrıntısı boştur.
    pub opened: Vec<(Shown, Option<Opened>)>,
    pub found: Option<Found>,
    /// Kasa kurulmadıysa boştur.
    pub vault: Option<Locks>,
    /// Süresi sayılan ya da eskiden sayılmış programlar.
    pub apps: Vec<TrackedApp>,
    /// Odak sürerken kilitli siteler, ada göre.
    pub sites: Vec<LockedSite>,
}

/// Yalnızca ekranda olduğu için okunanlar.
#[derive(Clone, Debug, Default)]
pub struct Extra {
    shown: Vec<Shown>,
    search: Option<Search>,
    all: bool,
    farm: bool,
}

impl Opened {
    async fn load(
        pool: &PgPool,
        shown: Shown,
        projects: &[ProjectRow],
    ) -> Result<Option<Self>, Error> {
        Ok(match shown {
            Shown::Task(id) => Detail::load(pool, id)
                .await?
                .map(|detail| Self::Task(Box::new(detail))),
            Shown::Idea(id) => ideas::open(pool, id).await?.map(Self::Idea),
            Shown::Project(id) => match projects.iter().find(|project| project.id == id) {
                Some(project) => {
                    let board = Board::load(pool, project.clone()).await?;
                    Some(Self::Project(Box::new(board)))
                }
                None => None,
            },
        })
    }
}

impl Snapshot {
    /// Günün görevlerini de kurar ve denetler; bonus aynı okumada puana girer.
    pub async fn load(pool: &PgPool, extra: &Extra) -> Result<Self, Error> {
        let settings = settings::load(pool).await?;
        farm::keep_goal(pool, settings.daily_goal).await?;
        let challenges = challenges::today(pool, &settings).await?;
        let (projects, open) = projects::all(pool).await?;
        let open = projects.iter().find(|project| Some(project.id) == open);
        let mut opened = Vec::with_capacity(extra.shown.len());
        for shown in &extra.shown {
            opened.push((*shown, Opened::load(pool, *shown, &projects).await?));
        }
        Ok(Self {
            board: match open {
                Some(project) => Some(Board::load(pool, project.clone()).await?),
                None => None,
            },
            opened,
            found: match &extra.search {
                Some(search) => Some(search::find(pool, search).await?),
                None => None,
            },
            ideas: ideas::all(pool).await?,
            projects,
            categories: projects::categories(pool).await?,
            tasks: tasks::today(pool).await?,
            all: match extra.all {
                true => Some(tasks::all(pool).await?),
                false => None,
            },
            farm: match extra.farm {
                true => Some(farm::load(pool, settings.daily_goal).await?),
                false => None,
            },
            stats: match extra.farm {
                true => Some(stats::load(pool).await?),
                false => None,
            },
            rhythms: tasks::rhythms(pool).await?,
            points: focus::points_today(pool).await?,
            vault: vault::locks(pool).await?,
            apps: activity::apps(pool).await?,
            sites: locks::sites(pool).await?,
            settings,
            challenges,
        })
    }
}

pub struct Recorder {
    pool: PgPool,
    /// Son başlayan oturum. Mola da bu oturuma yazılır.
    session: Option<i64>,
    extra: Extra,
}

impl Recorder {
    pub fn new(pool: PgPool, session: Option<i64>) -> Self {
        Self {
            pool,
            session,
            extra: Extra::default(),
        }
    }

    pub async fn apply(&mut self, change: &Change) -> Result<(), Error> {
        let pool = &self.pool;
        match change {
            Change::AddTask(draft) => tasks::add(pool, draft, None).await,
            Change::SetDone { task_id, done } => tasks::set_done(pool, *task_id, *done).await,
            Change::DeleteTask(id) => tasks::delete(pool, *id).await,
            Change::ExtendTask { task_id, extra } => tasks::extend(pool, *task_id, *extra).await,
            Change::Edit(edit) => edit.apply(pool).await,
            Change::Show(shown) => {
                self.extra.shown.clone_from(shown);
                Ok(())
            }
            Change::ShowAll(all) => {
                self.extra.all = *all;
                Ok(())
            }
            Change::ShowFarm(farm) => {
                self.extra.farm = *farm;
                Ok(())
            }
            Change::Search(search) => {
                self.extra.search = search.clone();
                Ok(())
            }
            Change::StartSession { task_id, planned } => {
                self.session = Some(focus::start(pool, *task_id, *planned).await?);
                Ok(())
            }
            Change::SaveSettings(settings) => settings::save(pool, settings).await,
            Change::AddRhythm { work_min, rest_min } => {
                tasks::add_rhythm(pool, *work_min, *rest_min).await
            }
            Change::DeleteRhythm(id) => tasks::delete_rhythm(pool, *id).await,
            Change::SetTracked {
                bundle_id,
                name,
                enabled,
            } => activity::set_tracked(pool, bundle_id, name, *enabled).await,
            Change::SetLocked {
                bundle_id,
                name,
                locked,
            } => activity::set_locked(pool, bundle_id, name, *locked).await,
            Change::SetSite { name, locked } => locks::set_site(pool, name, *locked).await,
            Change::Unlock {
                target,
                task_id,
                reason,
                planned,
            } => locks::unlock(pool, *target, *task_id, reason, *planned).await,
            Change::DeleteActivity(app) => activity::delete(pool, *app).await,
            Change::SaveSession { .. }
            | Change::FinishSession { .. }
            | Change::SaveBreak { .. }
            | Change::EndBreak { .. } => match self.session {
                Some(id) => apply_to_session(pool, id, change).await,
                None => Ok(()),
            },
        }
    }

    /// Kasanın kayıtları `Snapshot` içinde gelmez: yazarken dönen eski hâl
    /// yenisinin üstüne geçerdi.
    pub async fn vault_records(&self) -> Result<Vec<SealedRecord>, Error> {
        vault::records(&self.pool).await
    }

    pub async fn snapshot(&self) -> Result<Snapshot, Error> {
        Snapshot::load(&self.pool, &self.extra).await
    }
}

async fn save_run(pool: &PgPool, session: i64, run: &Option<Run>) -> Result<(), Error> {
    match run {
        Some(run) => focus::save_run(pool, session, run).await,
        None => Ok(()),
    }
}

async fn apply_to_session(pool: &PgPool, id: i64, change: &Change) -> Result<(), Error> {
    match change {
        Change::SaveSession {
            elapsed,
            paused,
            run,
        } => {
            save_run(pool, id, run).await?;
            focus::save(pool, id, *elapsed, *paused).await
        }
        Change::FinishSession {
            elapsed,
            points,
            run,
        } => {
            save_run(pool, id, run).await?;
            focus::finish(pool, id, *elapsed, *points).await
        }
        Change::SaveBreak { planned, ends_at } => {
            focus::save_break(pool, id, *planned, *ends_at).await
        }
        Change::EndBreak { skipped } => focus::end_break(pool, id, *skipped).await,
        _ => Ok(()),
    }
}

/// Bağlantı hatası mı? Öyleyse değişiklik beklemeye değer, değilse tekrarı anlamsızdır.
pub fn is_connection_error(error: &Error) -> bool {
    matches!(
        error,
        Error::Io(_) | Error::Tls(_) | Error::PoolTimedOut | Error::PoolClosed | Error::Protocol(_)
    ) || matches!(error, Error::Database(e) if e.code().is_some_and(|c| c.starts_with("57P") || c.starts_with("08")))
}
