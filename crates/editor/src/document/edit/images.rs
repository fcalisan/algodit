//! Image blocks. They hold no text, so the caret never enters them: they are named by path.

use serde_json::{Map, Value};

use crate::document::{ImageLook, Kind, Node};

use super::{
    Editor, Pos, Selection,
    tree::{Path, blocks_in_order, node_at},
};

fn is_image(node: &Node) -> bool {
    matches!(&node.kind, Kind::Other(name) if name == "image")
}

impl Editor {
    /// The image block at `path`.
    #[must_use]
    pub fn image(&self, path: &[usize]) -> Option<&Node> {
        path.iter()
            .try_fold(&self.doc, |node, index| node.content.get(*index))
            .filter(|node| is_image(node))
    }

    /// Path of a block of this document, found by address.
    pub(crate) fn path_to(&self, node: &Node) -> Option<Path> {
        blocks_in_order(&self.doc)
            .into_iter()
            .map(|(path, _)| path)
            .find(|path| std::ptr::eq(node_at(&self.doc, path), node))
    }

    /// Addresses of the image blocks, without their look.
    pub(crate) fn image_names(&self) -> Vec<String> {
        blocks_in_order(&self.doc)
            .into_iter()
            .filter_map(|(path, _)| self.image(&path)?.attrs.get("src")?.as_str())
            .map(|src| ImageLook::read(src).0.to_owned())
            .collect()
    }

    /// Adds an empty paragraph after a last image or table, so that one can write below it.
    pub(super) fn end_with_text(&mut self) {
        let closed = |last: &Node| is_image(last) || last.kind == Kind::Table;
        if self.doc.content.last().is_some_and(closed) {
            self.node_mut(&[]).content.push(Node::new(Kind::Paragraph));
        }
    }

    /// Inserts an image after the block `after` of the document, or after the one holding the
    /// caret; an empty paragraph is replaced. There is always a text block after the last image.
    /// Returns the path of the image.
    pub fn insert_image(&mut self, src: &str, alt: &str, after: Option<usize>) -> Path {
        self.checkpoint();
        let head = self.selection.head;
        let mut attrs = Map::new();
        attrs.insert("src".into(), Value::String(src.to_owned()));
        attrs.insert("title".into(), Value::Null);
        attrs.insert("alt".into(), Value::String(alt.to_owned()));
        let mut image = Node::new(Kind::Other("image".into()));
        image.attrs = attrs;

        let (index, replace) = self.place_block(image, after);
        let last = index + 1 == self.doc.content.len();
        self.end_with_text();
        if last {
            self.selection = Selection::caret(self.last_pos());
        } else if replace {
            let next = Pos {
                block: head.block,
                offset: 0,
            };
            self.selection = Selection::caret(self.clamp(next));
        }
        vec![index]
    }

    /// Puts a block after the block `after` of the document, or after the one holding the caret; an
    /// empty paragraph is replaced. Returns its index, and whether it replaced the paragraph.
    pub(super) fn place_block(&mut self, block: Node, after: Option<usize>) -> (usize, bool) {
        let head = self.selection.head;
        let caret_path = self.path_of(head.block);
        let replace = after.is_none()
            && caret_path.len() == 1
            && self.block_kind(head.block) == Kind::Paragraph
            && self.block_len(head.block) == 0;
        let index = after.unwrap_or(caret_path[0]) + usize::from(!replace);
        let blocks = &mut self.node_mut(&[]).content;
        if replace {
            blocks[index] = block;
        } else {
            blocks.insert(index, block);
        }
        (index, replace)
    }

    /// Adds an image with a caption below everything else. The caret stays where it is.
    pub fn append_image(&mut self, src: &str, caption: &str) {
        let blocks = &self.doc.content;
        let last = blocks.len() - 1;
        let is_empty = blocks[last].kind == Kind::Paragraph && blocks[last].content.is_empty();
        let after = match last {
            0 if is_empty => None,
            _ if is_empty => Some(last - 1),
            _ => Some(last),
        };
        // Images hold no text: the blocks that the caret can be in keep their numbers.
        let selection = self.selection;
        let path = self.insert_image(src, "", after);
        self.set_image_attr(&path, "title", caption, false);
        if after.is_some() {
            self.selection = selection;
        }
    }

