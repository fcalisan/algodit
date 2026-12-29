//! Takip edilen ve kilitlenen programlar, aralıkları ve alınan izinler.

use std::time::Duration;

use jiff::{ZonedDateTime, civil::Date};
use sqlx::{FromRow, PgPool};

use super::{Error, run, secs};
use crate::activity::Span;

#[derive(Clone, Debug, FromRow)]
pub struct TrackedApp {
    pub id: i64,
    pub bundle_id: String,
    pub name: String,
    /// Kapalıysa süresi sayılmaz, eski süreleri durur.
    pub enabled: bool,
    /// Odak sürerken açılmaz.
    pub locked: bool,
}

/// Bir programda geçen toplam süre.
#[derive(Clone, Debug, PartialEq)]
pub struct AppTime {
    pub app_id: i64,
    pub name: String,
    pub spent: Duration,
    /// Uzundan kısaya.
    pub parts: Vec<Part>,
}

/// Programın tek ayrıntısında geçen süre. Ayrıntı okunamadıysa üçü de boştur.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub project: Option<String>,
    pub language: Option<String>,
    pub site: Option<String>,
    pub spent: Duration,
}

#[derive(FromRow)]
struct Row {
    app_id: i64,
    name: String,
    project: Option<String>,
    language: Option<String>,
    site: Option<String>,
    secs: f64,
}

pub async fn apps(pool: &PgPool) -> Result<Vec<TrackedApp>, Error> {
    sqlx::query_as("SELECT id, bundle_id, name, enabled, locked FROM tracked_apps ORDER BY id")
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

/// Süresi sayılmayan program yalnızca kilitlenir, takibi başlamaz.
pub async fn set_locked(
    pool: &PgPool,
    bundle_id: &str,
    name: &str,
    locked: bool,
) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO tracked_apps (bundle_id, name, enabled, locked) VALUES ($1, $2, false, $3)
         ON CONFLICT (bundle_id) DO UPDATE SET name = EXCLUDED.name, locked = EXCLUDED.locked",
        bundle_id,
        name,
        locked
    )
}

/// Kilitli programın neden ve ne kadar açıldığı. `planned` boşsa iş bitene kadardır.
pub async fn unlock(
    pool: &PgPool,
    app: i64,
    task: i64,
    reason: &str,
    planned: Option<Duration>,
) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO unlocks (app_id, task_id, reason, planned_secs) VALUES ($1, $2, $3, $4)",
        app,
        task,
        reason,
        planned.map(secs)
    )
}

/// Aralığın son hâlini yazar. Aynı aralık yeniden gelirse satırı değişir.
pub async fn save(pool: &PgPool, span: &Span) -> Result<(), Error> {
    run!(
        pool,
        "INSERT INTO activity_spans (app_id, started_at, ended_at, project, language, site)
         VALUES ($1, to_timestamp($2), to_timestamp($3), $4, $5, $6)
         ON CONFLICT (app_id, started_at) DO UPDATE SET ended_at = EXCLUDED.ended_at",
        span.app,
        unix_secs(&span.started),
        unix_secs(&span.ended),
        &span.detail.project,
        &span.detail.language,
        &span.detail.site
    )
}

/// Programın bütün sürelerini siler. Takip de kilit de kapalıysa adı ve izinleri de silinir.
pub async fn delete(pool: &PgPool, app: i64) -> Result<(), Error> {
    run!(pool, "DELETE FROM activity_spans WHERE app_id = $1", app)?;
    run!(
        pool,
        "DELETE FROM tracked_apps WHERE id = $1 AND NOT enabled AND NOT locked",
        app
    )
}

/// `from` gününden `to` gününe kadar geçen süreler, ikisi de dahil.
/// Uzundan kısaya sıralıdır.
pub async fn times(pool: &PgPool, from: Date, to: Date) -> Result<Vec<AppTime>, Error> {
    // Aralıklar gece yarısını aşmadığı için başlangıca bakmak yeter.
    let rows = sqlx::query_as(
        "SELECT s.app_id, a.name, s.project, s.language, s.site,
                extract(epoch FROM sum(s.ended_at - s.started_at))::float8 AS secs
         FROM activity_spans s JOIN tracked_apps a ON a.id = s.app_id
         WHERE s.started_at >= $1::date AND s.started_at < $2::date + 1
         GROUP BY s.app_id, a.name, s.project, s.language, s.site
         HAVING sum(s.ended_at - s.started_at) > interval '0'
         ORDER BY secs DESC, a.name, s.project, s.language, s.site",
    )
    .bind(from.to_string())
    .bind(to.to_string())
    .fetch_all(pool)
    .await?;
    Ok(by_app(rows))
}

/// Uzundan kısaya gelen satırları program program toplar.
fn by_app(rows: Vec<Row>) -> Vec<AppTime> {
    let mut apps: Vec<AppTime> = Vec::new();
    for row in rows {
        let part = Part {
            project: row.project,
            language: row.language,
            site: row.site,
            spent: Duration::try_from_secs_f64(row.secs).unwrap_or_default(),
        };
        match apps.iter_mut().find(|app| app.app_id == row.app_id) {
            Some(app) => {
                app.spent += part.spent;
                app.parts.push(part);
            }
            None => apps.push(AppTime {
                app_id: row.app_id,
                name: row.name,
                spent: part.spent,
                parts: vec![part],
            }),
        }
    }
    apps.sort_by(|a, b| b.spent.cmp(&a.spent).then_with(|| a.name.cmp(&b.name)));
    apps
}

fn unix_secs(time: &ZonedDateTime) -> f64 {
    time.timestamp().as_duration().as_secs_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ayrintilar_programda_toplanir() {
        let row = |app_id: i64, project: Option<&str>, secs: f64| Row {
            app_id,
            name: format!("Program {app_id}"),
            project: project.map(String::from),
            language: None,
            site: None,
            secs,
        };
        let apps = by_app(vec![
            row(2, None, 50.),
            row(1, Some("algodit"), 40.),
            row(1, None, 30.),
        ]);
        // Tek ayrıntısı daha kısa olsa da toplamı uzun olan program başta gelir.
        let totals: Vec<_> = apps
            .iter()
            .map(|app| (app.app_id, app.spent.as_secs(), app.parts.len()))
            .collect();
        assert_eq!(totals, [(1, 70, 2), (2, 50, 1)]);
        assert_eq!(apps[0].parts[0].project.as_deref(), Some("algodit"));
    }
}
