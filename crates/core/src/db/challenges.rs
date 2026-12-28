//! Günün görevlerinin kurulması, denetlenmesi ve okunması.

use sqlx::{FromRow, PgConnection, PgPool};

use super::{Error, run};
use crate::{
    challenge::{self, Challenge, Day, Kind},
    settings::Settings,
};

/// Bugünün bir görevi.
#[derive(Clone, Debug)]
pub struct DayChallenge {
    id: i64,
    pub challenge: Challenge,
    pub done: bool,
}

/// Günün ilk okumasında üç görevi yazar, sonrakilerde aynılarını okur.
/// Koşulu dolan görev tamamlanır ve bir daha geri alınmaz.
pub async fn today(pool: &PgPool, settings: &Settings) -> Result<Vec<DayChallenge>, Error> {
    // Tek transaction: gece yarısında bile bütün sorgular aynı günü görür.
    let mut tx = pool.begin().await?;
    let day = day_so_far(&mut tx).await?;
    let mut rows = read(&mut tx).await?;
    if rows.is_empty() {
        for challenge in challenge::pick(&day, settings) {
            run!(
                &mut *tx,
                "INSERT INTO challenges (kind, target, bonus) VALUES ($1, $2, $3)",
                challenge.kind.code(),
                challenge.target,
                challenge.bonus,
            )?;
        }
        rows = read(&mut tx).await?;
    }
    for row in &mut rows {
        if !row.done && row.challenge.is_met(&day) {
            run!(
                &mut *tx,
                "UPDATE challenges SET completed_at = now() WHERE id = $1",
                row.id
            )?;
            row.done = true;
        }
    }
    tx.commit().await?;
    Ok(rows)
}

async fn day_so_far(connection: &mut PgConnection) -> Result<Day, Error> {
    sqlx::query_as(
        "SELECT extract(hour FROM localtimestamp)::integer AS hour, t.*, s.*
         FROM (
             SELECT count(*) FILTER (WHERE completed_at IS NULL
                                       AND planned_for < current_date) > 0 AS has_overdue,
                    count(*) FILTER (WHERE completed_at >= current_date) AS finished,
                    count(*) FILTER (WHERE completed_at >= current_date
                                       AND completed_at < current_date + time '12:00')
                        AS finished_by_noon,
                    count(*) FILTER (WHERE completed_at >= current_date
                                       AND planned_for < current_date) AS finished_overdue
             FROM tasks
             WHERE parent_id IS NULL
         ) t,
         (
             SELECT coalesce(sum(elapsed_secs), 0) AS focused_secs,
                    coalesce(max(elapsed_secs) FILTER (WHERE elapsed_secs = planned_secs), 0)::bigint
                        AS longest_round_secs
             FROM focus_sessions
             WHERE started_at >= current_date AND state = 'finished'
         ) s",
    )
    .fetch_one(connection)
    .await
}

#[derive(FromRow)]
struct Row {
    id: i64,
    kind: String,
    target: i32,
    bonus: i32,
    done: bool,
}

async fn read(connection: &mut PgConnection) -> Result<Vec<DayChallenge>, Error> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT id, kind, target, bonus, completed_at IS NOT NULL AS done
         FROM challenges WHERE day = current_date ORDER BY id",
    )
    .fetch_all(connection)
    .await?;
    let known = rows.into_iter().filter_map(|row| {
        Some(DayChallenge {
            id: row.id,
            challenge: Challenge {
                kind: Kind::from_code(&row.kind)?,
                target: row.target,
                bonus: row.bonus,
            },
            done: row.done,
        })
    });
    Ok(known.collect())
}
