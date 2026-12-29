//! Tekrar eden işin devamı: biten işin yerine sıradaki günün işi gelir.

use jiff::{ZonedDateTime, civil::Date};
use sqlx::{PgConnection, PgPool};

use super::{Error, run};
use crate::repeat::{Repeat, fresh_note};

/// Yeni işin tekrar sütunları: haftanın günleri, ayın günü ve ilk gün.
pub(super) fn columns(repeat: Option<Repeat>) -> (Option<i16>, Option<i16>, Option<String>) {
    let Some(repeat) = repeat else {
        return (None, None, None);
    };
    let (week, month) = repeat.parts();
    let first = repeat.first(ZonedDateTime::now().date());
    (week, month, Some(first.to_string()))
}

/// Günü olan iş gününde kalır, sıradaki o günden sonra gelir.
pub async fn set(pool: &PgPool, task: i64, repeat: Option<Repeat>) -> Result<(), Error> {
    let (week, month, first) = columns(repeat);
    run!(
        pool,
        "UPDATE tasks
         SET repeat_days = $2, repeat_month_day = $3,
             planned_for = coalesce(planned_for, $4::date),
             repeat_day = CASE WHEN $4::date IS NOT NULL
                               THEN coalesce(planned_for, $4::date) END
         WHERE id = $1 AND parent_id IS NULL",
        task,
        week,
        month,
        first,
    )
}

/// Biten işin devamını kurar. Tekrar etmeyen ya da devamı duran işte bir şey yapmaz.
pub(super) async fn add_next(connection: &mut PgConnection, task: i64) -> Result<(), Error> {
    let row: Option<(Option<i16>, Option<i16>, String, String)> = sqlx::query_as(
        "SELECT repeat_days, repeat_month_day,
                greatest(repeat_day, current_date)::text, body_md
         FROM tasks WHERE id = $1 AND repeat_day IS NOT NULL",
    )
    .bind(task)
    .fetch_optional(&mut *connection)
    .await?;
    let Some((week, month, last, note)) = row else {
        return Ok(());
    };
    let (Some(repeat), Ok(last)) = (Repeat::from_parts(week, month), last.parse::<Date>()) else {
        return Ok(());
    };
    // Sırası da aynı kalır: her günkü işlerin düzeni bozulmaz.
    let next: Option<i64> = sqlx::query_scalar(
        "INSERT INTO tasks (title, body_md, estimate_secs, first_estimate_secs, rhythm_id,
                            category_id, project_id, column_id, position,
                            planned_for, repeat_day, repeat_days, repeat_month_day, repeat_of)
         SELECT title, $3, first_estimate_secs, first_estimate_secs, rhythm_id,
                category_id, project_id,
                (SELECT id FROM board_columns c WHERE c.project_id = t.project_id
                 ORDER BY c.position, c.id LIMIT 1),
                position, $2::date, $2::date, repeat_days, repeat_month_day, id
         FROM tasks t WHERE id = $1
         ON CONFLICT (repeat_of) DO NOTHING
         RETURNING id",
    )
    .bind(task)
    .bind(repeat.next(last).to_string())
    .bind(fresh_note(&note))
    .fetch_optional(&mut *connection)
    .await?;
    let Some(next) = next else {
        return Ok(());
    };
    for copy in [
        "INSERT INTO tasks (title, position, parent_id)
         SELECT title, position, $2 FROM tasks WHERE parent_id = $1 ORDER BY id",
        "INSERT INTO field_values
                (task_id, field_id, text_value, number_value, date_value, flag_value)
         SELECT $2, field_id, text_value, number_value, date_value, flag_value
         FROM field_values WHERE task_id = $1",
        "INSERT INTO field_value_options (task_id, field_id, option_id)
         SELECT $2, field_id, option_id FROM field_value_options WHERE task_id = $1",
    ] {
        run!(&mut *connection, copy, task, next)?;
    }
    Ok(())
}

/// Yeniden açılan işin devamını siler. Üstünde çalışılmış, bitmiş ya da
/// yazısı değiştirilmiş devam kalır: yazılan kaybolmaz.
pub(super) async fn drop_next(connection: &mut PgConnection, task: i64) -> Result<(), Error> {
    let untouched: Option<(i64, String, String)> = sqlx::query_as(
        "SELECT n.id, n.body_md, t.body_md
         FROM tasks t JOIN tasks n ON n.repeat_of = t.id
         WHERE t.id = $1 AND n.completed_at IS NULL AND n.title = t.title
           AND NOT EXISTS (SELECT FROM focus_sessions WHERE task_id = n.id)
           AND NOT EXISTS (SELECT FROM idea_links WHERE task_id = n.id)
           AND NOT EXISTS (SELECT FROM tasks
                           WHERE parent_id = n.id AND completed_at IS NOT NULL)
           AND ARRAY(SELECT title FROM tasks WHERE parent_id = n.id ORDER BY position, id)
             = ARRAY(SELECT title FROM tasks WHERE parent_id = t.id ORDER BY position, id)",
    )
    .bind(task)
    .fetch_optional(&mut *connection)
    .await?;
    match untouched {
        Some((next, note, old)) if note == fresh_note(&old) => {
            run!(&mut *connection, "DELETE FROM tasks WHERE id = $1", next)
        }
        _ => Ok(()),
    }
}
