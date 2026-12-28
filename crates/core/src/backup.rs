//! Yedek: veritabanının dökümü ve resimlerin kopyası, tek klasörde.
//!
//! Kasanın kayıtları veritabanında şifreli durduğu için yedekte de şifrelidir.

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use jiff::ZonedDateTime;
use percent_encoding::percent_decode_str;
use sqlx::{ConnectOptions as _, postgres::PgConnectOptions};

use crate::{config, db, images};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("pg_dump bulunamadı: {0}. PostgreSQL Docker'daysa README'deki komutu kullan.")]
    NoTool(PathBuf),
    #[error("{0}")]
    Dump(String),
    #[error(transparent)]
    Database(#[from] db::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// Yedeği alır ve klasörünü verir. Yarıda kalan yedek, yedek adıyla durmaz.
pub async fn take(pool: &db::Pool) -> Result<PathBuf, Error> {
    let tool = find_tool(pool).await?;
    let folder = config::path()?.with_file_name("yedekler");
    let done = folder.join(
        ZonedDateTime::now()
            .strftime("%Y-%m-%d_%H-%M-%S")
            .to_string(),
    );
    if done.exists() {
        // Çift tıklama: bu saniyenin yedeği alındı.
        return Ok(done);
    }
    let part = folder.join("yarim");
    if part.exists() {
        fs::remove_dir_all(&part)?;
    }
    fs::create_dir_all(&part)?;
    let result = fill(&part, &tool, &pool.connect_options())
        .and_then(|()| fs::rename(&part, &done).map_err(Error::from));
    if result.is_err() {
        fs::remove_dir_all(&part).ok();
    }
    result.map(|()| done)
}

/// Sunucunun kendi `pg_dump`'ı: eski sürüm yeni sunucuyu yedekleyemez.
async fn find_tool(pool: &db::Pool) -> Result<PathBuf, Error> {
    let folder: String = sqlx::query_scalar("SELECT setting FROM pg_config WHERE name = 'BINDIR'")
        .fetch_one(pool)
        .await?;
    let tool = Path::new(&folder).join("pg_dump");
    if tool.is_file() {
        Ok(tool)
    } else {
        Err(Error::NoTool(tool))
    }
}

/// Önce veritabanı, sonra resimler: resim nottan önce yazıldığı ve silinmediği
/// için dökümdeki her notun resmi kopyada da olur.
fn fill(folder: &Path, tool: &Path, options: &PgConnectOptions) -> Result<(), Error> {
    dump(&folder.join("algodit.dump"), tool, options)?;
    images::copy_all(&folder.join("resimler"))?;
    Ok(())
}

fn dump(file: &Path, tool: &Path, options: &PgConnectOptions) -> Result<(), Error> {
    let mut command = Command::new(tool);
    command
        .args(["--format=custom", "--no-password", "--file"])
        .arg(file)
        .args(["--port", &options.get_port().to_string()])
        .args(["--username", options.get_username()])
        .arg("--host");
    match options.get_socket() {
        Some(socket) => command.arg(socket),
        None => command.arg(options.get_host()),
    };
    if let Some(database) = options.get_database() {
        command.args(["--dbname", database]);
    }
    // Komut satırını başka programlar da görür; parola oraya yazılmaz.
    if let Some(password) = options.to_url_lossy().password() {
        let password = percent_decode_str(password).decode_utf8_lossy();
        command.env("PGPASSWORD", password.as_ref());
    }
    let output = command.stdin(Stdio::null()).output()?;
    if output.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(Error::Dump(if reason.is_empty() {
        format!("pg_dump yarıda kaldı ({})", output.status)
    } else {
        reason
    }))
}
