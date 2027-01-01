//! Notlardaki şemalar.

use sqlx::{PgPool, types::Json};

use super::{Error, run};
use crate::drawing::Drawing;

/// Satırı olmayan şema, hiç çizilmemiş olandır ve listede gelmez.
pub async fn load(pool: &PgPool, ids: &[i64]) -> Result<Vec<(i64, Drawing)>, Error> {
    let rows: Vec<(i64, Json<Drawing>)> =
        sqlx::query_as("SELECT id, body FROM drawings WHERE id = ANY($1)")
            .bind(ids)
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, Json(drawing))| (id, drawing))
        .collect())
}

pub async fn save(pool: &PgPool, id: i64, drawing: &Drawing) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO drawings (id, body) VALUES ($1, $2)
         ON CONFLICT (id) DO UPDATE SET body = EXCLUDED.body, updated_at = now()",
        id,
        Json(drawing)
    )
}
