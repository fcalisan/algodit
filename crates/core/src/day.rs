//! Günlerin yazılıp okunması: `yarın`, `cuma`, `5.1`, `5 Ocak 2027`.

use std::cmp::Reverse;

use jiff::{ToSpan as _, civil::Date};

const MONTHS: [&str; 12] = [
    "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
    "Kasım", "Aralık",
];
pub(crate) const DAYS: [&str; 7] = [
    "Pazartesi",
    "Salı",
    "Çarşamba",
    "Perşembe",
    "Cuma",
    "Cumartesi",
    "Pazar",
];

/// `28 Aralık Pazartesi`. Geçmiş gün ve başka yıl için yıl da yazılır.
pub fn format_day(day: Date, today: Date) -> String {
    if day.year() == today.year() && day >= today {
        format!("{} {}", format_short_day(day), weekday_name(day))
    } else {
        format_full_day(day)
    }
}

/// `28 Aralık 2026 Pazartesi`
pub fn format_full_day(day: Date) -> String {
    let short = format_short_day(day);
    format!("{short} {} {}", day.year(), weekday_name(day))
}

fn weekday_name(day: Date) -> &'static str {
    DAYS[day.weekday().to_monday_zero_offset() as usize]
}

/// İşin bütün işler listesindeki yeri. Sıra listenin sırasıdır: önce yapılacaklar,
/// sonra en yenisi üstte geçmiş.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// Günü geçmiş ama bitmemiş.
    Late,
    Today,
    Ahead(Date),
    /// Projede duran, günü verilmemiş iş.
    NoDay,
    Past(Reverse<Date>),
}

impl Place {
    /// Biten iş bittiği günde, açık iş planlandığı günde durur.
    pub fn of(finished: Option<Date>, planned: Option<Date>, today: Date) -> Self {
        match (finished, planned) {
            (Some(day), _) if day < today => Self::Past(Reverse(day)),
            (Some(_), _) => Self::Today,
            (None, None) => Self::NoDay,
            (None, Some(day)) if day < today => Self::Late,
            (None, Some(day)) if day > today => Self::Ahead(day),
            (None, Some(_)) => Self::Today,
        }
    }
}

/// `Aralık`
pub fn month_name(day: Date) -> &'static str {
    MONTHS[day.month() as usize - 1]
}

/// `Çar`
pub fn short_weekday(day: Date) -> &'static str {
    const SHORT: [&str; 7] = ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"];
    SHORT[day.weekday().to_monday_zero_offset() as usize]
}

/// `Yarın, 30 Aralık Çarşamba`. Yıl yalnızca bu yıl değilse yazılır.
pub fn format_place(place: Place, today: Date) -> String {
    let day = match place {
        Place::Late => return "Gecikmiş".into(),
        Place::NoDay => return "Günü yok".into(),
        Place::Today => today,
        Place::Ahead(day) | Place::Past(Reverse(day)) => day,
    };
    let near = match place {
        Place::Today => "Bugün, ",
        _ if today.tomorrow().ok() == Some(day) => "Yarın, ",
        _ if today.yesterday().ok() == Some(day) => "Dün, ",
        _ => "",
    };
    if day.year() == today.year() {
        format!("{near}{} {}", format_short_day(day), weekday_name(day))
    } else {
        format!("{near}{}", format_full_day(day))
    }
}

/// `28 Aralık`: yakın bir gün, dar yerde.
pub fn format_short_day(day: Date) -> String {
    format!("{} {}", day.day(), month_name(day))
}

