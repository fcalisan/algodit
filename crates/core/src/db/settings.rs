//! Ayarların okunup yazılması. Her alan ayrı bir satırdır.

use sqlx::{PgPool, types::Json};

use super::Error;
use crate::settings::Settings;

pub async fn load(pool: &PgPool) -> Result<Settings, Error> {
    let Json(settings) = sqlx::query_scalar(
        "SELECT coalesce(jsonb_object_agg(key, value), '{}'::jsonb) FROM settings",
    )
    .fetch_one(pool)
    .await?;
    Ok(settings)
}

pub async fn save(pool: &PgPool, settings: &Settings) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO settings (key, value) SELECT key, value FROM jsonb_each($1)
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
    )
    .bind(Json(settings))
    .execute(pool)
    .await?;
    Ok(())
}
