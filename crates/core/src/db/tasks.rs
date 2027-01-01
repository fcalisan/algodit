//! İşler, alt işler ve ritimler.

use std::time::Duration;

use jiff::{ZonedDateTime, civil::Date};
use sqlx::{FromRow, PgPool};

use super::{Error, duration, repeats, run, secs};
use crate::{
    day::Place,
    focus::{Plan, Rhythm},
    repeat::Repeat,
    task::Draft,
};

/// Bugün listesindeki bir satır ya da board'daki bir kart.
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
    finished_on: Option<String>,
    planned_for: Option<String>,
    repeat_days: Option<i16>,
    repeat_month_day: Option<i16>,
    pub project_id: Option<i64>,
    pub project: Option<String>,
    /// Biten iş, geri alınırsa döneceği sütunu hatırlar.
    pub column_id: Option<i64>,
    pub category_id: Option<i64>,
    pub has_notes: bool,
    pub subtasks: i64,
    pub subtasks_done: i64,
}

/// Her iş listesi aynı alanları okur; yalnızca koşul ve sıra değişir.
macro_rules! select_tasks {
    ($tail:literal) => {
        concat!(
            "SELECT t.id, t.title, t.estimate_secs,
                    coalesce(s.worked_secs, 0) AS worked_secs,
                    r.name AS rhythm, r.work_secs, r.rest_secs,
                    t.completed_at IS NOT NULL AS done,
                    t.completed_at::date::text AS finished_on,
                    t.planned_for::text AS planned_for,
                    t.repeat_days, t.repeat_month_day,
                    t.project_id, p.name AS project, t.column_id, t.category_id,
                    t.body_md <> '' AS has_notes,
                    a.subtasks, a.subtasks_done
             FROM tasks t
             LEFT JOIN rhythms r ON r.id = t.rhythm_id
             LEFT JOIN projects p ON p.id = t.project_id
             LEFT JOIN LATERAL (
                 SELECT sum(elapsed_secs) AS worked_secs
                 FROM focus_sessions
                 WHERE task_id = t.id AND state = 'finished'
             ) s ON true
             CROSS JOIN LATERAL (
                 SELECT count(*) AS subtasks, count(completed_at) AS subtasks_done
                 FROM tasks
                 WHERE parent_id = t.id
             ) a ",
            $tail
        )
    };
}

impl TaskRow {
    pub fn estimate(&self) -> Option<Duration> {
        self.estimate_secs.map(duration)
    }

    /// Toplam süreden çalışılan süre düşülür. Süresiz işte boştur.
    pub fn time_left(&self) -> Option<Duration> {
        self.estimate()
            .map(|total| total.saturating_sub(self.worked()))
    }

    pub fn worked(&self) -> Duration {
        Duration::from_secs(self.worked_secs.max(0) as u64)
    }

    pub fn planned_for(&self) -> Option<Date> {
        self.planned_for.as_deref()?.parse().ok()
    }

    /// Bütün işler listesinde hangi günün altında durduğu.
    pub fn place(&self, today: Date) -> Place {
        Place::of(self.finished_on(), self.planned_for(), today)
    }

    pub fn finished_on(&self) -> Option<Date> {
        self.finished_on.as_deref()?.parse().ok()
    }

    pub fn repeat(&self) -> Option<Repeat> {
        Repeat::from_parts(self.repeat_days, self.repeat_month_day)
    }

