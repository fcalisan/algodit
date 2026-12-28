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