/// Yazılanı güne çevirir. Yılı yazılmayan gün bugünden önceyse gelecek yıldadır.
pub fn parse_day(text: &str, today: Date) -> Option<Date> {
    let text = lower(text);
    let mut words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || matches!(c, '.' | '/' | '-'))
        .filter(|word| !word.is_empty())
        .collect();
    match words[..] {
        ["bugün"] => return Some(today),
        ["yarın"] => return today.tomorrow().ok(),
        // Haftanın günü tek başınaysa sıradaki o gündür.
        [word] => {
            let target = index_of(&DAYS, word)? as i64;
            let now = i64::from(today.weekday().to_monday_zero_offset());
            let ahead = (target - now + 6).rem_euclid(7) + 1;
            return today.checked_add(ahead.days()).ok();
        }
        _ => {}
    }
    if words.len() > 2 && index_of(&DAYS, words[words.len() - 1]).is_some() {
        words.pop();
    }
    let (day, month, year) = match words[..] {
        [day, month] => (day, month, None),
        [day, month, year] => (day, month, Some(year)),
        _ => return None,
    };
    let day: i8 = day.parse().ok()?;
    let month: i8 = match month.parse() {
        Ok(number) => number,
        Err(_) => index_of(&MONTHS, month)? as i8 + 1,
    };
    if let Some(year) = year {
        let year: i16 = year.parse().ok().filter(|year| *year >= 2000)?;
        return Date::new(year, month, day).ok();
    }
    // 29 Şubat her yıl yoktur; en yakın uygun yıl aranır.
    (0..8)
        .filter_map(|ahead| Date::new(today.year() + ahead, month, day).ok())
        .find(|date| *date >= today)
}

/// Hızlı ekleme satırının sonundaki gün: `yarın`, `cuma`, `5 Ocak`. Rakam varsa
/// ay adıyla yazılmalıdır, `Sürüm 1.2 cuma` gibi başlıklar bozulmasın.
pub fn parse_day_word(text: &str, today: Date) -> Option<Date> {
    let has_digit = text.contains(|c: char| c.is_ascii_digit());
    let has_month = lower(text)
        .split_whitespace()
        .any(|word| index_of(&MONTHS, word).is_some());
    (has_month || !has_digit)
        .then(|| parse_day(text, today))
        .flatten()
}

fn index_of(names: &[&str], word: &str) -> Option<usize> {
    names.iter().position(|name| lower(name) == word)
}

/// Türkçe küçük harf: `I` → `ı`, `İ` → `i`.
pub(crate) fn lower(text: &str) -> String {
    text.replace('I', "ı").replace('İ', "i").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    /// Pazartesi.
    const TODAY: Date = date(2026, 12, 28);

    #[test]
    fn gun_okunur() {
        let day = |text| parse_day(text, TODAY);
        assert_eq!(day("bugün"), Some(TODAY));
        assert_eq!(day(" YARIN "), Some(date(2026, 12, 29)));
        assert_eq!(day("cuma"), Some(date(2027, 1, 1)));
        assert_eq!(day("Pazartesi"), Some(date(2027, 1, 4)));
        assert_eq!(day("30.12"), Some(date(2026, 12, 30)));
        assert_eq!(day("5.1"), Some(date(2027, 1, 5)));
        assert_eq!(day("5 ocak"), Some(date(2027, 1, 5)));
        assert_eq!(day("1 Aralık 2026"), Some(date(2026, 12, 1)));
        assert_eq!(day("29 şubat"), Some(date(2028, 2, 29)));
        for wrong in ["", "31.2", "5", "5.13", "bir gün", "5.1.27"] {
            assert_eq!(day(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn yazilan_gun_geri_okunur() {
        for ahead in -400..800_i64 {
            let day = TODAY.checked_add(ahead.days()).unwrap();
            let text = format_day(day, TODAY);
            assert_eq!(parse_day(&text, TODAY), Some(day), "{text}");
        }
    }

    #[test]
    fn isler_yerine_dizilir() {
        let (yesterday, tomorrow) = (date(2026, 12, 27), date(2026, 12, 29));
        let of = |finished, planned| Place::of(finished, planned, TODAY);
        let order = [
            of(None, Some(yesterday)),
            of(None, Some(TODAY)),
            of(None, Some(tomorrow)),
            of(None, Some(date(2027, 1, 1))),
            of(None, None),
            of(Some(yesterday), Some(tomorrow)),
            of(Some(date(2026, 12, 1)), None),
        ];
        assert!(order.is_sorted_by(|a, b| a < b), "{order:?}");
        assert_eq!(of(Some(TODAY), Some(yesterday)), Place::Today);
        assert_eq!(
            order.map(|place| format_place(place, TODAY)),
            [
                "Gecikmiş",
                "Bugün, 28 Aralık Pazartesi",
                "Yarın, 29 Aralık Salı",
                "1 Ocak 2027 Cuma",
                "Günü yok",
                "Dün, 27 Aralık Pazar",
                "1 Aralık Salı",
            ]
        );
    }
}