    /// Sıradakini bu iş mi getirecek? Biten işin devamı çoktan gelmiştir.
    pub fn repeats_on(&self) -> bool {
        !self.done && self.repeat().is_some()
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

/// Board'da gösterilen biten iş sayısı; eskiler veritabanında durur.
pub const RECENT_DONE: usize = 50;
/// Bütün işler listesinde gösterilen biten iş sayısı.
pub const PAST_DONE: usize = 200;

#[derive(Clone, Debug, FromRow)]
pub struct RhythmRow {
    pub id: i64,
    pub name: String,
    pub work_secs: i32,
    pub rest_secs: i32,
}

/// Bugüne planlanan açık işler ve bugün bitenler, tek sorguda.
pub async fn today(pool: &PgPool) -> Result<Vec<TaskRow>, Error> {
    sqlx::query_as(select_tasks!(
        "WHERE t.parent_id IS NULL
           AND ((t.completed_at IS NULL AND t.planned_for <= current_date)
                OR t.completed_at >= current_date)
         ORDER BY t.completed_at IS NULL, t.completed_at, t.position, t.id"
    ))
    .fetch_all(pool)
    .await
}

/// Projeli projesiz bütün açık işler ve son bitenler, günlerine göre dizili.
pub async fn all(pool: &PgPool) -> Result<Vec<TaskRow>, Error> {
    let mut rows: Vec<TaskRow> = sqlx::query_as(select_tasks!(
        "WHERE t.parent_id IS NULL
           AND (t.completed_at IS NULL OR t.id IN (
               SELECT id FROM tasks
               WHERE parent_id IS NULL AND completed_at IS NOT NULL
               ORDER BY completed_at DESC
               LIMIT $1))
         ORDER BY t.completed_at IS NULL, t.completed_at, t.position, t.id"
    ))
    .bind(PAST_DONE as i64)
    .fetch_all(pool)
    .await?;
    let today = ZonedDateTime::now().date();
    rows.sort_by_key(|row| row.place(today));
    Ok(rows)
}

/// Projenin açık işleri ve son bitenleri.
pub async fn of_project(pool: &PgPool, project: i64) -> Result<Vec<TaskRow>, Error> {
    sqlx::query_as(select_tasks!(
        "WHERE t.project_id = $1
           AND (t.completed_at IS NULL OR t.id IN (
               SELECT id FROM tasks
               WHERE project_id = $1 AND completed_at IS NOT NULL
               ORDER BY completed_at DESC
               LIMIT $2))
         ORDER BY t.completed_at DESC NULLS FIRST, t.position, t.id"
    ))
    .bind(project)
    .bind(RECENT_DONE as i64)
    .fetch_all(pool)
    .await
}

pub async fn find(pool: &PgPool, id: i64) -> Result<Option<TaskRow>, Error> {
    sqlx::query_as(select_tasks!("WHERE t.id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

#[derive(Clone, Debug, FromRow)]
pub struct Subtask {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

pub async fn subtasks(pool: &PgPool, parent: i64) -> Result<Vec<Subtask>, Error> {
    sqlx::query_as(
        "SELECT id, title, completed_at IS NOT NULL AS done
         FROM tasks WHERE parent_id = $1 ORDER BY position, id",
    )
    .bind(parent)
    .fetch_all(pool)
    .await
}

/// Sütun verilirse iş o sütuna, verilmezse projesiz olarak bugüne eklenir.
/// Günü yazılan iş o güne, tekrar eden iş kuralının ilk gününe gider.
pub async fn add(pool: &PgPool, draft: &Draft, column: Option<i64>) -> Result<(), Error> {
    let (week, month, first) = repeats::columns(draft.repeat);
    let day = first.clone().or(draft.day.map(|day| day.to_string()));
    run!(
        pool,
        "INSERT INTO tasks (title, estimate_secs, first_estimate_secs, rhythm_id, position,
                            planned_for, column_id, project_id,
                            repeat_days, repeat_month_day, repeat_day)
         VALUES ($1, $2, $2, (SELECT id FROM rhythms WHERE name = $3),
                 (SELECT coalesce(max(position), 0) + 1 FROM tasks),
                 coalesce($8::date, CASE WHEN $4 IS NULL THEN current_date END), $4,
                 (SELECT project_id FROM board_columns WHERE id = $4),
                 $5, $6, $7::date)",
        &draft.title,
        draft.estimate.map(secs),
        &draft.rhythm,
        column,
        week,
        month,
        first,
        day,
    )
}

/// İşi `before` işinin önüne, yoksa sütunun sonuna koyar ve açık yapar.
/// Tekrar eden iş böyle açılınca da sıradaki geri gider.
pub async fn move_to(
    pool: &PgPool,
    id: i64,
    column: i64,
    before: Option<i64>,
) -> Result<(), Error> {
    const NEIGHBOURS: &str = "
        SELECT (SELECT position FROM tasks WHERE id = $3),
               (SELECT max(position) FROM tasks
                WHERE column_id = $2 AND id <> $1 AND completed_at IS NULL
                  AND ($3 IS NULL OR position < (SELECT position FROM tasks WHERE id = $3)))";
    let mut tx = pool.begin().await?;
    repeats::drop_next(&mut tx, id).await?;
    let mut position = 0.0;
    for _ in 0..2 {
        let (next, previous): (Option<f64>, Option<f64>) = sqlx::query_as(NEIGHBOURS)
            .bind(id)
            .bind(column)
            .bind(before)
            .fetch_one(&mut *tx)
            .await?;
        position = match (previous, next) {
            (Some(previous), Some(next)) => (previous + next) / 2.0,
            (None, Some(next)) => next - 1.0,
            (Some(previous), None) => previous + 1.0,
            (None, None) => 0.0,
        };
        if previous != Some(position) && next != Some(position) {
            break;
        }
        // İki işin arası tükendi: sıra korunur, aralar yeniden açılır.
        sqlx::query(
            "UPDATE tasks t SET position = o.place
             FROM (SELECT id, row_number() OVER (ORDER BY position, id) AS place FROM tasks) o
             WHERE o.id = t.id",
        )
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query(
        "UPDATE tasks t
         SET column_id = c.id, project_id = c.project_id, position = $3, completed_at = NULL
         FROM board_columns c
         WHERE t.id = $1 AND c.id = $2",
    )
    .bind(id)
    .bind(column)
    .bind(position)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// İşi projenin ilk sütununa taşır. Eski projenin alan değerleri silinir.
pub async fn set_project(pool: &PgPool, id: i64, project: Option<i64>) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE tasks
         SET project_id = $2,
             column_id = (SELECT id FROM board_columns WHERE project_id = $2
                          ORDER BY position, id LIMIT 1),
             planned_for = CASE WHEN $2 IS NULL THEN coalesce(planned_for, current_date)
                                ELSE planned_for END
         WHERE id = $1 AND project_id IS DISTINCT FROM $2",
    )
    .bind(id)
    .bind(project)
    .execute(&mut *tx)
    .await?;
    for table in [
        "DELETE FROM field_values v USING fields f
         WHERE v.task_id = $1 AND f.id = v.field_id AND f.project_id IS DISTINCT FROM $2",
        "DELETE FROM field_value_options v USING fields f
         WHERE v.task_id = $1 AND f.id = v.field_id AND f.project_id IS DISTINCT FROM $2",
    ] {
        sqlx::query(table)
            .bind(id)
            .bind(project)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await
}

/// Tekrar eden iş bitince sıradaki gelir, yeniden açılınca geri gider.
pub async fn set_done(pool: &PgPool, id: i64, done: bool) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    run!(
        &mut *tx,
        "UPDATE tasks SET completed_at = CASE WHEN $2 THEN now() END WHERE id = $1",
        id,
        done
    )?;
    if done {
        repeats::add_next(&mut tx, id).await?;
    } else {
        repeats::drop_next(&mut tx, id).await?;
    }
    tx.commit().await
}

/// Ek süreyi işin toplam süresine ekler. İlk tahmin değişmez.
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
