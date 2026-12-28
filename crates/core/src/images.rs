//! Notlardaki resimlerin dosyaları.
//!
//! Resim, içeriğinin özetiyle adlandırılıp ayar dosyasının yanındaki `resimler`
//! klasörüne yazılır; notta yalnızca adresi durur: `resim:<özet>.png`. Dosya
//! silinmez: geri alma ya da başka bir not onu kullanıyor olabilir.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU32, Ordering},
};

use sha2::{Digest, Sha256};

use crate::config;

const SCHEME: &str = "resim:";
const LARGEST: u64 = 50 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Resim kaydedilemedi: {0}")]
    Io(#[from] io::Error),
    #[error("Resim 50 MB'den büyük.")]
    TooLarge,
    #[error("Bu dosya resim olarak açılamadı.")]
    NotImage,
}

/// Resim dosyasını kopyalar ve adresini verir.
pub fn store_file(path: &Path) -> Result<String, Error> {
    if fs::metadata(path)?.len() > LARGEST {
        return Err(Error::TooLarge);
    }
    store(&fs::read(path)?)
}

/// Resmi yazar ve adresini verir. Aynı resim ikinci kez yazılmaz.
pub fn store(bytes: &[u8]) -> Result<String, Error> {
    if bytes.len() as u64 > LARGEST {
        return Err(Error::TooLarge);
    }
    let Some(kind) = kind(bytes) else {
        let converted = convert(bytes)?;
        let kind = kind(&converted).ok_or(Error::NotImage)?;
        return write(&converted, kind);
    };
    write(bytes, kind)
}

/// Adresin gösterdiği dosya. Klasörün dışını gösteren adres geçersizdir.
pub fn path(src: &str) -> Option<PathBuf> {
    let name = src.strip_prefix(SCHEME)?;
    let (stem, kind) = name.split_once('.')?;
    let plain = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric());
    if !plain(stem) || !plain(kind) {
        return None;
    }
    Some(folder().ok()?.join(name))
}

/// Bütün resimleri `to` klasörüne kopyalar. Yazılması sürenler alınmaz.
pub(crate) fn copy_all(to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let folder = folder()?;
    if !folder.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() && path.extension().is_none_or(|kind| kind != "yarim") {
            fs::copy(&path, to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn folder() -> io::Result<PathBuf> {
    Ok(config::path()?.with_file_name("resimler"))
}

fn write(bytes: &[u8], kind: &str) -> Result<String, Error> {
    let hash: String = Sha256::digest(bytes)
        .iter()
        .take(12)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let name = format!("{hash}.{kind}");
    let folder = folder()?;
    let path = folder.join(&name);
    if !path.exists() {
        fs::create_dir_all(&folder)?;
        // Yarım kalan yazma, resmin adıyla durmasın.
        let part = folder.join(format!("{name}.{}.yarim", unique()));
        fs::write(&part, bytes)?;
        fs::rename(&part, &path)?;
    }
    Ok(format!("{SCHEME}{name}"))
}

/// Olduğu gibi saklanan türler, dosyanın ilk baytlarından.
fn kind(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xff, 0xd8, 0xff, ..] => Some("jpg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some("webp"),
        _ => None,
    }
}

/// iPhone fotoğrafı (HEIC), TIFF gibi türleri macOS'un kendi aracıyla çevirir.
fn convert(bytes: &[u8]) -> Result<Vec<u8>, Error> {
    // HEIC dosyasında `ftyp` dördüncü bayttan başlar. Fotoğraf PNG olarak çok büyür.
    let format = if bytes.get(4..8) == Some(b"ftyp") {
        "jpeg"
    } else {
        "png"
    };
    let input = env::temp_dir().join(format!("algodit-{}", unique()));
    let output = input.with_extension(format);
    fs::write(&input, bytes)?;
    let result = Command::new("/usr/bin/sips")
        .args(["-s", "format", format])
        .arg(&input)
        .arg("--out")
        .arg(&output)
        .output();
    let converted = fs::read(&output);
    fs::remove_file(&input).ok();
    fs::remove_file(&output).ok();
    result?;
    converted.map_err(|_| Error::NotImage)
}

fn unique() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let next = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("{}-{next}", std::process::id())
}

#[cfg(test)]
mod tests {
    use super::{kind, path};

    #[test]
    fn adres_klasorden_cikamaz() {
        let file = path("resim:0a1b2c.png").unwrap();
        assert!(file.ends_with("Algodit/resimler/0a1b2c.png"));
        for src in [
            "resim:../config.toml",
            "resim:a/b.png",
            "resim:a..png",
            "resim:.png",
            "resim:a",
            "/etc/hosts",
            "https://a.com/b.png",
        ] {
            assert_eq!(path(src), None, "{src}");
        }
    }

    #[test]
    fn tur_ilk_baytlardan_anlasilir() {
        assert_eq!(kind(b"\x89PNG\r\n\x1a\n"), Some("png"));
        assert_eq!(kind(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(kind(b"RIFF\0\0\0\0WAVEfmt "), None);
        assert_eq!(kind(b""), None);
    }
}
