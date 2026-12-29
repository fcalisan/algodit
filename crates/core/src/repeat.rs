//! Tekrar eden iş: kuralın yazılıp okunması ve sıradaki günü.

use jiff::{ToSpan as _, civil::Date};

use crate::day::{DAYS, lower};

const EVERY_DAY: u8 = 0b111_1111;
const WEEKDAYS: u8 = 0b001_1111;
const WEEKEND: u8 = 0b110_0000;

const SHORT_DAYS: [&str; 7] = ["pzt", "sal", "çar", "per", "cum", "cmt", "paz"];

/// İşin hangi günler geldiği.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    /// Haftanın günleri; en düşük bit pazartesidir ve en az biri doludur.
    Week(u8),
    /// Ayın günü. O gün olmayan ayda ayın son günüdür.
    Month(i8),
}

impl Repeat {
    /// Veritabanındaki iki alandan okunur; ikisi de boşsa iş tekrar etmez.
    pub fn from_parts(week: Option<i16>, month: Option<i16>) -> Option<Self> {
        let week = week
            .and_then(|days| u8::try_from(days).ok())
            .map(Self::Week);
        week.or(month
            .and_then(|day| i8::try_from(day).ok())
            .map(Self::Month))
    }

    pub fn parts(self) -> (Option<i16>, Option<i16>) {
        match self {
            Self::Week(days) => (Some(days.into()), None),
            Self::Month(day) => (None, Some(day.into())),
        }
    }

    /// `day` ya da ondan sonraki ilk gün.
    pub fn first(self, day: Date) -> Date {
        // Aynı ayın günü en geç 31 gün sonra yine gelir.
        (0..=31)
            .map(|ahead| day.saturating_add(ahead.days()))
            .find(|day| self.falls_on(*day))
            .unwrap_or(day)
    }

    /// `day` gününden sonraki ilk gün.
    pub fn next(self, day: Date) -> Date {
        self.first(day.saturating_add(1.days()))
    }

    fn falls_on(self, day: Date) -> bool {
        match self {
            Self::Week(days) => days & (1 << day.weekday().to_monday_zero_offset()) != 0,
            Self::Month(wanted) => day.day() == wanted.min(day.days_in_month()),
        }
    }
}

/// `her gün`, `hafta içi`, `her cuma`, `her sal, cum`, `her ayın 5'i`.
pub fn format_repeat(repeat: Repeat) -> String {
    match repeat {
        Repeat::Week(EVERY_DAY) => "her gün".into(),
        Repeat::Week(WEEKDAYS) => "hafta içi".into(),
        Repeat::Week(WEEKEND) => "her hafta sonu".into(),
        Repeat::Week(days) => {
            let days: Vec<usize> = (0..DAYS.len())
                .filter(|index| days & (1 << index) != 0)
                .collect();
            match days[..] {
                [day] => format!("her {}", lower(DAYS[day])),
                _ => {
                    let names: Vec<&str> = days.iter().map(|day| SHORT_DAYS[*day]).collect();
                    format!("her {}", names.join(", "))
                }
            }
        }
        Repeat::Month(day) => {
            let ending = match (day % 10, day) {
                (_, 10 | 30) | (9, _) => "u",
                (_, 20) | (2 | 7, _) => "si",
                (3 | 4, _) => "ü",
                (6, _) => "sı",
                _ => "i",
            };
            format!("her ayın {day}'{ending}")
        }
    }
}

/// Bütün yazı tekrar değilse `None` döner. `hafta sonu` tek başına çoğu zaman
/// bu hafta sonudur, bu yüzden `her` ister.
pub fn parse_repeat(text: &str) -> Option<Repeat> {
    let text = lower(text).replace(',', " ");
    let words: Vec<&str> = text.split_whitespace().collect();
    match words[..] {
        ["her", "gün"] => Some(Repeat::Week(EVERY_DAY)),
        ["hafta", "içi"] | ["her", "hafta", "içi"] => Some(Repeat::Week(WEEKDAYS)),
        ["her", "hafta", "sonu"] => Some(Repeat::Week(WEEKEND)),
        ["her", "ayın", day] => {
            let digits = day.trim_end_matches(['\'', '’', 's', 'i', 'ı', 'u', 'ü']);
            let day = digits.parse().ok()?;
            (1..=31).contains(&day).then_some(Repeat::Month(day))
        }
        ["her", ref names @ ..] => {
            let mut days = 0;
            for name in names.iter().filter(|name| **name != "ve") {
                days |= 1
                    << (0..DAYS.len())
                        .find(|day| lower(DAYS[*day]) == *name || SHORT_DAYS[*day] == *name)?;
            }
            (days != 0).then_some(Repeat::Week(days))
        }
        _ => None,
    }
}

