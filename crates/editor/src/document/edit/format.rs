//! Formats of a toolbar: whether the selection has one, and toggling it.

use serde_json::Value;

use crate::document::{Kind, MarkKind};

use super::{Editor, tree::node_at};

/// A format that a toolbar button turns on and off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Format {
    /// Formatting of the selected text, or of the text typed next.
    Mark(MarkKind),
    /// Heading of this level.
    Heading(u64),
    /// List of this kind.
    List(Kind),
    /// Block quote.
    Quote,
}

impl Editor {
    /// Whether the whole selection has the format.
    #[must_use]
    pub fn has_format(&self, format: &Format) -> bool {
        let all = |test: &dyn Fn(usize) -> bool| {
            let blocks = self.convertible_blocks();
            !blocks.is_empty() && blocks.into_iter().all(test)
        };
        match format {
            Format::Mark(kind) => self.is_mark_active(kind),
            Format::Heading(level) => all(&|block| {
                let node = self.block_node(block);
                node.kind == Kind::Heading
                    && node.attrs.get("level").and_then(Value::as_u64) == Some(*level)
            }),
            Format::List(kind) => all(&|block| self.is_in_list(block, kind)),
            Format::Quote => self.quote_around(self.selection.head.block).is_some(),
        }
    }

    /// Turns the format on for the whole selection, or off if all of it has the format.
    pub fn toggle_format(&mut self, format: &Format) {
        match format {
            Format::Mark(kind) => self.toggle_mark(kind.clone()),
            Format::Heading(level) => self.toggle_heading(*level),
            Format::List(kind) => self.toggle_list(kind.clone()),
            Format::Quote => self.toggle_blockquote(),
        }
    }

    /// Path of the innermost quote around the block.
    pub(super) fn quote_around(&self, block: usize) -> Option<Vec<usize>> {
        let path = self.path_of(block);
        (1..path.len())
            .rev()
            .map(|depth| &path[..depth])
            .find(|above| node_at(&self.doc, above).kind == Kind::Blockquote)
            .map(<[usize]>::to_vec)
    }
}

#[cfg(test)]
mod tests {
    use super::Format;
    use crate::document::{Editor, Kind, Node, Pos, Selection};

    /// `from..=to` bloklarını baştan sona seçip biçimi değiştirir.
    fn toggled(markdown: &str, from: usize, to: usize, format: &Format) -> (Editor, String) {
        let mut editor = Editor::new(Node::from_markdown(markdown));
        editor.set_selection(Selection {
            anchor: Pos {
                block: from,
                offset: 0,
            },
            head: Pos {
                block: to,
                offset: editor.block_len(to),
            },
        });
        editor.toggle_format(format);
        let after = editor.doc().to_markdown();
        (editor, after)
    }

    #[test]
    fn secili_satirlarin_hepsi_liste_olur_ve_geri_doner() {
        let list = Format::List(Kind::OrderedList);
        let (mut editor, after) = toggled("bir\n\niki\n\nüç\n\ndört", 0, 2, &list);
        assert_eq!(after, "1. bir\n2. iki\n3. üç\n\ndört");
        assert!(editor.has_format(&list));
        assert_eq!(editor.selected_text(), "bir\niki\nüç");
        editor.toggle_format(&list);
        assert_eq!(editor.doc().to_markdown(), "bir\n\niki\n\nüç\n\ndört");
        editor.undo();
        assert_eq!(editor.doc().to_markdown(), after);
        editor.undo();
        assert_eq!(editor.doc().to_markdown(), "bir\n\niki\n\nüç\n\ndört");
    }

    #[test]
    fn bitisik_ayni_tur_listeye_katilir() {
        let list = Format::List(Kind::OrderedList);
        let (_, after) = toggled("1. bir\n\niki\n\n1. üç", 1, 1, &list);
        assert_eq!(after, "1. bir\n2. iki\n3. üç");
        let (_, after) = toggled("- bir\n- iki\n\nüç", 0, 2, &list);
        assert_eq!(after, "1. bir\n2. iki\n3. üç");
    }

    #[test]
    fn secili_satirlar_tek_alinti_olur() {
        let (mut editor, after) = toggled("bir\n\n- iki\n- üç\n\ndört", 0, 2, &Format::Quote);
        assert_eq!(after, "> bir\n>\n> - iki\n> - üç\n\ndört");
        assert!(editor.has_format(&Format::Quote));
        editor.toggle_format(&Format::Quote);
        assert_eq!(editor.doc().to_markdown(), "bir\n\n- iki\n- üç\n\ndört");
    }
}
