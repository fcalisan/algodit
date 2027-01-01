//! İşin dışa aktarılan hâli. Tek şablon vardır: Markdown. PDF de ondan çizilir.

use jiff::civil::Date;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use sqlx::PgPool;

use crate::{
    day::format_full_day,
    db::{Error, board::Detail, drawings, projects},
    drawing::{Drawing, ids_in},
    fields::{Field, Value, format_number},
    repeat::format_repeat,
    task::format_estimate,
};

/// Dosya adının en uzun hâli. Uzantıya ve resim klasörünün ekine yer kalır.
const LONGEST_NAME: usize = 80;

/// Adı ve değeri; ikisi de düz yazıdır.
type Fact = (String, String);

pub struct Sheet {
    pub title: String,
    /// İşin projesi; projesiz işte boştur.
    project: Vec<Fact>,
    facts: Vec<Fact>,
    subtasks: Vec<(String, bool)>,
    ideas: Vec<String>,
    note: String,
    /// Notun gösterdiği şemalar.
    pub drawings: Vec<(i64, Drawing)>,
}

impl Sheet {
    /// Silinmiş iş için `None` döner.
    pub async fn load(pool: &PgPool, task: i64, today: Date) -> Result<Option<Self>, Error> {
        let Some(detail) = Detail::load(pool, task).await? else {
            return Ok(None);
        };
        let progress = match detail.task.project_id {
            Some(project) => projects::progress(pool, project).await?,
            None => (0, 0),
        };
        let categories = projects::categories(pool).await?;
        let category = categories
            .into_iter()
            .find(|row| detail.task.category_id == Some(row.id));
        Ok(Some(Self {
            project: project_facts(&detail, progress),
            facts: task_facts(&detail, category.map(|row| row.name), today),
            title: detail.task.title,
            subtasks: detail
                .subtasks
                .into_iter()
                .map(|subtask| (subtask.title, subtask.done))
                .collect(),
            ideas: detail.ideas.into_iter().map(|idea| idea.title).collect(),
            drawings: drawings::load(pool, &ids_in(&detail.body)).await?,
            note: detail.body,
        }))
    }

    /// Resimlerin adresleri nottaki gibi kalır.
    pub fn markdown(&self) -> String {
        [self.facts(), self.contents()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
            + "\n"
    }

    /// Başlık ile proje ve iş bilgileri. Ayrı durur, çünkü PDF'te bilgi
    /// tabloları notun içindeki tablolar gibi görünmez.
    pub fn facts(&self) -> String {
        let mut parts = vec![format!("# {}", escape(&self.title))];
        if !self.project.is_empty() {
            parts.extend(["## Proje".into(), table(&self.project)]);
        }
        parts.extend(["## İş".into(), table(&self.facts)]);
        parts.join("\n\n")
    }

    /// Alt işler, not ve bağlı fikirler. Hiçbiri yoksa boştur.
    pub fn contents(&self) -> String {
        let mut parts = Vec::new();
        if !self.subtasks.is_empty() {
            let done = self.subtasks.iter().filter(|(_, done)| *done).count();
            parts.push(format!("## Alt işler ({done}/{})", self.subtasks.len()));
            let lines = self.subtasks.iter().map(|(title, done)| {
                let mark = if *done { "x" } else { " " };
                format!("- [{mark}] {}", escape(title))
            });
            parts.push(lines.collect::<Vec<_>>().join("\n"));
        }
        if !self.note.trim().is_empty() {
            parts.extend(["## Notlar".into(), self.note.trim_end().to_owned()]);
        }
        if !self.ideas.is_empty() {
            let lines = self.ideas.iter().map(|idea| format!("- {}", escape(idea)));
            parts.extend([
                "## Bağlı fikirler".into(),
                lines.collect::<Vec<_>>().join("\n"),
            ]);
        }
        parts.join("\n\n")
    }
}

fn project_facts(detail: &Detail, (all, done): (i64, i64)) -> Vec<Fact> {
    let Some(name) = &detail.task.project else {
        return Vec::new();
    };
    let column = detail
        .columns
        .iter()
        .find(|column| detail.task.column_id == Some(column.id));
    let column = match column {
        _ if detail.task.done => Some("Bitti".to_owned()),
        column => column.map(|column| column.name.clone()),
    };
    let mut facts = vec![("Ad".to_owned(), name.clone())];
    facts.extend(column.map(|column| ("Sütun".into(), column)));
    facts.push(("Biten iş".into(), format!("{done}/{all}")));
    facts.extend(detail.fields.iter().filter_map(|field| {
        let value = written(field, detail.value(field.id)?)?;
        Some((field.name.clone(), value))
    }));
    facts
}

fn task_facts(detail: &Detail, category: Option<String>, today: Date) -> Vec<Fact> {
    let task = &detail.task;
    let state = match (task.done, task.finished_on()) {
        (true, Some(day)) => format!("Bitti, {}", format_full_day(day)),
        (true, None) => "Bitti".into(),
        (false, _) => "Açık".into(),
    };
    let rows = [
        ("Durum", Some(state)),
        ("Gün", task.planned_for().map(format_full_day)),
        ("Kategori", category),
        ("Süre", Some(format_estimate(task.estimate()))),
        (
            "Çalışılan",
            Some(task.worked())
                .filter(|worked| !worked.is_zero())
                .map(|worked| format_estimate(Some(worked))),
        ),
        ("Ritim", task.rhythm.clone()),
        ("Tekrar", task.repeat().map(format_repeat)),
        ("Dışa aktarıldı", Some(format_full_day(today))),
    ];
    rows.into_iter()
        .filter_map(|(name, value)| Some((name.to_owned(), value?)))
        .collect()
}

/// Değerin tamamı. Karttaki kısa yazıdan farkı: işaretsiz onay da görünür.
fn written(field: &Field, value: &Value) -> Option<String> {
    let text = match value {
        Value::Text(text) => text.trim().to_owned(),
        Value::Number(number) => format_number(*number),
        Value::Date(day) => format_full_day(*day),
        Value::Flag(on) => if *on { "Evet" } else { "Hayır" }.into(),
        Value::Options(chosen) => {
            let options = field.options.iter();
            let names = options.filter(|option| chosen.contains(&option.id));
            let names: Vec<_> = names.map(|option| option.name.as_str()).collect();
            names.join(", ")
        }
    };
    (!text.is_empty()).then_some(text)
}

/// Markdown'da tablonun ilk satırı başlıktır.
fn table(facts: &[Fact]) -> String {
    let mut lines: Vec<_> = facts
        .iter()
        .map(|(name, value)| format!("| {} | {} |", escape(name), escape(value)))
        .collect();
    lines.insert(1.min(lines.len()), "|---|---|".into());
    lines.join("\n")
}

/// Düz yazıyı Markdown'da olduğu gibi gösterir, tek satıra indirir.
fn escape(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut escaped = String::with_capacity(text.len());
    let mut before = ' ';
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        let after = letters.peek().copied().unwrap_or(' ');
        let is_special = match letter {
            '\\' | '`' | '*' | '[' | ']' | '<' | '|' | '~' | '&' => true,
            // Kelimenin içindeki alt çizgi yazıyı eğmez.
            '_' => !(before.is_alphanumeric() && after.is_alphanumeric()),
            _ => false,
        };
        if is_special {
            escaped.push('\\');
        }
        escaped.push(letter);
        before = letter;
    }
    escaped
}

