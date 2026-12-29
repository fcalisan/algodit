//! Adresten site adı. Adresin gerisi saklanmaz.

/// Açık sekmesi okunabilen tarayıcı mı? Yalnızca gizli penceresini bildirenler
/// okunur; ötekilerin süresi sayılır, sitesi yazılmaz.
pub fn is_browser(bundle_id: &str) -> bool {
    matches!(bundle_id, "com.google.Chrome" | "com.brave.Browser")
}

/// `https://www.github.com/a/b?c` için `github.com`. Yerel dosyanın, boş
/// sekmenin ve tarayıcının kendi sayfalarının sitesi yoktur.
pub fn read(url: &str) -> Option<String> {
    let (scheme, rest) = url.trim().split_once("://")?;
    if !["http", "https"].contains(&scheme.to_ascii_lowercase().as_str()) {
        return None;
    }
    let host = rest.split(['/', '?', '#', '\\']).next()?;
    // `kullanıcı:parola@site` içindeki parola hiçbir yere geçmesin.
    let host = host.rsplit('@').next()?;
    let host = match host.strip_prefix('[') {
        // `[::1]:3000`
        Some(address) => address.split(']').next()?,
        None => host.split(':').next()?,
    };
    let host = host.trim_end_matches('.').to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    (!host.is_empty()).then(|| host.to_string())
}

/// Kutuya yazılan site: `youtube.com` ya da yapıştırılan adresi. Site adına
/// benzemeyen yazı için `None` döner.
pub fn typed(text: &str) -> Option<String> {
    let text = text.trim();
    let site = match text.contains("://") {
        true => read(text)?,
        false => read(&format!("https://{text}"))?,
    };
    let is_name = |part: &str| !part.is_empty() && part.chars().all(is_name_char);
    let is_site = site == "localhost" || site.contains('.');
    (is_site && site.split('.').all(is_name)).then_some(site)
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_adresten_ayrilir() {
        for (url, site) in [
            ("https://github.com/a/b?c=d#e", "github.com"),
            ("https://www.Example.com", "example.com"),
            ("http://localhost:3000/gizli", "localhost"),
            ("https://docs.rs?q=a/b", "docs.rs"),
            ("https://ad:parola@site.com:8443/x", "site.com"),
            ("http://[::1]:8080/", "::1"),
            ("https://www.com/", "com"),
            ("https://site.com./", "site.com"),
        ] {
            assert_eq!(read(url).as_deref(), Some(site), "{url}");
        }
    }

    #[test]
    fn yazilan_site_ada_cevrilir() {
        for (text, site) in [
            ("youtube.com", "youtube.com"),
            (" WWW.YouTube.com ", "youtube.com"),
            ("https://www.youtube.com/watch?v=1", "youtube.com"),
            ("music.youtube.com/playlist", "music.youtube.com"),
            ("müzik.com", "müzik.com"),
            ("localhost:3000", "localhost"),
        ] {
            assert_eq!(typed(text).as_deref(), Some(site), "{text}");
        }
        for text in [
            "",
            "youtube",
            "you tube.com",
            "youtube..com",
            ".com",
            "ftp://a.com",
        ] {
            assert_eq!(typed(text), None, "{text}");
        }
    }

    #[test]
    fn sitesi_olmayan_adres_bostur() {
        for url in [
            "",
            "about:blank",
            "chrome://newtab/",
            "chrome-extension://abc/sayfa.html",
            "file:///Users/biri/ozel.pdf",
            "view-source:https://site.com",
            "data:text/html,merhaba",
            "https://",
            "site.com",
        ] {
            let site = read(url);
            assert!(site.is_none(), "{url}: {site:?}");
        }
    }
}
