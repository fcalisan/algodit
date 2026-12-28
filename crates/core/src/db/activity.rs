//! Takip edilen programlar ve aralıkları.

use std::time::Duration;

use jiff::ZonedDateTime;
use sqlx::{FromRow, PgPool};

use super::{Error, run};
use crate::activity::Span;

#[derive(Clone, Debug, FromRow)]
pub struct TrackedApp {
    pub id: i64,
    pub bundle_id: String,
    pub name: String,
    /// Kapalıysa süresi sayılmaz, eski süreleri durur.
    pub enabled: bool,
}

/// Bir programda geçen toplam süre.
#[derive(Clone, Debug, FromRow)]
pub struct AppTime {
    pub app_id: i64,
    pub name: String,
    secs: f64,
}

impl AppTime {
    pub fn spent(&self) -> Duration {
        Duration::try_from_secs_f64(self.secs).unwrap_or_default()
    }
}

pub async fn apps(pool: &PgPool) -> Result<Vec<TrackedApp>, Error> {
    sqlx::query_as("SELECT id, bundle_id, name, enabled FROM tracked_apps ORDER BY id")
        .fetch_all(pool)
        .await
}

pub async fn set_tracked(
    pool: &PgPool,
    bundle_id: &str,
    name: &str,
    enabled: bool,
) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO tracked_apps (bundle_id, name, enabled) VALUES ($1, $2, $3)
         ON CONFLICT (bundle_id) DO UPDATE SET name = EXCLUDED.name, enabled = EXCLUDED.enabled",
        bundle_id,
        name,
        enabled
    )
}

/// Aralığın son hâlini yazar. Aynı aralık yeniden gelirse satırı değişir.
pub async fn save(pool: &PgPool, span: &Span) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO activity_spans (app_id, started_at, ended_at)
         VALUES ($1, to_timestamp($2), to_timestamp($3))
         ON CONFLICT (app_id, started_at) DO UPDATE SET ended_at = EXCLUDED.ended_at",
        span.app,
        unix_secs(&span.started),
        unix_secs(&span.ended)
    )
}

/// Bugünün süreleri, uzundan kısaya.
pub async fn today(pool: &PgPool) -> Result<Vec<AppTime>, Error> {
    sqlx::query_as(
        "SELECT a.id AS app_id, a.name,
                extract(epoch FROM sum(s.ended_at - s.started_at))::float8 AS secs
         FROM activity_spans s JOIN tracked_apps a ON a.id = s.app_id
         WHERE s.started_at >= current_date
         GROUP BY a.id
         HAVING sum(s.ended_at - s.started_at) > interval '0'
         ORDER BY secs DESC, a.name",
    )
    .fetch_all(pool)
    .await
}

fn unix_secs(time: &ZonedDateTime) -> f64 {
    time.timestamp().as_duration().as_secs_f64()
}
