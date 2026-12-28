//! Veritabanı adresi.
//!
//! Öncelik: `DATABASE_URL` ortam değişkeni, sonra ayar dosyası. Dosya yoksa
//! varsayılan adresle oluşturulur; Finder'dan açılan program ortam
//! değişkenlerini göremediği için dosya gereklidir.

use std::{env, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

const DEFAULT_URL: &str = "postgres://postgres@127.0.0.1:5432/algodit";

#[derive(Serialize, Deserialize)]
struct File {
    database_url: String,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("ayar dosyası okunamadı: {0}")]
    Io(#[from] io::Error),
    #[error("ayar dosyası bozuk: {0}")]
    Parse(#[from] toml::de::Error),
}

/// `~/Library/Application Support/Algodit/config.toml`
pub fn path() -> io::Result<PathBuf> {
    let home = env::home_dir().ok_or_else(|| io::Error::other("ev klasörü bulunamadı"))?;
    Ok(home.join("Library/Application Support/Algodit/config.toml"))
}

pub fn database_url() -> Result<String, Error> {
    if let Ok(url) = env::var("DATABASE_URL")
        && !url.is_empty()
    {
        return Ok(url);
    }
    let path = path()?;
    if !path.exists() {
        let file = File {
            database_url: DEFAULT_URL.into(),
        };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let text = toml::to_string(&file).map_err(io::Error::other)?;
        fs::write(&path, text)?;
    }
    let file: File = toml::from_str(&fs::read_to_string(&path)?)?;
    Ok(file.database_url)
}
