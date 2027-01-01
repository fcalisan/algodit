//! Tema: `themes/*.json` dosyasından okunan ham renkler ve anlamlı roller.
//!
//! Ekran kodu yalnızca buradaki rolleri kullanır, ham renk yazmaz. Yeni tema
//! eklemek için JSON dosyası yazılır ve `FILES` listesine eklenir; gerekiyorsa
//! `components/` içindeki biçime bağlı parçalar (pencere çerçevesi, sekme,
//! sayaç) uyarlanır.

use std::{borrow::Cow, collections::HashMap, sync::Arc};

use algodit_core::drawing::{Ink, Palette};
use algodit_editor::EditorTheme;
use gpui_kit::{
    App, FontFeatures, FontWeight, Global, Hsla, Pixels, Rgba, SharedString, Styled,
    component::{Theme, ThemeMode},
    px,
};
use serde::Deserialize;

/// Temaların kayıtlı adı ve dosyası, Ayarlar'daki sırayla. İlki varsayılandır.
const FILES: [(&str, &str); 3] = [
    ("win95", include_str!("../../../../themes/win95.json")),
    ("mac", include_str!("../../../../themes/mac.json")),
    ("fosfor", include_str!("../../../../themes/fosfor.json")),
];
const FONTS: [&[u8]; 4] = [
    include_bytes!("../../../../assets/fonts/Arimo-Regular.ttf"),
    include_bytes!("../../../../assets/fonts/Arimo-Bold.ttf"),
    include_bytes!("../../../../assets/fonts/Arimo-Italic.ttf"),
    include_bytes!("../../../../assets/fonts/Arimo-BoldItalic.ttf"),
];

#[derive(Clone, Deserialize)]
pub struct Font {
    pub family: SharedString,
    /// Kalın yazılar: başlık, düğme, menü. Tek kalınlığı olan yazı tipinin
    /// yanına ayrı bir yazı tipi konabilir.
    pub strong: SharedString,
    /// Notlar; kalını ve eğiği olan bir yazı tipi ister.
    pub notes: SharedString,
    /// Notlardaki kod için eş aralıklı yazı tipi.
    pub mono: SharedString,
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

/// Kenarların ve başlık çubuğunun nasıl çizileceği.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Win95,
    Mac,
    Fosfor,
}

/// Renklerin görevleri.
#[derive(Clone, Copy, Deserialize)]
pub struct Roles {
    /// Yalnızca `components/` ve bu dosya bakar.
    pub style: Style,
    pub surface: Rgba,
    pub field: Rgba,
    pub ink: Rgba,
    pub ink_muted: Rgba,
    pub selection: Rgba,
    pub selection_ink: Rgba,
    pub title_from: Rgba,
    pub title_to: Rgba,
    pub title_ink: Rgba,
    /// Öne çıkan yüzey: board'da hedef sütunun başlığı.
    pub accent: Rgba,
    /// Öteki sütunların başlığı.
    pub accent_idle: Rgba,
    pub accent_ink: Rgba,
    /// Odak çerçevesi, bağlantı, seçili yazı ve sürükleme çizgisi.
    pub accent_line: Rgba,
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

impl Roles {
    fn is_dark(&self) -> bool {
        Hsla::from(self.surface).l < 0.5
    }

