//! Kullanıcı ayarları. Veritabanında anahtar-değer olarak durur.

use serde::{Deserialize, Serialize};

use crate::link::Link;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Kesintisiz işte mola, çalışılan sürenin yüzde kaçı.
    pub rest_percent: u32,
    pub daily_goal: i32,
    pub points_per_minute: f64,
    /// Temanın kayıtlı adı. Tanınmayan ad varsayılan temadır.
    pub theme: String,
    pub windows: WindowSizes,
    pub sound: SoundChoice,
}

/// Odak sesi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundChoice {
    /// Sesin kayıtlı adı ya da bağlantının adresi. Boşsa ya da tanınmıyorsa ses
    /// kapalıdır.
    pub id: String,
    /// Yüzde olarak.
    pub volume: u32,
    /// Eklenen müzik bağlantıları, eklenme sırasıyla.
    pub links: Vec<Link>,
}

impl Default for SoundChoice {
    fn default() -> Self {
        Self {
            id: String::new(),
            volume: 70,
            links: Vec::new(),
        }
    }
}

/// İş, fikir, proje ve şema pencerelerinin son eni ve boyu. Boyutu hiç
/// değiştirilmediyse boştur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowSizes {
    pub task: Option<[f32; 2]>,
    pub idea: Option<[f32; 2]>,
    pub project: Option<[f32; 2]>,
    pub drawing: Option<[f32; 2]>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            rest_percent: 25,
            daily_goal: 100,
            points_per_minute: 1.0,
            theme: "win95".to_owned(),
            windows: WindowSizes::default(),
            sound: SoundChoice::default(),
        }
    }
}

impl Settings {
    pub fn rest_ratio(&self) -> f64 {
        f64::from(self.rest_percent) / 100.0
    }
}
