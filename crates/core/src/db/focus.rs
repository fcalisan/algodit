//! Odak oturumları, molalar ve günün puanı.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sqlx::{FromRow, PgPool};

use super::{Error, duration, run, secs};
use crate::{
    activity::Detail,
    report::{Report, Run, Visit},
};

/// Bundan kısa turun karnesi olmaz.
const SHORTEST_REPORT: i32 = 60;

/// Program kapanırken yarıda kalan oturum ya da mola.
#[derive(Clone, Debug)]
pub enum Unfinished {
    Session {
        id: i64,
        task_id: i64,
        planned: Duration,
        elapsed: Duration,
    },
    Break {
        session_id: i64,
        task_id: i64,
        planned: Duration,
        ends_at: SystemTime,
    },
}

pub async fn start(pool: &PgPool, task_id: i64, planned: Duration) -> Result<i64, Error> {
    sqlx::query_scalar(
        "INSERT INTO focus_sessions (task_id, planned_secs) VALUES ($1, $2) RETURNING id",
    )
    .bind(task_id)
    .bind(secs(planned))
    .fetch_one(pool)
    .await
}

/// Geçen süreyi ara ara yazar; program kapanırsa en çok bu aralık kaybolur.
pub async fn save(pool: &PgPool, id: i64, elapsed: Duration, paused: bool) -> Result<(), Error> {
    sqlx::query(
        "UPDATE focus_sessions
         SET elapsed_secs = $2, state = CASE WHEN $3 THEN 'paused' ELSE 'running' END
         WHERE id = $1 AND state <> 'finished'",
    )
    .bind(id)
    .bind(secs(elapsed))
    .bind(paused)
    .execute(pool)
    .await?;
    Ok(())
}

/// Oturumu kapatır ve puanını yazar. Kapanmış oturumun puanı değişmez.
pub async fn finish(pool: &PgPool, id: i64, elapsed: Duration, points: i32) -> Result<(), Error> {
    sqlx::query(
        "UPDATE focus_sessions
         SET elapsed_secs = $2, points = $3, state = 'finished', ended_at = now()
         WHERE id = $1 AND state <> 'finished'",
    )
    .bind(id)
    .bind(secs(elapsed))
    .bind(points)
    .execute(pool)
    .await?;
    Ok(())
}

/// Turun duraklatılmadan çalışılan parçasını yazar. Süren parça yeniden
/// gelirse satırı uzar.
pub async fn save_run(pool: &PgPool, session_id: i64, run: &Run) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO focus_runs (session_id, started_at, ended_at)
         VALUES ($1, to_timestamp($2), to_timestamp($3))
         ON CONFLICT (session_id, started_at) DO UPDATE SET ended_at = EXCLUDED.ended_at",
        session_id,
        unix_secs(run.started),
        unix_secs(run.ended)
    )
}

#[derive(FromRow)]
struct VisitRow {
    app_id: i64,
    name: String,
    project: Option<String>,
    language: Option<String>,
    site: Option<String>,
    started: f64,
    ended: f64,
}

