//! Tarayıcı eklentisi. Tarayıcı Algodit'i köprü olarak çalıştırır (`bridge`),
//! köprü de açık olan Algodit'in soketine bağlanır (`server`). Eklentinin
//! dosyalarını ve tarayıcıların köprüyü bulduğu tarifi `setup` yazar.

pub mod bridge;
pub mod server;
pub mod setup;

use std::{io, path::PathBuf};

use algodit_core::config;
use serde::{Deserialize, Serialize};

/// `extension/background.js` içindekiyle aynı.
const HOST: &str = "com.algoriel.algodit";
/// `extension/manifest.json` içindeki anahtarın verdiği kimlik.
const ORIGIN: &str = "chrome-extension://dggbpfppapkadgpnghmehhmlolphegkb/";

/// Eklentiden ve köprüden gelen.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Said {
    /// Köprüyü çalıştıran tarayıcının süreci.
    Browser {
        pid: i32,
    },
    Hello {
        build: String,
    },
    /// Kilit sayfasında yazılanlar.
    Unlock {
        id: u64,
        site: String,
        reason: String,
        length: String,
    },
}

/// Eklentiye giden.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Tell<'a> {
    /// Şu anda kapalı olan siteler ve kilit sayfasının görünüşü.
    State {
        sites: &'a [&'a str],
        theme: Option<&'a serde_json::Value>,
    },
    /// İzin isteğinin yanıtı. Sorun yoksa izin verilmiştir.
    Answer {
        id: u64,
        problem: Option<&'static str>,
        /// İmlecin gideceği kutu.
        field: Option<&'static str>,
    },
    /// Eklentinin dosyaları değişti.
    Reload,
}

impl Tell<'_> {
    pub fn line(&self) -> String {
        serde_json::to_string(self).expect("mesaj yazılabilir")
    }
}

fn socket() -> io::Result<PathBuf> {
    Ok(config::path()?.with_file_name("tarayici.sock"))
}
