//! Tarayıcı eklentisi. Tarayıcı Algodit'i köprü olarak çalıştırır (`bridge`),
//! köprü de açık olan Algodit'in soketine bağlanır (`server`). Eklentinin
//! dosyalarını ve tarayıcıların köprüyü bulduğu tarifi `setup` yazar.

pub mod bridge;
pub mod server;
pub mod setup;

use std::{io, path::PathBuf};

use algodit_core::config;
use base64::{Engine as _, prelude::BASE64_STANDARD};
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};

/// `extension/background.js` içindekiyle aynı.
const HOST: &str = "com.algoriel.algodit";
/// `extension/manifest.json` içindeki anahtarın verdiği kimlik.
const ORIGIN: &str = "chrome-extension://dggbpfppapkadgpnghmehhmlolphegkb/";

/// Eklentiden ve köprüden gelen. Adres günlüğe düşmesin diye `Debug` yazılmaz.
#[derive(Deserialize)]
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
    /// Kaydedilen sayfa.
    Page {
        url: String,
        title: String,
    },
    /// Eklenecek görsel ve bulunduğu sayfa. Kendisi parçalarla gelir.
    Image {
        id: u64,
        url: String,
        title: String,
    },
    Part {
        id: u64,
        #[serde(deserialize_with = "read_base64")]
        data: Vec<u8>,
        last: bool,
    },
    /// Görsel alınamadı.
    Lost {
        id: u64,
        problem: String,
    },
}

fn read_base64<'de, D: Deserializer<'de>>(text: D) -> Result<Vec<u8>, D::Error> {
    let text = String::deserialize(text)?;
    BASE64_STANDARD.decode(text).map_err(D::Error::custom)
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
    /// Sayfa ya da görsel kaydedildi; sorun varsa kaydedilemedi.
    Kept { problem: Option<&'a str> },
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