/// Markdown'a yazılacak göreli adres.
pub fn address(folder: &str, file: &str) -> String {
    const KEPT: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_');
    let encode = |part| utf8_percent_encode(part, KEPT);
    format!("{}/{}", encode(folder), encode(file))
}

/// Başlıktan dosya adı, uzantısız.
pub fn file_name(title: &str) -> String {
    let plain = title.chars().map(|letter| match letter {
        '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
        letter if letter.is_control() => ' ',
        letter => letter,
    });
    let plain: String = plain.collect();
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = plain.chars().take(LONGEST_NAME).collect();
    // Noktayla başlayan dosya Finder'da görünmez.
    let name = short.trim_matches(|c: char| c == '.' || c == ' ');
    if name.is_empty() {
        "İş".into()
    } else {
        name.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(name: &str, value: &str) -> Fact {
        (name.into(), value.into())
    }

    #[test]
    fn a_project_task_lists_the_project_first() {
        let sheet = Sheet {
            title: "Rapor *yaz*".into(),
            project: vec![fact("Ad", "Ev | taşınma"), fact("Biten iş", "1/3")],
            facts: vec![fact("Durum", "Açık")],
            subtasks: vec![("bir".into(), true), ("iki".into(), false)],
            ideas: vec!["Taslak".into()],
            note: "İlk satır\n\n![kedi](resim:a.png?en=50)\n".into(),
            drawings: Vec::new(),
        };
        let wanted = "# Rapor \\*yaz\\*\n\n## Proje\n\n| Ad | Ev \\| taşınma |\n|---|---|\n\
            | Biten iş | 1/3 |\n\n## İş\n\n| Durum | Açık |\n|---|---|\n\n## Alt işler (1/2)\n\n\
            - [x] bir\n- [ ] iki\n\n## Notlar\n\nİlk satır\n\n![kedi](resim:a.png?en=50)\n\n\
            ## Bağlı fikirler\n\n- Taslak\n";
        assert_eq!(sheet.markdown(), wanted);
    }

    #[test]
    fn empty_parts_are_left_out() {
        let sheet = Sheet {
            title: "Kitap".into(),
            project: Vec::new(),
            facts: vec![fact("Durum", "Açık")],
            subtasks: Vec::new(),
            ideas: Vec::new(),
            note: " \n".into(),
            drawings: Vec::new(),
        };
        let wanted = "# Kitap\n\n## İş\n\n| Durum | Açık |\n|---|---|\n";
        assert_eq!(sheet.markdown(), wanted);
    }

    #[test]
    fn plain_text_stays_plain() {
        assert_eq!(escape("bir_iki _üç_\n<b>"), "bir_iki \\_üç\\_ \\<b>");
    }

    #[test]
    fn addresses_have_no_spaces() {
        let wanted = "Ki%C5%9Fi%20%281%29%20resimleri/a1-0-12_5.png";
        assert_eq!(address("Kişi (1) resimleri", "a1-0-12_5.png"), wanted);
    }

    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_name("Ocak/Şubat: rapor?"), "Ocak-Şubat- rapor-");
        assert_eq!(file_name("..gizli"), "gizli");
        assert_eq!(file_name(" / "), "-");
        assert_eq!(file_name(" . "), "İş");
        assert_eq!(file_name(&"ş".repeat(200)).chars().count(), LONGEST_NAME);
    }
}
