//! Tarayıcıdan kaydedilen sayfa: fikrin başlığı ve notundaki bağlantı.

use crate::site;

const LONGEST_TITLE: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub title: String,
    /// Site adıyla yazılmış bağlantı, Markdown olarak.
    pub note: String,
    /// `note` içinde adresin yazılışı; sayfa daha önce kaydedildi mi, bununla bulunur.
    pub link: String,
}

/// Web adresi olmayan sayfa için `None` döner.
pub fn read(url: &str, title: &str) -> Option<Page> {
    let url = url.trim();
    let site = site::read(url)?;
    let link = format!("]({})", escape(url));
    Some(Page {
        title: read_title(url, title),
        note: format!("[{site}{link}"),
        link,
    })
}

/// Başlık tek satıra iner; boşsa adres başlık olur.
fn read_title(url: &str, title: &str) -> String {
    let is_space = |c: char| c.is_whitespace() || c.is_control();
    let words = title.split(is_space).filter(|word| !word.is_empty());
    let title = words.collect::<Vec<_>>().join(" ");
    let title = if title.is_empty() {
        let address = url.split_once("://").map_or(url, |(_, rest)| rest);
        let address = address.strip_prefix("www.").unwrap_or(address);
        address.trim_end_matches('/').to_owned()
    } else {
        title
    };
    match title.char_indices().nth(LONGEST_TITLE) {
        Some((end, _)) => format!("{}…", title[..end].trim_end()),
        None => title,
    }
}

/// Bağlantıyı erken kapatan ya da bölen harfler. Not yeniden yazılınca adres
/// aynı kalsın diye dengeli parantez de çevrilir.
fn escape(url: &str) -> String {
    let mut escaped = String::with_capacity(url.len());
    for c in url.chars() {
        match c {
            '(' | ')' | '<' | '>' | '\\' | '"' => escaped += &format!("%{:02X}", c as u32),
            c if c.is_whitespace() || c.is_control() => {}
            c => escaped.push(c),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sayfa_basligi_ve_baglantisiyla_okunur() {
        let page = read("https://www.github.com/a?b=1#c", " Depo\n · GitHub ").unwrap();
        assert_eq!(page.title, "Depo · GitHub");
        assert_eq!(page.note, "[github.com](https://www.github.com/a?b=1#c)");
        assert!(page.note.ends_with(&page.link));
    }

    #[test]
    fn basliksiz_sayfanin_basligi_adresidir() {
        let title = |url| read(url, " ").unwrap().title;
        assert_eq!(
            title("https://www.youtube.com/watch?v=1"),
            "youtube.com/watch?v=1"
        );
        assert_eq!(title("https://docs.rs/"), "docs.rs");
    }

    #[test]
    fn parantezli_adres_baglantiyi_bozmaz() {
        let page = read("https://tr.wikipedia.org/wiki/Rust_(dil)", "Rust").unwrap();
        assert_eq!(page.link, "](https://tr.wikipedia.org/wiki/Rust_%28dil%29)");
    }

    #[test]
    fn uzun_baslik_harfin_ortasindan_kesilmez() {
        let page = read("https://a.com", &"ş".repeat(300)).unwrap();
        assert_eq!(page.title.chars().count(), LONGEST_TITLE + 1);
    }

    #[test]
    fn web_adresi_olmayan_sayfa_kaydedilmez() {
        for url in ["chrome://newtab/", "file:///a.pdf", "about:blank", ""] {
            assert_eq!(read(url, "Sayfa"), None, "{url}");
        }
    }
}