    /// Sets an attribute of the image, as a new history step or as part of the last one.
    pub fn set_image_attr(&mut self, path: &[usize], key: &str, value: &str, step: bool) {
        let value = if value.is_empty() {
            Value::Null
        } else {
            Value::String(value.to_owned())
        };
        let unchanged = |image: &Node| image.attrs.get(key).unwrap_or(&Value::Null) == &value;
        if self.image(path).is_none_or(unchanged) {
            return;
        }
        if step {
            self.checkpoint();
        } else {
            self.redo.clear();
        }
        self.node_mut(path).attrs.insert(key.to_owned(), value);
    }

    /// Removes the image; inside a list or a quote an empty paragraph takes its place.
    pub fn remove_image(&mut self, path: &[usize]) {
        let Some((&index, above)) = path.split_last() else {
            return;
        };
        if self.image(path).is_none() {
            return;
        }
        self.checkpoint();
        if above.is_empty() && self.doc.content.len() > 1 {
            self.node_mut(above).content.remove(index);
        } else {
            self.node_mut(above).content[index] = Node::new(Kind::Paragraph);
        }
        self.reselect(self.selection.head.block);
    }

    /// Puts the caret in an empty paragraph right after the image, inserted if there is none.
    pub fn write_after_image(&mut self, path: &[usize]) {
        let Some((&index, above)) = path.split_last() else {
            return;
        };
        let next = node_at(&self.doc, above).content.get(index + 1);
        if next.is_none_or(|next| next.kind != Kind::Paragraph || !next.content.is_empty()) {
            self.insert_paragraph(above, index + 1);
        } else {
            self.leave_image(path, true);
        }
    }

    pub(super) fn insert_paragraph(&mut self, above: &[usize], index: usize) {
        self.checkpoint();
        let mut fresh = above.to_vec();
        fresh.push(index);
        self.node_mut(above)
            .content
            .insert(index, Node::new(Kind::Paragraph));
        let block = self.textblocks().iter().position(|path| *path == fresh);
        self.selection = Selection::caret(Pos {
            block: block.unwrap_or(0),
            offset: 0,
        });
    }

    /// The image right after the caret at the end of its block (`forward`), or right before the
    /// caret at the start of its block.
    #[must_use]
    pub fn image_beside_caret(&self, forward: bool) -> Option<Path> {
        let head = self.selection.head;
        let edge = if forward {
            self.block_len(head.block)
        } else {
            0
        };
        if !self.selection.is_collapsed() || head.offset != edge {
            return None;
        }
        let caret_path = self.path_of(head.block);
        let order = blocks_in_order(&self.doc);
        let at = order.iter().position(|(path, _)| *path == caret_path)?;
        let beside = if forward { at + 1 } else { at.checked_sub(1)? };
        let (path, _) = order.get(beside)?;
        self.image(path).map(|_| path.clone())
    }

    /// Puts the caret in the first text block after the image, or in the last one before it. An
    /// empty line is added above an image that starts the document.
    pub fn leave_image(&mut self, path: &[usize], forward: bool) {
        let blocks = self.textblocks();
        let next = blocks.partition_point(|block| block.as_slice() < path);
        if next == 0
            && !forward
            && let Some((&index, above)) = path.split_last()
        {
            return self.insert_paragraph(above, index);
        }
        let block = if forward {
            next.min(blocks.len() - 1)
        } else {
            next.saturating_sub(1)
        };
        let offset = if block < next {
            self.block_len(block)
        } else {
            0
        };
        self.move_to(Pos { block, offset }, false);
    }

