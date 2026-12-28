//! İşler ve hızlı ekleme satırı.

use std::time::Duration;

/// Hızlı ekleme satırından çıkan taslak.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub title: String,
    pub estimate: Option<Duration>,
    /// Ritmin adı, örneğin "25-5". Yoksa iş kesintisizdir.
    pub rhythm: Option<String>,
}

/// `Rapor yaz 1 sa 30dk 25-5` gibi bir satırı ayırır.
///
/// Süre ve ritim yalnızca satırın sonunda aranır; başlığın ortasındaki
/// sayılara dokunulmaz. `rhythms`, tanınan ritim adlarıdır.
pub fn parse_quick_add<'a>(
    line: &str,
    rhythms: impl IntoIterator<Item = &'a str> + Clone,
) -> Option<Draft> {
    let mut words: Vec<&str> = line.split_whitespace().collect();
    let mut minutes = 0.0;
    let mut rhythm = None;

    // Başlık için en az bir kelime kalır.
    while words.len() > 1 {
        let last = words[words.len() - 1];
        if rhythm.is_none() && rhythms.clone().into_iter().any(|name| name == last) {
            rhythm = Some(last.to_owned());
            words.pop();
        } else if let Some(value) = parse_minutes(last) {
            minutes += value;
            words.pop();
        } else if words.len() > 2
            && let Some(value) = parse_minutes(&format!("{}{last}", words[words.len() - 2]))
        {
            minutes += value;
            words.truncate(words.len() - 2);
        } else {
            break;
        }
    }

    let title = words.join(" ");
    let seconds = (minutes * 60.0).round();
    // Bir günden uzun süre yazım hatasıdır; satır olduğu gibi başlık kalır.
    if seconds > 24.0 * 3600.0 {
        return Some(Draft {
            title: line.trim().to_owned(),
            estimate: None,
            rhythm: None,
        });
    }
    (!title.is_empty()).then(|| Draft {
        title,
        estimate: (seconds >= 1.0).then(|| Duration::from_secs(seconds as u64)),
        rhythm,
    })
}

/// Yalnızca süre yazılan kutu: `40`, `40dk`, `1 sa 30 dk`. Boş kutu ve
/// `süresiz` için `Some(None)`, anlaşılmayan yazı için `None` döner.
pub fn parse_estimate(text: &str) -> Option<Option<Duration>> {
    let text = text.trim();
    if text.is_empty() || text == format_estimate(None) {
        return Some(None);
    }
    if text.bytes().all(|byte| byte.is_ascii_digit()) {
        return parse_estimate(&format!("{text}dk"));
    }
    // Hızlı ekleme başlıksız satırı ayırmaz; başlık yerine `?` konur.
    let draft = parse_quick_add(&format!("? {text}"), [])?;
    (draft.title == "?" && draft.estimate.is_some()).then_some(draft.estimate)
}

/// `40dk`, `2sa`, `1,5saat` gibi tek parça bir süreyi dakikaya çevirir.
fn parse_minutes(word: &str) -> Option<f64> {
    let split = word.find(|c: char| !c.is_ascii_digit() && c != ',' && c != '.')?;
    let (number, unit) = word.split_at(split);
    let value: f64 = number.replace(',', ".").parse().ok()?;
    match unit.to_lowercase().as_str() {
        "dk" | "dak" | "dakika" => Some(value),
        "sa" | "saat" => Some(value * 60.0),
        _ => None,
    }
}

/// `40 dk`, `1 sa 30 dk`; süre yoksa `süresiz`.
pub fn format_estimate(estimate: Option<Duration>) -> String {
    let Some(estimate) = estimate else {
        return "süresiz".into();
    };
    let minutes = estimate.as_secs().div_ceil(60);
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} dk"),
        (h, 0) => format!("{h} sa"),
        (h, m) => format!("{h} sa {m} dk"),
    }
}

/// Sayaç yazısı: `17:42`, bir saatten uzunsa `1:05:09`.
pub fn format_clock(left: Duration) -> String {
    // Yukarı yuvarlanır: sayaç 00:00'a tam süre dolunca gelir.
    let secs = left.as_millis().div_ceil(1000);
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(line: &str) -> (String, Option<u64>, Option<String>) {
        let draft = parse_quick_add(line, ["25-5", "45-15"]).unwrap();
        let minutes = draft.estimate.map(|d| d.as_secs() / 60);
        (draft.title, minutes, draft.rhythm)
    }

    #[test]
    fn sure_ve_ritim_ayiklanir() {
        let t = |s: &str| s.to_owned();
        assert_eq!(draft("Rapor yaz 40dk"), (t("Rapor yaz"), Some(40), None));
        assert_eq!(draft("Rapor yaz 40 dk"), (t("Rapor yaz"), Some(40), None));
        assert_eq!(draft("Işık 1 sa 30 dk"), (t("Işık"), Some(90), None));
        assert_eq!(draft("Kod 1,5 saat"), (t("Kod"), Some(90), None));
        assert_eq!(
            draft("Giriş ekranı 60DK 25-5"),
            (t("Giriş ekranı"), Some(60), Some(t("25-5")))
        );
        assert_eq!(draft("Kitap 25-5"), (t("Kitap"), None, Some(t("25-5"))));
    }

    #[test]
    fn basliktaki_sayilar_kalir() {
        assert_eq!(draft("8. bölüm").0, "8. bölüm");
        assert_eq!(
            draft("40dk koşu planı"),
            ("40dk koşu planı".into(), None, None)
        );
        assert_eq!(draft("40dk"), ("40dk".into(), None, None));
        assert_eq!(draft("Skor 3-1").0, "Skor 3-1");
        assert_eq!(parse_quick_add("   ", ["25-5"]), None);
    }

    #[test]
    fn sure_kutusu_okunur() {
        let minutes = |text| parse_estimate(text).map(|d| d.map(|d| d.as_secs() / 60));
        assert_eq!(minutes("40"), Some(Some(40)));
        assert_eq!(minutes("1 sa 30 dk"), Some(Some(90)));
        assert_eq!(minutes(""), Some(None));
        assert_eq!(minutes("süresiz"), Some(None));
        for wrong in ["0", "kırk", "40 elma", "40dk rapor", "30sa"] {
            assert_eq!(minutes(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn sureler_yazilir() {
        let secs = Duration::from_secs;
        assert_eq!(format_estimate(Some(secs(5400))), "1 sa 30 dk");
        assert_eq!(format_estimate(None), "süresiz");
        assert_eq!(format_clock(secs(1062)), "17:42");
        assert_eq!(format_clock(secs(3909)), "1:05:09");
        assert_eq!(format_clock(Duration::from_millis(200)), "00:01");
    }
}