/// Not yeni işe geçerken işaretli yapılacaklar boşalır.
pub fn fresh_note(note: &str) -> String {
    let lines = note.split_inclusive('\n').map(|line| {
        let text = line.trim_start();
        let indent = &line[..line.len() - text.len()];
        match text.split_at_checked(6) {
            Some((mark @ ("- [x] " | "* [x] " | "+ [x] "), rest)) => {
                format!("{indent}{} [ ] {rest}", &mark[..1])
            }
            _ => line.to_owned(),
        }
    });
    lines.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    /// Salı.
    const TODAY: Date = date(2026, 12, 29);

    fn repeat(text: &str) -> Repeat {
        parse_repeat(text).unwrap_or_else(|| panic!("{text}"))
    }

    #[test]
    fn siradaki_gun_bulunur() {
        let next = |text, day| repeat(text).next(day);
        assert_eq!(repeat("her gün").first(TODAY), TODAY);
        assert_eq!(next("her gün", TODAY), date(2026, 12, 30));
        assert_eq!(repeat("her cuma").first(TODAY), date(2027, 1, 1));
        assert_eq!(next("her cuma", date(2027, 1, 1)), date(2027, 1, 8));
        assert_eq!(next("hafta içi", date(2027, 1, 1)), date(2027, 1, 4));
        assert_eq!(next("her salı ve cuma", TODAY), date(2027, 1, 1));
        assert_eq!(next("her hafta sonu", TODAY), date(2027, 1, 2));
    }

    #[test]
    fn ayin_gunu_yoksa_son_gundur() {
        let next = |text, day| repeat(text).next(day);
        assert_eq!(next("her ayın 5'i", TODAY), date(2027, 1, 5));
        assert_eq!(next("her ayın 31'i", TODAY), date(2026, 12, 31));
        assert_eq!(next("her ayın 31'i", date(2027, 1, 31)), date(2027, 2, 28));
        assert_eq!(next("her ayın 31'i", date(2027, 2, 28)), date(2027, 3, 31));
        assert_eq!(next("her ayın 30'u", date(2028, 1, 30)), date(2028, 2, 29));
        assert_eq!(next("her ayın 29'u", TODAY), date(2027, 1, 29));
    }

    #[test]
    fn yazilan_tekrar_geri_okunur() {
        let weeks = (1..=EVERY_DAY).map(Repeat::Week);
        for repeat in weeks.chain((1..=31).map(Repeat::Month)) {
            let text = format_repeat(repeat);
            assert_eq!(parse_repeat(&text), Some(repeat), "{text}");
            let (week, month) = repeat.parts();
            assert_eq!(Repeat::from_parts(week, month), Some(repeat));
        }
    }

    #[test]
    fn tekrar_yazilir() {
        let tidy = |text: &str| format_repeat(repeat(text));
        assert_eq!(tidy("HER CUMA SALI"), "her sal, cum");
        assert_eq!(tidy("her cuma, pazartesi, salı"), "her pzt, sal, cum");
        assert_eq!(tidy("her hafta içi"), "hafta içi");
        for text in [
            "2'si", "3'ü", "6'sı", "9'u", "10'u", "20'si", "30'u", "31'i",
        ] {
            assert_eq!(
                tidy(&format!("her ayın {text}")),
                format!("her ayın {text}")
            );
        }
        assert_eq!(tidy("her ayın 5"), "her ayın 5'i");
        for wrong in [
            "",
            "her",
            "cuma",
            "hafta sonu",
            "her ay",
            "her ayın 0'ı",
            "her ayın 32'si",
            "her iki gün",
        ] {
            assert_eq!(parse_repeat(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn yapilacaklar_bosalir() {
        assert_eq!(
            fresh_note("# Liste\n\n- [x] bir\n  * [x] iki\n- [ ] üç\n- x [x] dört"),
            "# Liste\n\n- [ ] bir\n  * [ ] iki\n- [ ] üç\n- x [x] dört"
        );
        assert_eq!(fresh_note("- [x] son\n"), "- [ ] son\n");
        assert_eq!(fresh_note("- ığü şşş"), "- ığü şşş");
    }
}
