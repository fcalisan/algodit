//! İşler ve ritimler.

use std::time::Duration;

use sqlx::{FromRow, PgPool};

use super::{Error, duration, secs};
use crate::{
    focus::{Plan, Rhythm},
    task::Draft,
};

/// Bugün listesindeki bir satır.
#[derive(Clone, Debug, FromRow)]
pub struct TaskRow {
    pub id: i64,
    pub title: String,
    estimate_secs: Option<i32>,
    worked_secs: i64,
    pub rhythm: Option<String>,
    work_secs: Option<i32>,
    rest_secs: Option<i32>,
    pub done: bool,
}

impl TaskRow {
    pub fn estimate(&self) -> Option<Duration> {
        self.estimate_secs.map(duration)
    }

    /// Toplam süreden çalışılan süre düşülür. Süresiz işte boştur.
    pub fn time_left(&self) -> Option<Duration> {
        let worked = Duration::from_secs(self.worked_secs.max(0) as u64);
        self.estimate().map(|total| total.saturating_sub(worked))
    }

    pub fn plan(&self, rest_ratio: f64) -> Plan {
        let rhythm = self
            .work_secs
            .zip(self.rest_secs)
            .map(|(work, rest)| Rhythm {
                work: duration(work),
                rest: duration(rest),
            });
        Plan::new(self.time_left(), rhythm, rest_ratio)
    }
}

#[derive(Clone, Debug, FromRow)]
pub struct RhythmRow {
    pub id: i64,
    pub name: String,
    pub work_secs: i32,
    pub rest_secs: i32,
}

/// Bugüne planlanan açık işler ve bugün bitenler, tek sorguda.
pub async fn today(pool: &PgPool) -> Result<Vec<TaskRow>, Error> {
    sqlx::query_as(
        "SELECT t.id, t.title, t.estimate_secs,
                coalesce(s.worked_secs, 0) AS worked_secs,
                r.name AS rhythm, r.work_secs, r.rest_secs,
                t.completed_at IS NOT NULL AS done
         FROM tasks t
         LEFT JOIN rhythms r ON r.id = t.rhythm_id
         LEFT JOIN LATERAL (
             SELECT sum(elapsed_secs) AS worked_secs
             FROM focus_sessions
             WHERE task_id = t.id AND state = 'finished'
         ) s ON true
         WHERE (t.completed_at IS NULL AND t.planned_for <= current_date)
            OR t.completed_at >= current_date
         ORDER BY t.completed_at IS NULL, t.completed_at, t.position, t.id",
    )
    .fetch_all(pool)
    .await
}

pub async fn add(pool: &PgPool, draft: &Draft) -> Result<i64, Error> {
    sqlx::query_scalar(
        "INSERT INTO tasks (title, estimate_secs, rhythm_id, planned_for, position)
         VALUES ($1, $2, (SELECT id FROM rhythms WHERE name = $3), current_date,
                 (SELECT coalesce(max(position), 0) + 1 FROM tasks))
         RETURNING id",
    )
    .bind(&draft.title)
    .bind(draft.estimate.map(secs))
    .bind(&draft.rhythm)
    .fetch_one(pool)
    .await
}

pub async fn set_done(pool: &PgPool, id: i64, done: bool) -> Result<(), Error> {
    sqlx::query("UPDATE tasks SET completed_at = CASE WHEN $2 THEN now() END WHERE id = $1")
        .bind(id)
        .bind(done)
        .execute(pool)
        .await?;
    Ok(())
}

/// Ek süreyi işin toplam süresine ekler.
pub async fn extend(pool: &PgPool, id: i64, extra: Duration) -> Result<(), Error> {
    sqlx::query("UPDATE tasks SET estimate_secs = estimate_secs + $2 WHERE id = $1")
        .bind(id)
        .bind(secs(extra))
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete(pool: &PgPool, id: i64) -> Result<(), Error> {
    sqlx::query("DELETE FROM tasks WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn rhythms(pool: &PgPool) -> Result<Vec<RhythmRow>, Error> {
    sqlx::query_as(
        "SELECT id, name, work_secs, rest_secs FROM rhythms ORDER BY work_secs, rest_secs",
    )
    .fetch_all(pool)
    .await
}

/// Ritmin adı süresinden gelir: 50 ve 10 dakika için "50-10".
pub async fn add_rhythm(pool: &PgPool, work_min: i32, rest_min: i32) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO rhythms (name, work_secs, rest_secs) VALUES ($1, $2 * 60, $3 * 60)
         ON CONFLICT (name) DO NOTHING",
    )
    .bind(format!("{work_min}-{rest_min}"))
    .bind(work_min)
    .bind(rest_min)
    .execute(pool)
    .await?;
    Ok(())
}

/// Ritmi kullanan işler kesintisiz olur.
pub async fn delete_rhythm(pool: &PgPool, id: i64) -> Result<(), Error> {
    sqlx::query("DELETE FROM rhythms WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
