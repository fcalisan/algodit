//! Hızlı notun kaydı.

use std::collections::HashSet;

use algodit_core::{
    db::{board::Edit, ideas::IdeaEdit},
    note::{self, Source},
};
use algodit_editor::document::{Editor, Node};
use gpui_kit::Context;

use super::Model;

impl Model {
    /// Editörlerde şimdiye kadar okunan proje klasörleri.
    pub fn known_folders(&self) -> HashSet<String> {
        let noted = self.data.ideas.iter();
        let noted = noted.filter_map(|idea| idea.folder.clone());
        self.activity.projects().cloned().chain(noted).collect()
    }

    /// Notu fikir olarak ekler, klasörüyle aynı adlı projeye bağlar. Bağlantı
    /// yoksa `false` döner ve yeniden bağlanmayı dener; yazı kutuda kalmalıdır.
    pub fn add_note(
        &mut self,
        title: String,
        text: &str,
        source: Option<Source>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.is_ready(cx) {
            return false;
        }
        let folder = source.as_ref().and_then(|source| source.folder.as_deref());
        let projects = &self.data.projects;
        let projects = projects.iter().map(|project| (project.id, &*project.name));
        let project = folder.and_then(|folder| note::project_named(folder, projects));
        self.edit(Edit::Idea(IdeaEdit::Keep {
            title,
            body: to_markdown(text),
            project,
            once: None,
            source,
        }));
        true
    }
}

/// Düz yazıdan not. Madde, yapılacak, numara, başlık ve alıntı işaretleri biçim,
/// yalnız başına duran adres bağlantı olur; gerisi yazıldığı gibi kalır.
fn to_markdown(text: &str) -> String {
    let mut source = String::new();
    let mut in_list = false;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (marker, is_item) = marker(line);
        let rest = line.trim_start()[marker.len()..].trim();
        // Boş satır olmasa Markdown düz satırları birleştirirdi.
        if !(in_list && is_item) {
            source.push('\n');
        } else {
            source += &line[..line.len() - line.trim_start().len()];
        }
        if marker.starts_with('[') {
            source += "- ";
        }
        source += marker;
        source += &escape(rest);
        source.push('\n');
        in_list = is_item;
    }
    Node::from_markdown(&source).to_markdown()
}

/// Satırın başındaki biçim işareti ve listeye ait olup olmadığı.
fn marker(line: &str) -> (&str, bool) {
    let line = line.trim();
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let number = (1..=9).contains(&digits) && line[digits..].starts_with(". ");
    let items = ["- [ ] ", "- [x] ", "[ ] ", "[x] ", "- ", "* ", "+ "];
    if number {
        return (&line[..digits + 2], true);
    }
    let marked = |markers: &[&'static str]| {
        let mut markers = markers.iter();
        markers.find(|marker| line.starts_with(**marker)).copied()
    };
    if let Some(item) = marked(&items) {
        return (item, true);
    }
    (marked(&["# ", "## ", "### ", "> "]).unwrap_or(""), false)
}

/// Yazıldığı gibi okunacak satır; bunun için editörün kendi yazıcısı kullanılır.
fn escape(line: &str) -> String {
    let is_address = ["https://", "http://"].iter().any(|scheme| {
        line.strip_prefix(scheme)
            .is_some_and(|rest| !rest.is_empty())
    });
    if is_address && !line.contains(|c: char| c.is_whitespace() || matches!(c, '<' | '>')) {
        return format!("<{line}>");
    }
    let mut note = Editor::new(Node::from_markdown(""));
    note.insert_text(line);
    note.doc().to_markdown().trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Notta görünen satırlar.
    fn seen(text: &str) -> Vec<String> {
        let note = to_markdown(text);
        let read = Node::from_markdown(&note);
        assert_eq!(read.to_markdown(), note, "yeniden yazılınca değişti");
        let lines = read.plain_text();
        let lines = lines.lines().filter(|line| !line.trim().is_empty());
        lines.map(String::from).collect()
    }

    #[test]
    fn duz_satirlar_birlesmez_ve_yazildigi_gibi_kalir() {
        let lines = [
            "Vec<String> döner",
            "2 * 3 * 4 = 24",
            "_gizli_ alan ve `kod`",
            "#etiket, 5) madde",
            "C:\\yol\\[a](b)",
            "&lt; & 1.5",
            "---",
            "***",
            "===",
            "```",
            "~~~",
            "#### dört",
            "5) madde",
            "| a | b |",
            "|---|---|",
            "<div>",
            "[^1]: dip",
            "$$",
            "son",
        ];
        assert_eq!(seen(&lines.join("\n")), lines);
        assert_eq!(seen("bir\n\n\niki"), ["bir", "iki"]);
        assert_eq!(to_markdown(""), "");
    }

    #[test]
    fn isaretler_bicim_olur() {
        let note = to_markdown("Alınacak:\n- süt\n  - yağsız\n- ekmek *taze*\n[ ] ara\n[x] bitti");
        assert!(note.starts_with("Alınacak:\n\n- süt\n  - yağsız\n- ekmek \\*taze\\*"));
        assert!(note.contains("- [ ] ara\n- [x] bitti"), "{note}");
        assert_eq!(to_markdown("## Ara\n> söz").trim(), "## Ara\n\n> söz");
        assert_eq!(to_markdown("1. ilk\n2. iki").trim(), "1. ilk\n2. iki");
    }

    #[test]
    fn yalniz_duran_adres_baglanti_olur() {
        let note = to_markdown("bak\nhttps://a.com/x_y_z\nhttps://b.com ile");
        assert!(note.contains("](https://a.com/x_y_z)"), "{note}");
        assert!(!note.contains("](https://b.com"), "{note}");
    }
}
