//! Tema: `themes/*.json` dosyasından okunan ham renkler ve anlamlı roller.
//!
//! Ekran kodu yalnızca buradaki rolleri kullanır, ham renk yazmaz. Yeni tema
//! eklemek için önce JSON dosyası yazılır, sonra `components/` içindeki
//! biçime bağlı parçalar (pencere çerçevesi, sekme, sayaç) uyarlanır.

use std::{borrow::Cow, collections::HashMap};

use gpui_kit::{App, Global, Hsla, Pixels, Rgba, SharedString, component::Theme, px};
use serde::Deserialize;

const WIN95: &str = include_str!("../../../../themes/win95.json");
const FONTS: [&[u8]; 2] = [
    include_bytes!("../../../../assets/fonts/Arimo-Regular.ttf"),
    include_bytes!("../../../../assets/fonts/Arimo-Bold.ttf"),
];

#[derive(Clone, Deserialize)]
pub struct Font {
    pub family: SharedString,
    pub size: f32,
    pub size_small: f32,
    pub size_title: f32,
}

#[derive(Clone, Copy, Deserialize)]
pub struct Shape {
    pub radius: f32,
    pub gap: f32,
    pub pad: f32,
    /// Liste satırının yüksekliği.
    pub row: f32,
    /// Düğme ve giriş kutusunun yüksekliği.
    pub control: f32,
}

/// Renklerin görevleri.
#[derive(Clone, Copy, Deserialize)]
pub struct Roles {
    pub surface: Rgba,
    pub field: Rgba,
    pub ink: Rgba,
    pub ink_muted: Rgba,
    pub selection: Rgba,
    pub selection_ink: Rgba,
    pub title_from: Rgba,
    pub title_to: Rgba,
    pub title_ink: Rgba,
    pub edge_light: Rgba,
    pub edge_soft: Rgba,
    pub edge_shade: Rgba,
    pub edge_dark: Rgba,
    /// Çalışılan süre ve dolu taneler.
    pub focus: Rgba,
    pub focus_light: Rgba,
    pub focus_edge: Rgba,
    /// Mola.
    pub rest: Rgba,
    pub growth: Rgba,
    pub growth_light: Rgba,
    /// Boş taneler.
    pub empty: Rgba,
    pub empty_edge: Rgba,
    /// Açılmış dakika karesi.
    pub opened: Rgba,
    pub display: Rgba,
    pub display_dim: Rgba,
    pub display_ground: Rgba,
    pub danger: Rgba,
}

#[derive(Clone)]
pub struct Skin {
    pub font: Font,
    pub shape: Shape,
    pub roles: Roles,
    /// Kategori renkleri; adları `TAG_NAMES` ile aynı sıradadır.
    pub tags: [Rgba; TAG_NAMES.len()],
}

/// Etiket renklerinin ekran okuyucudaki adları.
pub const TAG_NAMES: [&str; 8] = [
    "Kırmızı",
    "Turuncu",
    "Sarı",
    "Yeşil",
    "Turkuaz",
    "Mavi",
    "Mor",
    "Gri",
];

impl Global for Skin {}

#[derive(Deserialize)]
struct File {
    font: Font,
    shape: Shape,
    palette: HashMap<String, String>,
    roles: HashMap<String, String>,
    tags: Vec<String>,
}

impl Skin {
    fn parse(json: &str) -> Result<Self, serde_json::Error> {
        let file: File = serde_json::from_str(json)?;
        // Paletteki adı renge çevir; bilinmeyen ad doğrudan renk sayılır.
        let color = |name: String| {
            serde_json::Value::String(file.palette.get(&name).cloned().unwrap_or(name))
        };
        let roles: serde_json::Map<_, _> = file
            .roles
            .into_iter()
            .map(|(role, name)| (role, color(name)))
            .collect();
        let tags: Vec<_> = file.tags.into_iter().map(color).collect();
        Ok(Self {
            font: file.font,
            shape: file.shape,
            roles: serde_json::from_value(roles.into())?,
            tags: serde_json::from_value(tags.into())?,
        })
    }

    /// Kayıtlı sıra temada yoksa son renk kullanılır.
    pub fn tag(&self, index: i16) -> Rgba {
        self.tags[usize::try_from(index).unwrap_or(0).min(self.tags.len() - 1)]
    }

    pub fn gap(&self) -> Pixels {
        px(self.shape.gap)
    }

    pub fn pad(&self) -> Pixels {
        px(self.shape.pad)
    }
}

/// Yazı tiplerini ve temayı yükler. `gpui_kit::init` sonrasında çağrılır.
pub fn install(cx: &mut App) {
    let fonts = FONTS.map(Cow::Borrowed).to_vec();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("yazı tipi yüklenemedi: {error}");
    }
    let skin = Skin::parse(WIN95).expect("themes/win95.json geçerli olmalı");

    // Kit'in giriş kutusu renklerini kendi temasından alır.
    let kit = Theme::global_mut(cx);
    let roles = &skin.roles;
    kit.font_family = skin.font.family.clone();
    kit.font_size = px(skin.font.size);
    kit.radius = px(skin.shape.radius);
    kit.radius_lg = px(skin.shape.radius);
    kit.background = roles.surface.into();
    kit.foreground = roles.ink.into();
    kit.muted_foreground = roles.ink_muted.into();
    kit.caret = roles.ink.into();
    kit.selection = Hsla::from(roles.title_to).opacity(0.35);

    cx.set_global(skin);
}

pub trait ActiveSkin {
    fn skin(&self) -> &Skin;
}

impl ActiveSkin for App {
    fn skin(&self) -> &Skin {
        self.global::<Skin>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tema_dosyasi_okunur() {
        assert!(Skin::parse(WIN95).is_ok());
    }
}
