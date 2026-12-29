//! İşler ve hızlı ekleme satırı.

use std::time::Duration;

use jiff::civil::Date;

use crate::{
    day::parse_day_word,
    repeat::{Repeat, parse_repeat},
};

/// Tekrar en çok bu kadar kelimedir: `her` ve virgülsüz yazılan yedi gün, bir `ve`.
const REPEAT_WORDS: usize = 9;
/// `5 Ocak 2027 Salı`.
const DAY_WORDS: usize = 4;

/// Hızlı ekleme satırından çıkan taslak.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub title: String,
    pub estimate: Option<Duration>,
    /// Ritmin adı, örneğin "25-5". Yoksa iş kesintisizdir.
    pub rhythm: Option<String>,
    pub repeat: Option<Repeat>,
    /// Tekrar eden işte boştur, ilk günü kuralı belirler.
    pub day: Option<Date>,
}

/// `Rapor yaz 1 sa 30dk 25-5 her cuma` ya da `Rapor yaz yarın` gibi bir satırı ayırır.
///
/// Süre, ritim, tekrar ve gün yalnızca satırın sonunda aranır; başlığın ortasındaki
/// sayılara dokunulmaz. `rhythms`, tanınan ritim adlarıdır.
pub fn parse_quick_add<'a>(
    line: &str,
    rhythms: impl IntoIterator<Item = &'a str> + Clone,
    today: Date,
) -> Option<Draft> {
    let mut words: Vec<&str> = line.split_whitespace().collect();
    let mut minutes = 0.0;
    let mut rhythm = None;
    let mut repeat = None;
    let mut day = None;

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
        } else if repeat.is_none()
            && day.is_none()
            && let Some((start, found)) = longest_tail(&words, REPEAT_WORDS, parse_repeat)
        {
            repeat = Some(found);
            words.truncate(start);
        } else if repeat.is_none()
            && day.is_none()
            && let Some((start, found)) =
                longest_tail(&words, DAY_WORDS, |text| parse_day_word(text, today))
        {
            day = Some(found);
            words.truncate(start);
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
            repeat: None,
            day: None,
        });
    }
    (!title.is_empty()).then(|| Draft {
        title,
        estimate: (seconds >= 1.0).then(|| Duration::from_secs(seconds as u64)),
        rhythm,
        repeat,
        day,
    })
}

/// Satırın sonunda `parse`'ın anladığı parça ve başladığı kelime. En uzunu
/// aranır, yoksa `her hafta içi`nin `her`i başlıkta kalırdı.
fn longest_tail<T>(
    words: &[&str],
    most: usize,
    parse: impl Fn(&str) -> Option<T>,
) -> Option<(usize, T)> {
    let first = words.len().saturating_sub(most).max(1);
    (first..words.len()).find_map(|start| Some((start, parse(&words[start..].join(" "))?)))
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
    let draft = parse_quick_add(&format!("? {text}"), [], Date::ZERO)?;
    let is_time = draft.title == "?"
        && draft.repeat.is_none()
        && draft.day.is_none()
        && draft.estimate.is_some();
    is_time.then_some(draft.estimate)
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
    use crate::repeat::format_repeat;
    use jiff::civil::date;

    /// Salı.
    const TODAY: Date = date(2026, 12, 29);

    fn draft(line: &str) -> (String, Option<u64>, Option<String>) {
        let draft = parse_quick_add(line, ["25-5", "45-15"], TODAY).unwrap();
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
    fn tekrar_ayiklanir() {
        let parse = |line| {
            let draft = parse_quick_add(line, ["25-5"], TODAY).unwrap();
            let minutes = draft.estimate.map(|d| d.as_secs() / 60);
            (draft.title, minutes, draft.repeat.map(format_repeat))
        };
        let row = |title: &str, minutes, repeat: &str| {
            let repeat = Some(repeat.to_owned()).filter(|text| !text.is_empty());
            (title.to_owned(), minutes, repeat)
        };
        for line in [
            "Haftalık rapor 40dk her cuma",
            "Haftalık rapor her Cuma 40 dk",
        ] {
            assert_eq!(parse(line), row("Haftalık rapor", Some(40), "her cuma"));
        }
        assert_eq!(parse("Su iç her gün"), row("Su iç", None, "her gün"));
        assert_eq!(parse("Spor her hafta içi"), row("Spor", None, "hafta içi"));
        assert_eq!(
            parse("Spor her pazartesi, salı ve cuma 1 sa 25-5"),
            row("Spor", Some(60), "her pzt, sal, cum")
        );
        assert_eq!(
            parse("Kira her ayın 5'i"),
            row("Kira", None, "her ayın 5'i")
        );
        for title in ["Her gün", "Her gün yürü", "Balkon hafta sonu"] {
            assert_eq!(parse(title), row(title, None, ""));
        }
    }

    #[test]
    fn gun_ayiklanir() {
        let parse = |line| {
            let draft = parse_quick_add(line, ["25-5"], TODAY).unwrap();
            let minutes = draft.estimate.map(|d| d.as_secs() / 60);
            (draft.title, minutes, draft.day)
        };
        let row = |title: &str, minutes, day| (title.to_owned(), minutes, day);
        for line in ["Rapor yaz 40dk yarın", "Rapor yaz Yarın 40 dk"] {
            assert_eq!(
                parse(line),
                row("Rapor yaz", Some(40), Some(date(2026, 12, 30)))
            );
        }
        let friday = Some(date(2027, 1, 1));
        assert_eq!(parse("Toplantı cuma"), row("Toplantı", None, friday));
        assert_eq!(parse("Rapor yaz 1 Ocak"), row("Rapor yaz", None, friday));
        assert_eq!(parse("Rapor 1 Ocak 2027"), row("Rapor", None, friday));
        assert_eq!(parse("Rapor 1 Ocak 2027 Cuma"), row("Rapor", None, friday));
        assert_eq!(parse("Rapor bugün"), row("Rapor", None, Some(TODAY)));
        for title in [
            "Cuma",
            "Yarın ara",
            "Sürüm 1.2",
            "Kitap 5/1",
            "Planla Ocak",
            "Sayfa 3 5",
        ] {
            assert_eq!(parse(title), row(title, None, None));
        }
        for (line, title) in [
            ("Sürüm 1.2 cuma", "Sürüm 1.2"),
            ("Sayfa 3 5 cuma", "Sayfa 3 5"),
        ] {
            assert_eq!(parse(line), row(title, None, friday));
        }
        let weekly = parse_quick_add("Rapor her cuma", [], TODAY).unwrap();
        assert_eq!((weekly.title.as_str(), weekly.day), ("Rapor", None));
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
        assert_eq!(parse_quick_add("   ", ["25-5"], TODAY), None);
    }

    #[test]
    fn sure_kutusu_okunur() {
        let minutes = |text| parse_estimate(text).map(|d| d.map(|d| d.as_secs() / 60));
        assert_eq!(minutes("40"), Some(Some(40)));
        assert_eq!(minutes("1 sa 30 dk"), Some(Some(90)));
        assert_eq!(minutes(""), Some(None));
        assert_eq!(minutes("süresiz"), Some(None));
        for wrong in [
            "0",
            "kırk",
            "40 elma",
            "40dk rapor",
            "30sa",
            "40dk her gün",
            "40dk yarın",
        ] {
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
