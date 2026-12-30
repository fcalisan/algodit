//! Müzik bağlantısı: YouTube, YouTube Music ve SoundCloud adresleri.
//!
//! Oynatıcının sayfasına yalnızca burada ayrılan parçalar yazılır. Hepsi harf,
//! rakam, `-` ve `_`'dir; adresten sayfaya kod geçemez.

use serde::{Deserialize, Serialize};

use crate::site;

/// Ses listesine eklenen bağlantı.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Link {
    /// İlk çalışta parçanın adı yazılır, o zamana kadar boştur.
    pub name: String,
    /// `Track::url`'ün verdiği adres; seçimde kimlik olarak da kullanılır.
    pub url: String,
}

impl Link {
    pub fn track(&self) -> Option<Track> {
        read(&self.url).ok()
    }

    pub fn shown_name(&self) -> &str {
        match self.name.as_str() {
            "" => self.track().map_or("Bağlantı", |track| track.kind()),
            name => name,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Track {
    Video {
        id: String,
        list: Option<String>,
    },
    Playlist(String),
    /// SoundCloud'daki yol: `forss/flickermood`, `forss/sets/soulhack`.
    SoundCloud(String),
}

impl Track {
    /// Her zaman aynı biçimde yazılan adres.
    pub fn url(&self) -> String {
        match self {
            Self::Video { id, list: None } => format!("https://www.youtube.com/watch?v={id}"),
            Self::Video {
                id,
                list: Some(list),
            } => format!("https://www.youtube.com/watch?v={id}&list={list}"),
            Self::Playlist(list) => format!("https://www.youtube.com/playlist?list={list}"),
            Self::SoundCloud(path) => format!("https://soundcloud.com/{path}"),
        }
    }

    /// Bağlantı bu sitenin mi? Site kilidi buna bakar.
    pub fn is_on(&self, site: &str) -> bool {
        let homes: &[&str] = match self {
            Self::Video { .. } | Self::Playlist(_) => &["youtube.com", "youtu.be"],
            Self::SoundCloud(_) => &["soundcloud.com"],
        };
        let is_home = |home: &&str| {
            let rest = site.strip_suffix(*home);
            rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
        };
        homes.iter().any(is_home)
    }

    pub fn is_list(&self) -> bool {
        match self {
            Self::Video { list, .. } => list.is_some(),
            Self::Playlist(_) => true,
            Self::SoundCloud(path) => path.contains("/sets/"),
        }
    }

    fn kind(&self) -> &'static str {
        match (self, self.is_list()) {
            (Self::SoundCloud(_), false) => "SoundCloud",
            (Self::SoundCloud(_), true) => "SoundCloud listesi",
            (_, false) => "YouTube",
            (_, true) => "YouTube listesi",
        }
    }
}

const UNKNOWN: &str = "YouTube, YouTube Music ya da SoundCloud adresi yapıştır.";
const SHORT: &str = "Kısa adres çalmaz. Tarayıcıda açıp oradaki tam adresi yapıştır.";
const PRIVATE: &str = "Bu liste yalnızca senin hesabında açılır. Herkese açık bir liste seç.";

/// Yapıştırılan adresin ne olduğu; anlaşılmazsa kullanıcıya söylenecek neden.
pub fn read(text: &str) -> Result<Track, &'static str> {
    let text = text.trim();
    let url = match text.contains("://") {
        true => text.to_owned(),
        false => format!("https://{text}"),
    };
    let host = site::read(&url).ok_or(UNKNOWN)?;
    let rest = url.split_once("://").map_or("", |(_, rest)| rest);
    let rest = rest.split('#').next().unwrap_or_default();
    let (address, query) = rest.split_once('?').unwrap_or((rest, ""));
    let path: Vec<&str> = address
        .split('/')
        .skip(1)
        .filter(|part| !part.is_empty())
        .collect();
    match host.as_str() {
        "youtube.com" | "m.youtube.com" | "music.youtube.com" => youtube(&path, query),
        "youtu.be" => video(path.first().copied(), query),
        "soundcloud.com" | "m.soundcloud.com" => soundcloud(&path),
        "on.soundcloud.com" => Err(SHORT),
        _ => Err(UNKNOWN),
    }
}

fn youtube(path: &[&str], query: &str) -> Result<Track, &'static str> {
    match path {
        ["watch"] => video(value(query, "v"), query),
        ["shorts" | "live" | "embed", id] => video(Some(id), query),
        ["playlist"] => {
            let list = value(query, "list").ok_or(UNKNOWN)?;
            if is_private(list) {
                return Err(PRIVATE);
            }
            let list = Some(list).filter(|list| is_list_id(list)).ok_or(UNKNOWN)?;
            Ok(Track::Playlist(list.to_owned()))
        }
        _ => Err(UNKNOWN),
    }
}

fn video(id: Option<&str>, query: &str) -> Result<Track, &'static str> {
    let id = id.filter(|id| id.len() == 11 && is_plain(id));
    // Hesaba özel listedeki video tek başına çalar.
    let list = value(query, "list").filter(|list| is_list_id(list) && !is_private(list));
    Ok(Track::Video {
        id: id.ok_or(UNKNOWN)?.to_owned(),
        list: list.map(str::to_owned),
    })
}

