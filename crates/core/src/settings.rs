//! Kullanıcı ayarları. Veritabanında anahtar-değer olarak durur.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Kesintisiz işte mola, çalışılan sürenin yüzde kaçı.
    pub rest_percent: u32,
    pub daily_goal: i32,
    pub points_per_minute: f64,
    /// Temanın kayıtlı adı. Tanınmayan ad varsayılan temadır.
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            rest_percent: 25,
            daily_goal: 100,
            points_per_minute: 1.0,
            theme: "win95".to_owned(),
        }
    }
}

impl Settings {
    pub fn rest_ratio(&self) -> f64 {
        f64::from(self.rest_percent) / 100.0
    }
}
