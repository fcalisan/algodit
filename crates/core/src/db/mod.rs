//! PostgreSQL bağlantısı ve sorgular.

pub mod activity;
pub mod board;
pub mod challenges;
pub mod drawings;
pub mod farm;
pub mod fields;
pub mod focus;
pub mod ideas;
pub mod locks;
pub mod projects;
pub mod recorder;
pub mod repeats;
pub mod search;
pub mod settings;
pub mod stats;
pub mod tasks;
pub mod vault;

use std::{str::FromStr, time::Duration};

use sqlx::{
    AssertSqlSafe, ConnectOptions, Connection, PgConnection, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

pub use sqlx::{Error, PgPool as Pool};

const NO_SUCH_DATABASE: &str = "3D000";

/// Bağlanır; veritabanı yoksa oluşturur, tabloları günceller.
pub async fn connect(url: &str) -> Result<PgPool, Error> {
    let options = PgConnectOptions::from_str(url)?;
    match options.clone().connect().await {
        Ok(connection) => connection.close().await?,
        Err(Error::Database(error)) if error.code().as_deref() == Some(NO_SUCH_DATABASE) => {
            create_database(&options).await?;
        }
        Err(error) => return Err(error),
    }

    let pool = PgPoolOptions::new()
        .max_connections(4)
        .acquire_timeout(Duration::from_secs(5))
        .after_connect(|connection, _| Box::pin(use_local_time(connection)))
        .connect_with(options)
        .await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

/// "Bugün" bilgisayarın saat dilimine göre hesaplanır. `sqlx` her bağlantıyı
/// UTC ile açar ve bağlantı seçeneklerindeki dilimi ezer; o yüzden burada ayarlanır.
async fn use_local_time(connection: &mut PgConnection) -> Result<(), Error> {
    match jiff::tz::TimeZone::system().iana_name() {
        Some(zone) => run!(connection, "SELECT set_config('timezone', $1, false)", zone),
        None => Ok(()),
    }
}

async fn create_database(options: &PgConnectOptions) -> Result<(), Error> {
    let name = options.get_database().unwrap_or("algodit");
    let quoted = name.replace('"', "\"\"");
    let mut admin = options.clone().database("postgres").connect().await?;
    sqlx::query(AssertSqlSafe(format!("CREATE DATABASE \"{quoted}\"")))
        .execute(&mut admin)
        .await?;
    admin.close().await
}

/// Sonucu okunmayan tek sorgu.
macro_rules! run {
    ($pool:expr, $sql:expr $(, $value:expr)* $(,)?) => {
        sqlx::query($sql)$(.bind($value))*.execute($pool).await.map(drop)
    };
}
pub(crate) use run;

fn secs(duration: Duration) -> i32 {
    i32::try_from(duration.as_secs()).unwrap_or(i32::MAX)
}

fn duration(secs: i32) -> Duration {
    Duration::from_secs(u64::try_from(secs).unwrap_or(0))
}