    /// Seçili yazının rengi. Yazının üstüne sürülür: koyu zeminde daha koyu
    /// olursa yazı okunmaz.
    fn text_selection(&self) -> Hsla {
        let opacity = if self.is_dark() { 0.25 } else { 0.35 };
        Hsla::from(self.accent_line).opacity(opacity)
    }
}

#[derive(Clone)]
pub struct Skin {
    /// Ayarlarda saklanan ad.
    pub id: &'static str,
    pub name: SharedString,
    pub font: Font,
    pub shape: Shape,
    pub roles: Roles,
    /// Kategori renkleri; adları `TAG_NAMES` ile aynı sıradadır.
    pub tags: [Rgba; TAG_NAMES.len()],
    /// Aynı renkler ve yazı tipi, tarayıcıdaki kilit sayfası için.
    pub page: serde_json::Value,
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

/// Bütün temalar ve seçili olanı.
struct Skins {
    all: Vec<Skin>,
    active: usize,
}

impl Global for Skins {}

#[derive(Deserialize)]
struct File {
    name: SharedString,
    style: String,
    font: Font,
    shape: Shape,
    palette: HashMap<String, String>,
    roles: HashMap<String, String>,
    tags: Vec<String>,
}

impl Skin {
    fn parse(id: &'static str, json: &str) -> Result<Self, serde_json::Error> {
        let file: File = serde_json::from_str(json)?;
        // Paletteki adı renge çevir; bilinmeyen ad doğrudan renk sayılır.
        let color = |name: String| {
            serde_json::Value::String(file.palette.get(&name).cloned().unwrap_or(name))
        };
        let mut roles: serde_json::Map<_, _> = file
            .roles
            .into_iter()
            .map(|(role, name)| (role, color(name)))
            .collect();
        let mut values = roles.clone();
        values.extend([
            ("font".to_owned(), file.font.family.as_ref().into()),
            ("strong".to_owned(), file.font.strong.as_ref().into()),
            ("size".to_owned(), format!("{}px", file.font.size).into()),
        ]);
        let page = serde_json::json!({ "style": file.style, "values": values });
        roles.insert("style".to_owned(), file.style.into());
        let tags: Vec<_> = file.tags.into_iter().map(color).collect();
        Ok(Self {
            id,
            name: file.name,
            font: file.font,
            shape: file.shape,
            roles: serde_json::from_value(roles.into())?,
            tags: serde_json::from_value(tags.into())?,
            page,
        })
    }

    /// Kayıtlı sıra temada yoksa son renk kullanılır.
    pub fn tag(&self, index: i16) -> Rgba {
        self.tags[usize::try_from(index).unwrap_or(0).min(self.tags.len() - 1)]
    }

    /// Not editörünün renkleri ve yazısı.
    pub fn editor(&self) -> EditorTheme {
        let roles = &self.roles;
        // Seçili resmin tutamakları da bu renktedir: Mac'in soluk seçim rengi
        // beyaz kâğıtta görünmez.
        let (active, active_text) = match roles.style {
            Style::Mac => (roles.accent_line, roles.field),
            Style::Win95 | Style::Fosfor => (roles.selection, roles.selection_ink),
        };
        EditorTheme {
            font_family: self.font.notes.clone(),
            mono_family: self.font.mono.clone(),
            font_size: px(self.font.size),
            line_height: px((self.font.size * 1.5).round()),
            background: roles.field.into(),
            text: roles.ink.into(),
            muted: roles.ink_muted.into(),
            caret: roles.ink.into(),
            selection: roles.text_selection(),
            active: active.into(),
            active_text: active_text.into(),
            link: roles.accent_line.into(),
            code_background: roles.empty.into(),
            border: roles.edge_shade.into(),
            ..EditorTheme::default()
        }
    }

    /// Şemadaki rengin bu temadaki karşılığı.
    pub fn drawing_ink(&self, ink: Ink) -> Rgba {
        // Kutunun içi, etiketinin kâğıda karışmış hâlidir; yazı üstünde okunur.
        const TINT: f32 = 0.16;
        let paper = self.roles.field;
        let tag = |tone: u8| self.tag(i16::from(tone));
        let mix = |from: f32, to: f32| from + (to - from) * TINT;
        match ink {
            Ink::Ink => self.roles.ink,
            Ink::Paper => paper,
            Ink::Tone(tone) => tag(tone),
            Ink::Tint(tone) => Rgba {
                r: mix(paper.r, tag(tone).r),
                g: mix(paper.g, tag(tone).g),
                b: mix(paper.b, tag(tone).b),
                a: 1.,
            },
        }
    }

    /// Aynı renkler, SVG'ye yazılacak biçimde.
    pub fn palette(&self) -> Palette {
        let hex = |ink| {
            let Rgba { r, g, b, .. } = self.drawing_ink(ink);
            let [r, g, b] = [r, g, b].map(|part| (part * 255.).round() as u8);
            format!("#{r:02x}{g:02x}{b:02x}")
        };
        let all = |ink: fn(u8) -> Ink| {
            (0..TAG_NAMES.len() as u8)
                .map(|tone| hex(ink(tone)))
                .collect()
        };
        Palette {
            ink: hex(Ink::Ink),
            paper: hex(Ink::Paper),
            tones: all(Ink::Tone),
            tints: all(Ink::Tint),
            // SVG'yi çizen yalnızca sistemin yazı tiplerini bulur; Arial, Arimo ile
            // aynı ölçüdedir.
            font: format!("{}, Arial, Helvetica", self.font.notes),
        }
    }