/// Bugün biten son turun karnesi. Yeni tur başladıysa boştur.
/// Saklanmaz: programın kayıtları silinince karneden de çıkar.
pub async fn last_report(pool: &PgPool) -> Result<Option<Report>, Error> {
    let last: Option<(i64, i32, bool)> = sqlx::query_as(
        "SELECT id, elapsed_secs,
                state = 'finished' AND ended_at >= current_date AS is_over
         FROM focus_sessions ORDER BY id DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    let Some((session, elapsed, true)) = last else {
        return Ok(None);
    };
    let runs: Vec<(f64, f64)> = sqlx::query_as(
        "SELECT extract(epoch FROM started_at)::float8, extract(epoch FROM ended_at)::float8
         FROM focus_runs WHERE session_id = $1",
    )
    .bind(session)
    .fetch_all(pool)
    .await?;
    // Parçaları saklanmadan önce yapılan turun karnesi çıkarılamaz.
    if elapsed < SHORTEST_REPORT || runs.is_empty() {
        return Ok(None);
    }
    let visits: Vec<VisitRow> = sqlx::query_as(
        "SELECT s.app_id, a.name, s.project, s.language, s.site,
                extract(epoch FROM s.started_at)::float8 AS started,
                extract(epoch FROM s.ended_at)::float8 AS ended
         FROM activity_spans s JOIN tracked_apps a ON a.id = s.app_id
         WHERE EXISTS (
             SELECT FROM focus_runs r
             WHERE r.session_id = $1
               AND s.started_at < r.ended_at AND s.ended_at > r.started_at
         )",
    )
    .bind(session)
    .fetch_all(pool)
    .await?;
    let runs: Vec<Run> = runs
        .into_iter()
        .map(|(started, ended)| Run {
            started: from_unix(started),
            ended: from_unix(ended),
        })
        .collect();
    let visits = visits.into_iter().map(|row| Visit {
        app_id: row.app_id,
        name: row.name,
        detail: Detail {
            project: row.project,
            language: row.language,
            site: row.site,
        },
        started: from_unix(row.started),
        ended: from_unix(row.ended),
    });
    Ok(Some(Report::new(
        duration(elapsed),
        &runs,
        visits.collect(),
    )))
}

/// Molayı başlatır; süren mola varsa süresini günceller.
pub async fn save_break(
    pool: &PgPool,
    session_id: i64,
    planned: Duration,
    ends_at: SystemTime,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO breaks (session_id, planned_secs, ends_at)
         VALUES ($1, $2, to_timestamp($3))
         ON CONFLICT (session_id)
         DO UPDATE SET planned_secs = EXCLUDED.planned_secs, ends_at = EXCLUDED.ends_at",
    )
    .bind(session_id)
    .bind(secs(planned))
    .bind(unix_secs(ends_at))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn end_break(pool: &PgPool, session_id: i64, skipped: bool) -> Result<(), Error> {
    sqlx::query(
        "UPDATE breaks
         SET skipped = $2,
             taken_secs = greatest(0, planned_secs
                 - greatest(0, extract(epoch FROM ends_at - now())))::integer
         WHERE session_id = $1 AND taken_secs IS NULL",
    )
    .bind(session_id)
    .bind(skipped)
    .execute(pool)
    .await?;
    Ok(())
}

/// Bugünkü oturumların puanı ve tamamlanan görevlerin bonusu.
pub async fn points_today(pool: &PgPool) -> Result<i32, Error> {
    let points: i64 = sqlx::query_scalar(
        "SELECT (SELECT coalesce(sum(points), 0) FROM focus_sessions
                 WHERE started_at >= current_date)
              + (SELECT coalesce(sum(bonus), 0) FROM challenges
                 WHERE day = current_date AND completed_at IS NOT NULL)",
    )
    .fetch_one(pool)
    .await?;
    Ok(i32::try_from(points).unwrap_or(i32::MAX))
}

#[derive(FromRow)]
struct UnfinishedRow {
    id: i64,
    task_id: i64,
    planned_secs: i32,
    elapsed_secs: i32,
    break_planned_secs: Option<i32>,
    break_ends_at: Option<f64>,
}

/// Yarıda kalan oturumu ya da molayı bulur, oturumu duraklatılmış yapar.
pub async fn unfinished(pool: &PgPool) -> Result<Option<Unfinished>, Error> {
    // İşi silinmiş oturuma dönülemez: süresiyle kapatılır.
    sqlx::query(
        "UPDATE focus_sessions SET state = 'finished', ended_at = now()
         WHERE state <> 'finished' AND task_id IS NULL",
    )
    .execute(pool)
    .await?;
    sqlx::query("UPDATE focus_sessions SET state = 'paused' WHERE state = 'running'")
        .execute(pool)
        .await?;
    // Program kapalıyken biten mola tam kullanılmış sayılır.
    sqlx::query(
        "UPDATE breaks SET taken_secs = planned_secs
         WHERE taken_secs IS NULL AND ends_at <= now()",
    )
    .execute(pool)
    .await?;

    let row: Option<UnfinishedRow> = sqlx::query_as(
        "SELECT s.id, s.task_id, s.planned_secs, s.elapsed_secs,
                b.planned_secs AS break_planned_secs,
                extract(epoch FROM b.ends_at)::double precision AS break_ends_at
         FROM focus_sessions s
         LEFT JOIN breaks b ON b.session_id = s.id
         WHERE s.task_id IS NOT NULL
           AND (s.state = 'paused' OR (b.taken_secs IS NULL AND b.ends_at > now()))
         ORDER BY s.id DESC
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;

    Ok(
        row.map(|row| match (row.break_planned_secs, row.break_ends_at) {
            (Some(planned), Some(ends_at)) => Unfinished::Break {
                session_id: row.id,
                task_id: row.task_id,
                planned: duration(planned),
                ends_at: from_unix(ends_at),
            },
            _ => Unfinished::Session {
                id: row.id,
                task_id: row.task_id,
                planned: duration(row.planned_secs),
                elapsed: duration(row.elapsed_secs),
            },
        }),
    )
}

fn from_unix(secs: f64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs_f64(secs.max(0.0))
}

fn unix_secs(time: SystemTime) -> f64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}
