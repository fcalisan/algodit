//! Projelerin özel alanları.

use jiff::civil::Date;

use crate::day::format_day;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FieldKind {
    Text,
    Number,
    Date,
    Flag,
    Select,
    MultiSelect,
    /// Kaydırıcıyla seçilen sayı.
    Range {
        min: f64,
        max: f64,
    },
}

impl FieldKind {
    /// Veritabanındaki adı.
    pub fn code(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Date => "date",
            Self::Flag => "flag",
            Self::Select => "select",
            Self::MultiSelect => "multi",
            Self::Range { .. } => "range",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Metin",
            Self::Number => "Sayı",
            Self::Date => "Tarih",
            Self::Flag => "Onay",
            Self::Select => "Tek seçim",
            Self::MultiSelect => "Çoklu seçim",
            Self::Range { .. } => "Aralık",
        }
    }

    pub fn has_options(self) -> bool {
        matches!(self, Self::Select | Self::MultiSelect)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub id: i64,
    pub name: String,
    pub kind: FieldKind,
    pub options: Vec<Choice>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
    Date(Date),
    Flag(bool),
    Options(Vec<i64>),
}

impl Field {
    /// Kartta görünen kısa yazı. Boş değer ve işaretsiz onay görünmez.
    pub fn summary(&self, value: &Value, today: Date) -> Option<String> {
        match value {
            Value::Text(text) => Some(text.clone()),
            Value::Number(number) => Some(format!("{}: {}", self.name, format_number(*number))),
            Value::Date(day) => Some(format!("{}: {}", self.name, format_day(*day, today))),
            Value::Flag(on) => on.then(|| self.name.clone()),
            Value::Options(chosen) => {
                let names: Vec<_> = self
                    .options
                    .iter()
                    .filter(|option| chosen.contains(&option.id))
                    .map(|option| option.name.as_str())
                    .collect();
                (!names.is_empty()).then(|| names.join(", "))
            }
        }
    }
}

/// `1,5`, `1.5` ya da binlik noktasıyla `1.250,5`.
pub fn parse_number(text: &str) -> Option<f64> {
    let text = text.trim();
    let (whole, fraction) = text.split_once(',').unwrap_or((text, ""));
    let mut groups = whole.trim_start_matches('-').split('.');
    let first = groups.next().unwrap_or("");
    let mut rest = groups.peekable();
    // `0.125` binlik değil, ondalıktır.
    let thousands = rest.peek().is_some()
        && (1..=3).contains(&first.len())
        && first != "0"
        && rest.all(|group| group.len() == 3);
    let plain = if thousands {
        format!("{}.{fraction}", whole.replace('.', ""))
    } else {
        text.replace(',', ".")
    };
    let number: f64 = plain.parse().ok()?;
    number.is_finite().then_some(number)
}

pub fn format_number(number: f64) -> String {
    let rounded = (number * 100.0).round() / 100.0;
    rounded.to_string().replace('.', ",")
}

/// `1-10` gibi bir aralık.
pub fn parse_range(text: &str) -> Option<(f64, f64)> {
    let text = text.trim();
    // Baştaki eksi sayıya aittir.
    let dash = text.char_indices().skip(1).find(|(_, c)| *c == '-')?.0;
    let (min, max) = (
        parse_number(&text[..dash])?,
        parse_number(&text[dash + 1..])?,
    );
    (min < max).then_some((min, max))
}

/// `Düşük, Orta, Yüksek`: boşlar ve tekrarlar atılır.
pub fn parse_names(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in text.split(',').map(str::trim) {
        if !name.is_empty() && !names.iter().any(|other| other == name) {
            names.push(name.to_owned());
        }
    }
    names
}

/// Seçenek listesi yeniden yazılınca ne olacağı.
#[derive(Debug, Default, PartialEq)]
pub struct OptionPlan {
    /// Yeni sırayla seçenekler; numarası olan durur ya da adı değişir.
    pub keep: Vec<(Option<i64>, String)>,
    pub delete: Vec<i64>,
}

/// Adı kalan seçenek kendisidir. Kaybolan ad, yeni gelen adla sırayla
/// eşleşir ve yeniden adlandırma sayılır; böylece işlerdeki seçim korunur.
pub fn plan_options(old: &[Choice], names: &[String]) -> OptionPlan {
    let mut gone = old
        .iter()
        .filter(|option| !names.contains(&option.name))
        .map(|option| option.id);
    let keep = names
        .iter()
        .map(|name| {
            let same = old.iter().find(|option| option.name == *name);
            (
                same.map(|option| option.id).or_else(|| gone.next()),
                name.clone(),
            )
        })
        .collect();
    OptionPlan {
        keep,
        delete: gone.collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aralik_ve_sayi_okunur() {
        assert_eq!(parse_range("1-10"), Some((1.0, 10.0)));
        assert_eq!(parse_range(" -5 - 2,5 "), Some((-5.0, 2.5)));
        assert_eq!(parse_range("10-1"), None);
        assert_eq!(parse_range("5"), None);
        assert_eq!(parse_number("NaN"), None);
        assert_eq!(parse_number("1.250"), Some(1250.0));
        assert_eq!(parse_number("-1.250.000,5"), Some(-1_250_000.5));
        assert_eq!(parse_number("0.125"), Some(0.125));
        assert_eq!(parse_number("12.50"), Some(12.5));
        assert_eq!(parse_number("1.25,5"), None);
        assert_eq!(format_number(2.5), "2,5");
        assert_eq!(format_number(3.0), "3");
    }

    #[test]
    fn secenekler_yeniden_yazilir() {
        let old = [(1, "Düşük"), (2, "Orta"), (3, "Yüksek")].map(|(id, name)| Choice {
            id,
            name: name.into(),
        });
        let plan = |text| plan_options(&old, &parse_names(text));
        let row = |id, name: &str| (id, name.to_owned());

        // Ad değişir, sıra değişir.
        assert_eq!(
            plan("Yüksek, Normal, Düşük"),
            OptionPlan {
                keep: vec![
                    row(Some(3), "Yüksek"),
                    row(Some(2), "Normal"),
                    row(Some(1), "Düşük")
                ],
                delete: vec![],
            }
        );
        // Eklenen yeni, çıkarılan silinir.
        assert_eq!(plan("Düşük, Orta, Yüksek, Acil").keep[3], row(None, "Acil"));
        assert_eq!(plan("Düşük, Düşük, ").delete, vec![2, 3]);
    }
}