fn soundcloud(path: &[&str]) -> Result<Track, &'static str> {
    // Kişinin kendi sayfası çalınacak bir parça değildir.
    let is_track = (2..=4).contains(&path.len()) && path.iter().all(|part| is_plain(part));
    match is_track && path != ["you", "library"] {
        true => Ok(Track::SoundCloud(path.join("/"))),
        false => Err(UNKNOWN),
    }
}

fn value<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
    pairs.find(|(name, _)| *name == key).map(|(_, value)| value)
}

/// Sonra izle, beğenilenler ve geçmiş.
fn is_private(list: &str) -> bool {
    matches!(list, "WL" | "LL" | "LM" | "HL")
}

fn is_list_id(list: &str) -> bool {
    (2..=64).contains(&list.len()) && is_plain(list)
}

fn is_plain(text: &str) -> bool {
    let is_char = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    !text.is_empty() && text.chars().all(is_char)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Result<String, &'static str> {
        read(text).map(|track| track.url())
    }

    #[test]
    fn adres_tek_bicime_cevrilir() {
        const VIDEO: &str = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";
        for text in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            " youtube.com/watch?app=desktop&v=dQw4w9WgXcQ&t=42s#bolum ",
            "https://m.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://music.youtube.com/watch?v=dQw4w9WgXcQ&si=abc",
            "https://youtu.be/dQw4w9WgXcQ?si=abc",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/live/dQw4w9WgXcQ?feature=share",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
            // Hesaba özel liste düşer, video kalır.
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=WL&index=3",
        ] {
            assert_eq!(url(text).as_deref(), Ok(VIDEO), "{text}");
        }
        for (text, wanted) in [
            (
                "https://youtu.be/dQw4w9WgXcQ?list=PLabc_-1",
                "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PLabc_-1",
            ),
            (
                "https://music.youtube.com/playlist?list=OLAK5uy_abc&si=x",
                "https://www.youtube.com/playlist?list=OLAK5uy_abc",
            ),
            (
                "https://m.soundcloud.com/forss/flickermood?utm_source=x",
                "https://soundcloud.com/forss/flickermood",
            ),
            (
                "soundcloud.com/forss/sets/soulhack/",
                "https://soundcloud.com/forss/sets/soulhack",
            ),
        ] {
            assert_eq!(url(text).as_deref(), Ok(wanted), "{text}");
            // Saklanan adres yeniden okunabilir.
            assert_eq!(url(wanted).as_deref(), Ok(wanted));
        }
    }

    #[test]
    fn calinamayan_adres_nedenini_soyler() {
        for text in [
            "",
            "merhaba",
            "https://vimeo.com/123456",
            "https://youtube.com.kotu.site/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com/@LofiGirl",
            "https://www.youtube.com/watch?v=kisa",
            "https://soundcloud.com/forss",
            "https://soundcloud.com/you/library",
            "file:///tmp/watch?v=dQw4w9WgXcQ",
        ] {
            assert_eq!(read(text), Err(UNKNOWN), "{text}");
        }
        assert_eq!(read("https://on.soundcloud.com/abc123"), Err(SHORT));
        assert_eq!(
            read("https://www.youtube.com/playlist?list=LL"),
            Err(PRIVATE)
        );
    }

    #[test]
    fn adresten_sayfaya_kod_gecmez() {
        for text in [
            "https://www.youtube.com/watch?v=');alert(1)",
            "https://www.youtube.com/watch?v=dQw4w9WgXc'",
            "https://www.youtube.com/playlist?list=PL'};alert(1)//",
            "https://soundcloud.com/forss/\"><script>",
            "https://soundcloud.com/forss/a%22b",
        ] {
            assert!(read(text).is_err(), "{text}");
        }
        // Bozuk liste düşer, video kalır.
        let track = read("https://youtu.be/dQw4w9WgXcQ?list=PL'x").unwrap();
        assert!(!track.is_list());
    }

    #[test]
    fn baglanti_kendi_sitesini_bilir() {
        let video = read("https://music.youtube.com/watch?v=dQw4w9WgXcQ").unwrap();
        let sound = read("https://soundcloud.com/forss/flickermood").unwrap();
        for site in ["youtube.com", "music.youtube.com", "youtu.be"] {
            assert!(video.is_on(site) && !sound.is_on(site), "{site}");
        }
        assert!(sound.is_on("soundcloud.com") && !video.is_on("soundcloud.com"));
        assert!(!video.is_on("notyoutube.com") && !video.is_on("com"));
    }

    #[test]
    fn adi_olmayan_baglanti_turuyle_gorunur() {
        let named = |name: &str, url: &str| Link {
            name: name.to_owned(),
            url: url.to_owned(),
        };
        let list = "https://soundcloud.com/forss/sets/soulhack";
        assert_eq!(named("", list).shown_name(), "SoundCloud listesi");
        assert_eq!(named("Soulhack", list).shown_name(), "Soulhack");
        assert_eq!(named("", "bozuk").shown_name(), "Bağlantı");
    }
}