    pub fn gap(&self) -> Pixels {
        px(self.shape.gap)
    }

    pub fn pad(&self) -> Pixels {
        px(self.shape.pad)
    }
}

/// Yazı tiplerini ve temaları yükler. `gpui_kit::init` sonrasında çağrılır.
pub fn install(cx: &mut App) {
    let fonts = FONTS.map(Cow::Borrowed).to_vec();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("yazı tipi yüklenemedi: {error}");
    }
    let all = load().expect("themes/ içindeki dosyalar geçerli olmalı");
    cx.set_global(Skins { all, active: 0 });
    paint_kit(cx);
}

fn load() -> Result<Vec<Skin>, serde_json::Error> {
    FILES
        .into_iter()
        .map(|(id, json)| Skin::parse(id, json))
        .collect()
}

/// Temaların adları, Ayarlar'daki sırayla.
pub fn names(cx: &App) -> Vec<SharedString> {
    let skins = cx.global::<Skins>();
    skins.all.iter().map(|skin| skin.name.clone()).collect()
}

/// Dışa aktarılan şemanın renkleri: beyaz kâğıt, koyu yazı. Seçili temaya bakmaz.
pub fn paper_palette(cx: &App) -> Palette {
    Palette {
        font: "Helvetica Neue, Helvetica, Arial".into(),
        ..cx.global::<Skins>().all[0].palette()
    }
}

/// Sıradaki temanın kayıtlı adı.
pub fn id_at(index: usize) -> &'static str {
    FILES[index].0
}

/// Seçili temanın sırası.
pub fn active(cx: &App) -> usize {
    cx.global::<Skins>().active
}

/// Kayıtlı adı `id` olan temaya geçer ve bütün pencereleri yeniden çizer.
/// Tanınmayan ad varsayılan temadır.
pub fn apply(id: &str, cx: &mut App) {
    let next = FILES.iter().position(|(name, _)| *name == id).unwrap_or(0);
    if next != active(cx) {
        cx.global_mut::<Skins>().active = next;
        paint_kit(cx);
    }
}

/// Kit'in giriş kutusu renklerini kendi temasından alır.
fn paint_kit(cx: &mut App) {
    let skin = cx.skin().clone();
    // Aşağıda yazılmayan renkler (kaydırma çubuğu gibi) kit'in kipinden gelir.
    let mode = if skin.roles.is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    if Theme::global(cx).mode != mode {
        Theme::change(mode, None, cx);
    }
    Theme::update(cx, |kit| {
        let roles = &skin.roles;
        kit.font_family = skin.font.family.clone();
        kit.font_size = px(skin.font.size);
        kit.radius = px(skin.shape.radius);
        kit.radius_lg = px(skin.shape.radius);
        kit.background = roles.surface.into();
        kit.foreground = roles.ink.into();
        kit.muted_foreground = roles.ink_muted.into();
        kit.caret = roles.ink.into();
        kit.selection = roles.text_selection();
    });
}

/// Temanın yazısı.
pub trait Lettering: Styled + Sized {
    /// Pencerenin düz yazısı; içindeki her şey bunu devralır.
    fn plain(self, skin: &Skin) -> Self {
        let this = self
            .font_family(skin.font.family.clone())
            .text_size(px(skin.font.size));
        match skin.roles.style {
            // Geneva "fi"yi tek harfe çevirir ve i'nin noktası kaybolur:
            // "hedefi" ile "hedefı" ayırt edilmez.
            Style::Mac => this.font_features(FontFeatures(Arc::new(vec![("liga".to_owned(), 0)]))),
            Style::Win95 | Style::Fosfor => this,
        }
    }

    /// Başlık, düğme ve menü yazısı.
    fn strong(self, skin: &Skin) -> Self {
        self.font_weight(FontWeight::BOLD)
            .font_family(skin.font.strong.clone())
    }
}

impl<T: Styled> Lettering for T {}

pub trait ActiveSkin {
    fn skin(&self) -> &Skin;
}

impl ActiveSkin for App {
    fn skin(&self) -> &Skin {
        let skins = self.global::<Skins>();
        &skins.all[skins.active]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tema_dosyalari_okunur() {
        for (id, json) in FILES {
            if let Err(error) = Skin::parse(id, json) {
                panic!("themes/{id}.json okunamadı: {error}");
            }
        }
    }
}
