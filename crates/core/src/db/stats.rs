//! İstatistiğin okunması.

use jiff::civil::Date;
use sqlx::{FromRow, PgPool};

use super::{Error, duration};
use crate::stats::{Finished, Focused, Source, Stats};

#[derive(FromRow)]
struct FocusRow {
    day: String,
    is_deleted: bool,
    project_id: Option<i64>,
    project: Option<String>,
    secs: i32,
}

#[derive(FromRow)]
struct TaskRow {
    title: String,
    day: String,
    estimate_secs: i32,
    worked_secs: i32,
}

/// Bütün günler. Süre ve gün `farm::load` ile aynı kurala uyar: biten turlar,
/// başladıkları günde. Alt işin projesi üstündeki işindir.
pub async fn load(pool: &PgPool) -> Result<Stats, Error> {
    let focused: Vec<FocusRow> = sqlx::query_as(
        "SELECT s.started_at::date::text AS day, t.id IS NULL AS is_deleted,
                p.id AS project_id, p.name AS project,
                sum(s.elapsed_secs)::integer AS secs
         FROM focus_sessions s
         LEFT JOIN tasks t ON t.id = s.task_id
         LEFT JOIN tasks parent ON parent.id = t.parent_id
         LEFT JOIN projects p ON p.id = coalesce(t.project_id, parent.project_id)
         WHERE s.state = 'finished'
         GROUP BY s.started_at::date, t.id IS NULL, p.id, p.name
         HAVING sum(s.elapsed_secs) > 0
         ORDER BY s.started_at::date",
    )
    .fetch_all(pool)
    .await?;
    let finished: Vec<TaskRow> = sqlx::query_as(
        "SELECT t.title, t.completed_at::date::text AS day,
                t.first_estimate_secs AS estimate_secs,
                coalesce(sum(s.elapsed_secs), 0)::integer AS worked_secs
         FROM tasks t
         LEFT JOIN focus_sessions s ON s.task_id = t.id AND s.state = 'finished'
         WHERE t.completed_at IS NOT NULL AND t.first_estimate_secs IS NOT NULL
         GROUP BY t.id
         ORDER BY t.completed_at DESC, t.id DESC",
    )
    .fetch_all(pool)
    .await?;
    let day = |text: &str| text.parse::<Date>().ok();
    let focused = focused.into_iter().filter_map(|row| {
        let source = match (row.project_id, row.project) {
            (Some(id), Some(name)) => Source::Project { id, name },
            _ if row.is_deleted => Source::Deleted,
            _ => Source::NoProject,
        };
        Some(Focused {
            day: day(&row.day)?,
            source,
            spent: duration(row.secs),
        })
    });
    let finished = finished.into_iter().filter_map(|row| {
        Some(Finished {
            day: day(&row.day)?,
            title: row.title,
            estimate: duration(row.estimate_secs),
            worked: duration(row.worked_secs),
        })
    });
    Ok(Stats {
        focused: focused.collect(),
        finished: finished.collect(),
    })
}
