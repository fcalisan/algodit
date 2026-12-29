//! Günlerin hedefi ve tarlanın okunması.

use sqlx::{FromRow, PgPool};

use super::{Error, duration, run};
use crate::farm::{Farm, Plot};

/// Bugünün hedefini ayardaki hedef yapar. Gün bitince son hâli kalır.
pub async fn keep_goal(pool: &PgPool, goal: i32) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO days (day, goal) VALUES (current_date, $1)
         ON CONFLICT (day) DO UPDATE SET goal = EXCLUDED.goal WHERE days.goal <> EXCLUDED.goal",
        goal.max(1)
    )
}

#[derive(FromRow)]
struct Row {
    day: String,
    points: i32,
    goal: i32,
    focused_secs: i32,
    challenges: i64,
    challenges_done: i64,
}

/// Bütün günler. Puan `focus::points_today` ile aynı iki toplamdır.
/// Saat dilimi değişince bir oturum hedefi yazılmamış güne düşebilir;
/// o gün `goal` ile ölçülür.
pub async fn load(pool: &PgPool, goal: i32) -> Result<Farm, Error> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT day::text AS day,
                (coalesce(s.points, 0) + coalesce(c.bonus, 0))::integer AS points,
                coalesce(d.goal, $1) AS goal,
                coalesce(s.secs, 0)::integer AS focused_secs,
                coalesce(c.total, 0) AS challenges,
                coalesce(c.done, 0) AS challenges_done
         FROM days d
         FULL JOIN (
             SELECT started_at::date AS day, sum(points) AS points,
                    sum(elapsed_secs) FILTER (WHERE state = 'finished') AS secs
             FROM focus_sessions GROUP BY 1
         ) s USING (day)
         FULL JOIN (
             SELECT day, count(*) AS total, count(completed_at) AS done,
                    sum(bonus) FILTER (WHERE completed_at IS NOT NULL) AS bonus
             FROM challenges GROUP BY day
         ) c USING (day)
         ORDER BY day",
    )
    .bind(goal.max(1))
    .fetch_all(pool)
    .await?;
    let plots = rows.into_iter().filter_map(|row| {
        Some(Plot {
            day: row.day.parse().ok()?,
            points: row.points,
            goal: row.goal,
            focused: duration(row.focused_secs),
            challenges: row.challenges,
            challenges_done: row.challenges_done,
        })
    });
    Ok(Farm(plots.collect()))
}
