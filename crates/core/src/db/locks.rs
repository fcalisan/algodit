//! Kilitli siteler ve kilitli bir şeyi açmak için alınan izinler.

use std::time::Duration;

use sqlx::{FromRow, PgPool};

use super::{Error, run, secs};
use crate::lock::Target;

#[derive(Clone, Debug, FromRow)]
pub struct LockedSite {
    pub id: i64,
    pub name: String,
}

pub async fn sites(pool: &PgPool) -> Result<Vec<LockedSite>, Error> {
    sqlx::query_as("SELECT id, name FROM sites WHERE locked ORDER BY name")
        .fetch_all(pool)
        .await
}

pub async fn set_site(pool: &PgPool, name: &str, locked: bool) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO sites (name, locked) VALUES ($1, $2)
         ON CONFLICT (name) DO UPDATE SET locked = EXCLUDED.locked",
        name,
        locked
    )
}

/// Kilitli olanın neden ve ne kadar açıldığı. `planned` boşsa iş bitene kadardır.
pub async fn unlock(
    pool: &PgPool,
    target: Target,
    task: i64,
    reason: &str,
    planned: Option<Duration>,
) -> Result<(), Error> {
    let (app, site) = match target {
        Target::App(id) => (Some(id), None),
        Target::Site(id) => (None, Some(id)),
    };
    run!(
        pool,
        "INSERT INTO unlocks (app_id, site_id, task_id, reason, planned_secs)
         VALUES ($1, $2, $3, $4, $5)",
        app,
        site,
        task,
        reason,
        planned.map(secs)
    )
}
