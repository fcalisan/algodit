//! Eklentinin dosyaları ve tarayıcıların köprüyü bulduğu tarif.

use std::{
    env, fs,
    hash::{DefaultHasher, Hash as _, Hasher as _},
    io,
    path::{Path, PathBuf},
    sync::LazyLock,
};

use algodit_core::config;

use super::{HOST, ORIGIN};

const MANIFEST: &str = include_str!("../../../../../extension/manifest.json");
const FILES: [(&str, &[u8]); 6] = [
    (
        "background.js",
        include_bytes!("../../../../../extension/background.js"),
    ),
    (
        "save.js",
        include_bytes!("../../../../../extension/save.js"),
    ),
    (
        "lock.html",
        include_bytes!("../../../../../extension/lock.html"),
    ),
    (
        "lock.js",
        include_bytes!("../../../../../extension/lock.js"),
    ),
    (
        "lock.css",
        include_bytes!("../../../../../extension/lock.css"),
    ),
    (
        "icon.png",
        include_bytes!("../../../../../extension/icon.png"),
    ),
];

/// `Application Support` içindeki veri klasörleri. Köprünün tarifi bunların
/// içindeki `NativeMessagingHosts` klasöründe aranır.
const BROWSERS: [&str; 5] = [
    "Google/Chrome",
    "BraveSoftware/Brave-Browser",
    "Arc/User Data",
    "Dia/User Data",
    "com.operasoftware.OperaAir",
];

/// Dosyaların özeti: değişince eklenti kendini yeniler.
pub static BUILD: LazyLock<String> = LazyLock::new(|| {
    let mut hasher = DefaultHasher::new();
    (MANIFEST, FILES).hash(&mut hasher);
    format!("{:016x}", hasher.finish())
});

/// Tarayıcıya yüklenecek klasör.
pub fn folder() -> io::Result<PathBuf> {
    Ok(config::path()?.with_file_name("eklenti"))
}

/// Eklentiyi, köprüyü ve bu Mac'teki tarayıcıların tariflerini yazar; eklentinin
/// klasörünü döndürür.
pub fn install() -> io::Result<PathBuf> {
    let folder = folder()?;
    write_files(&folder)?;
    let bridge = copy_bridge()?;
    for browser in browsers()?.filter(|browser| browser.is_dir()) {
        write_recipe(&recipe(&browser), &bridge)?;
    }
    Ok(folder)
}

/// Eklenti kuruluysa dosyalarını ve köprüyü bu sürümünkilerle değiştirir.
pub fn update() -> io::Result<()> {
    let folder = folder()?;
    if folder.is_dir() {
        write_files(&folder)?;
        copy_bridge()?;
    }
    Ok(())
}

/// Köprü programın kopyasıdır. Program Masaüstü'nde ya da İndirilenler'deyse
/// tarayıcı onu klasör izni olmadan açamaz, köprü beklemede kalır.
fn copy_bridge() -> io::Result<PathBuf> {
    let bridge = config::path()?.with_file_name("kopru");
    let new = bridge.with_extension("yeni");
    fs::copy(env::current_exe()?, &new)?;
    // Çalışan köprüler eski dosyayla sürer.
    fs::rename(&new, &bridge)?;
    Ok(bridge)
}

fn browsers() -> io::Result<impl Iterator<Item = PathBuf>> {
    let home = env::home_dir().ok_or_else(|| io::Error::other("ev klasörü bulunamadı"))?;
    let support = home.join("Library/Application Support");
    Ok(BROWSERS
        .into_iter()
        .map(move |browser| support.join(browser)))
}

fn recipe(browser: &Path) -> PathBuf {
    browser.join(format!("NativeMessagingHosts/{HOST}.json"))
}

fn write_files(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    for (name, content) in FILES {
        fs::write(folder.join(name), content)?;
    }
    // Sürüm en son yazılır: eklenti yarım kalmış dosyaları yeni sanmasın.
    fs::write(
        folder.join("manifest.json"),
        MANIFEST.replace("\"BUILD\"", &format!("\"{}\"", *BUILD)),
    )
}

fn write_recipe(path: &Path, bridge: &Path) -> io::Result<()> {
    let recipe = serde_json::json!({
        "name": HOST,
        "description": "Algodit ile tarayıcı eklentisi arasındaki köprü",
        "path": bridge,
        "type": "stdio",
        "allowed_origins": [ORIGIN],
    });
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, format!("{recipe:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surum_yeri_dosyada_durur() {
        assert_eq!(MANIFEST.matches("\"BUILD\"").count(), 1);
    }
}