    fn last_pos(&self) -> Pos {
        let block = self.block_count() - 1;
        Pos {
            block,
            offset: self.block_len(block),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::document::{Editor, Node, Pos};

    fn at(markdown: &str, block: usize, offset: usize) -> Editor {
        let mut editor = Editor::new(Node::from_markdown(markdown));
        editor.move_to(Pos { block, offset }, false);
        editor
    }

    #[test]
    fn resim_imlecin_altina_girer_ve_yazi_surer() {
        let mut editor = at("bir\n\niki", 0, 3);
        let path = editor.insert_image("resim:1", "a [b]", None);
        editor.insert_image("resim:2", "", Some(path[0]));
        let text = "bir\n\n![a \\[b\\]](resim:1)\n\n![](resim:2)\n\niki";
        assert_eq!(editor.doc().to_markdown(), text);
        assert_eq!(Node::from_markdown(text).to_markdown(), text);

        let mut editor = at("", 0, 0);
        editor.insert_image("resim:1", "", None);
        editor.insert_text("son");
        assert_eq!(editor.doc().to_markdown(), "![](resim:1)\n\nson");
        editor.undo();
        editor.undo();
        assert_eq!(editor.doc().to_markdown(), "");
    }

    #[test]
    fn sona_eklenen_resim_imleci_yerinden_oynatmaz() {
        let mut editor = at("bir\n\n- iki", 0, 2);
        editor.append_image("resim:1", "a.com");
        editor.append_image("resim:2", "");
        editor.insert_text("X");
        let text = "biXr\n\n- iki\n\n![](resim:1 \"a.com\")\n\n![](resim:2)";
        assert_eq!(editor.doc().to_markdown(), text);
        editor.undo();
        editor.undo();
        let text = "bir\n\n- iki\n\n![](resim:1 \"a.com\")";
        assert_eq!(editor.doc().to_markdown(), text);

        let mut editor = at("", 0, 0);
        editor.append_image("resim:1", "");
        editor.insert_text("son");
        assert_eq!(editor.doc().to_markdown(), "![](resim:1)\n\nson");
    }

    #[test]
    fn alt_yazi_tek_adimda_geri_alinir() {
        let mut editor = at("![x](resim:1)\n\nson", 0, 0);
        for (text, step) in [("Ş", true), ("Şe", false), ("Şema \"1\" \\", false)] {
            editor.set_image_attr(&[0], "title", text, step);
        }
        let text = editor.doc().to_markdown();
        assert_eq!(text, "![x](resim:1 \"Şema \\\"1\\\" \\\\\")\n\nson");
        assert_eq!(Node::from_markdown(&text).to_markdown(), text);
        editor.undo();
        assert_eq!(editor.doc().to_markdown(), "![x](resim:1)\n\nson");
    }

    #[test]
    fn resmin_yanindaki_imlec() {
        let mut editor = at("bir\n\n![](resim:1)\n\niki", 1, 0);
        assert_eq!(editor.image_beside_caret(false), Some(vec![1]));
        assert_eq!(editor.image_beside_caret(true), None);
        editor.leave_image(&[1], false);
        assert_eq!(
            editor.selection().head,
            Pos {
                block: 0,
                offset: 3
            }
        );
        assert_eq!(editor.image_beside_caret(true), Some(vec![1]));
        editor.leave_image(&[1], true);
        assert_eq!(
            editor.selection().head,
            Pos {
                block: 1,
                offset: 0
            }
        );
        editor.write_after_image(&[1]);
        editor.insert_text("ara");
        let text = "bir\n\n![](resim:1)\n\nara\n\niki";
        assert_eq!(editor.doc().to_markdown(), text);
        editor.remove_image(&[1]);
        assert_eq!(editor.doc().to_markdown(), "bir\n\nara\n\niki");
    }

    #[test]
    fn resmin_ustune_ve_altina_yazilir() {
        let mut editor = at("![](resim:1)", 0, 0);
        assert_eq!(editor.doc().to_markdown(), "![](resim:1)");
        editor.insert_text("alt");
        editor.leave_image(&[0], false);
        editor.insert_text("üst");
        assert_eq!(editor.doc().to_markdown(), "üst\n\n![](resim:1)\n\nalt");
    }

    #[test]
    fn secim_resmi_de_siler_ve_yapistirir() {
        let mut editor = at("bir\n\n![](resim:1)\n\niki", 0, 0);
        editor.select_all();
        let copied = editor.selected_markdown().unwrap();
        editor.delete_backward();
        assert_eq!(editor.doc().to_markdown(), "");
        editor.paste_markdown(&copied);
        assert_eq!(editor.doc().to_markdown(), "bir\n\n![](resim:1)\n\niki");
        let mut editor = at("bir", 0, 3);
        editor.paste_markdown("![](resim:1)");
        editor.insert_text("son");
        assert_eq!(editor.doc().to_markdown(), "bir\n\n![](resim:1)\n\nson");
    }
}
