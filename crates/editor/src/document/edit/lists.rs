//! Lists.

use serde_json::{Map, Value};

use crate::document::{Kind, Node};

use super::{
    Editor, Pos, Selection,
    tree::{Path, is_item, node_at},
};

impl Editor {
    // --- Lists ---

    pub(super) fn list_context(&self, block: usize) -> Option<(Path, usize)> {
        let path = self.path_of(block);
        let parent = &path[..path.len() - 1];
        if !is_item(&node_at(&self.doc, parent).kind) {
            return None;
        }
        let list = parent[..parent.len() - 1].to_vec();
        Some((list, parent[parent.len() - 1]))
    }

    /// Turns the selected blocks into a list of the given type, or back into paragraphs if they
    /// all are in one. A new list joins the lists of the same type that it touches.
    pub fn toggle_list(&mut self, kind: Kind) {
        let blocks = self.convertible_blocks();
        if blocks.is_empty() {
            return;
        }
        self.checkpoint();
        let selection = self.selection;
        let remove = blocks.iter().all(|&block| self.is_in_list(block, &kind));
        for block in blocks {
            if self.is_in_list(block, &kind) == remove {
                self.selection = Selection::caret(Pos { block, offset: 0 });
                self.toggle_list_raw(kind.clone());
                if !remove {
                    self.join_lists(block);
                }
            }
        }
        self.selection = Selection {
            anchor: self.clamp(selection.anchor),
            head: self.clamp(selection.head),
        };
    }

    pub(super) fn is_in_list(&self, block: usize, kind: &Kind) -> bool {
        self.list_context(block)
            .is_some_and(|(list, _)| node_at(&self.doc, &list).kind == *kind)
    }

    /// Joins the list of the block with the lists of the same type right before and after it.
    fn join_lists(&mut self, block: usize) {
        let Some((list_path, _)) = self.list_context(block) else {
            return;
        };
        let Some((&index, above)) = list_path.split_last() else {
            return;
        };
        let siblings = &mut self.node_mut(above).content;
        let kind = siblings[index].kind.clone();
        if siblings
            .get(index + 1)
            .is_some_and(|next| next.kind == kind)
        {
            let next = siblings.remove(index + 1);
            siblings[index].content.extend(next.content);
        }
        if index > 0 && siblings[index - 1].kind == kind {
            let list = siblings.remove(index);
            siblings[index - 1].content.extend(list.content);
        }
    }

    pub(super) fn toggle_list_raw(&mut self, kind: Kind) {
        let block = self.selection.head.block;
        let path = self.path_of(block);
        if let Some((list_path, _)) = self.list_context(block) {
            let list_kind = node_at(&self.doc, &list_path).kind.clone();
            if list_kind == kind {
                let list = node_at(&self.doc, &list_path).clone();
                let blocks: Vec<Node> = list
                    .content
                    .into_iter()
                    .flat_map(|item| item.content)
                    .collect();
                let (index, parent) = list_path
                    .split_last()
                    .map_or((0, Vec::new()), |(i, p)| (*i, p.to_vec()));
                let container = self.node_mut(&parent);
                container.content.splice(index..=index, blocks);
                self.end_with_text();
            } else {
                let item_kind = if kind == Kind::TaskList {
                    Kind::TaskItem
                } else {
                    Kind::ListItem
                };
                let list = self.node_mut(&list_path);
                list.kind = kind;
                list.attrs = Map::new();
                for item in &mut list.content {
                    item.kind = item_kind.clone();
                    item.attrs = Map::new();
                    if item_kind == Kind::TaskItem {
                        item.attrs.insert("checked".into(), Value::Bool(false));
                    }
                }
            }
        } else {
            let (index, parent) = path
                .split_last()
                .map_or((0, Vec::new()), |(i, p)| (*i, p.to_vec()));
            let container = self.node_mut(&parent);
            let child = container.content.remove(index);
            let mut item = Node::new(if kind == Kind::TaskList {
                Kind::TaskItem
            } else {
                Kind::ListItem
            });
            if kind == Kind::TaskList {
                item.attrs.insert("checked".into(), Value::Bool(false));
            }
            item.content.push(child);
            let mut list = Node::new(kind);
            list.content.push(item);
            container.content.insert(index, list);
        }
        let len = self.block_len(block.min(self.block_count() - 1));
        self.selection = Selection::caret(Pos {
            block: block.min(self.block_count() - 1),
            offset: self.selection.head.offset.min(len),
        });
    }

    /// Checks or unchecks the task of the current block.
    pub fn toggle_task_checked(&mut self) {
        let block = self.selection.head.block;
        let path = self.path_of(block);
        let item_path = &path[..path.len() - 1];
        if node_at(&self.doc, item_path).kind != Kind::TaskItem {
            return;
        }
        self.checkpoint();
        let item = self.node_mut(item_path);
        let checked = item
            .attrs
            .get("checked")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        item.attrs.insert("checked".into(), Value::Bool(!checked));
    }

    /// Nests the current item inside the previous one.
    pub fn indent(&mut self) {
        let block = self.selection.head.block;
        let Some((list_path, item_index)) = self.list_context(block) else {
            return;
        };
        if item_index == 0 {
            return;
        }
        self.checkpoint();
        let list = self.node_mut(&list_path);
        let item = list.content.remove(item_index);
        let list_kind = list.kind.clone();
        let list_attrs = list.attrs.clone();
        let previous = &mut list.content[item_index - 1];
        if previous
            .content
            .last()
            .is_none_or(|last| last.kind != list_kind)
        {
            let mut sub = Node::new(list_kind);
            sub.attrs = list_attrs;
            previous.content.push(sub);
        }
        if let Some(sub) = previous.content.last_mut() {
            sub.content.push(item);
        }
        self.reselect(block);
    }

    /// Moves the current item out of a nested list, right after its parent. The items below it
    /// become its children, so that the order of the lines does not change.
    pub fn outdent(&mut self) {
        if self.outer_list(self.selection.head.block).is_some() {
            self.checkpoint();
            self.outdent_inner();
        }
    }

    /// Path of the list around the one holding the block, if it is nested.
    pub(super) fn outer_list(&self, block: usize) -> Option<Vec<usize>> {
        let (list_path, _) = self.list_context(block)?;
        let (_, item_path) = list_path.split_last()?;
        if !is_item(&node_at(&self.doc, item_path).kind) {
            return None;
        }
        item_path.split_last().map(|(_, above)| above.to_vec())
    }

    pub(super) fn outdent_inner(&mut self) {
        let block = self.selection.head.block;
        let Some((list_path, item_index)) = self.list_context(block) else {
            return;
        };
        let Some(outer_list_path) = list_path
            .split_last()
            .filter(|(_, above)| is_item(&node_at(&self.doc, above).kind))
            .map(|(_, above)| above.to_vec())
        else {
            return;
        };
        let outer_item_kind = node_at(&self.doc, &outer_list_path).kind.clone();
        let outer_item_index = outer_list_path[outer_list_path.len() - 1];
        let outer_list_path = outer_list_path[..outer_list_path.len() - 1].to_vec();
        let list = self.node_mut(&list_path);
        let following: Vec<Node> = list.content.drain(item_index + 1..).collect();
        let mut item = list.content.remove(item_index);
        if !following.is_empty() {
            match item.content.last_mut() {
                Some(last) if last.kind == list.kind => last.content.extend(following),
                _ => {
                    let mut sub = Node::new(list.kind.clone());
                    sub.attrs.clone_from(&list.attrs);
                    sub.content = following;
                    item.content.push(sub);
                }
            }
        }
        // The item takes the kind of its new list.
        if item.kind != outer_item_kind {
            item.attrs.remove("checked");
            if outer_item_kind == Kind::TaskItem {
                item.attrs.insert("checked".into(), Value::Bool(false));
            }
            item.kind = outer_item_kind;
        }
        let emptied = list.content.is_empty();
        if emptied {
            let (removed, above) = list_path
                .split_last()
                .map_or((0, Vec::new()), |(i, p)| (*i, p.to_vec()));
            self.node_mut(&above).content.remove(removed);
        }
        self.node_mut(&outer_list_path)
            .content
            .insert(outer_item_index + 1, item);
        self.reselect(block);
    }

    /// Whether the block is the first one of a list item or of a quote.
    pub(super) fn is_liftable(&self, block: usize) -> bool {
        let path = self.path_of(block);
        let Some((0, parent)) = path.split_last() else {
            return false;
        };
        let kind = &node_at(&self.doc, parent).kind;
        is_item(kind) || *kind == Kind::Blockquote
    }

    /// Removes the bullet, the task box or the quote bar of a block, keeping the order of the
    /// lines. An item of a nested list goes to the outer one.
    pub(super) fn lift_block(&mut self, block: usize) {
        let path = self.path_of(block);
        let parent = &path[..path.len() - 1];
        let mut lifted = Vec::new();
        let outer = if node_at(&self.doc, parent).kind == Kind::Blockquote {
            let mut before = node_at(&self.doc, parent).clone();
            let mut after = before.clone();
            after.content = before.content.split_off(path[path.len() - 1] + 1);
            let child = before.content.pop();
            let quote = |quote: Node| (!quote.content.is_empty()).then_some(quote);
            lifted.extend(quote(before).into_iter().chain(child).chain(quote(after)));
            parent
        } else if !self.is_liftable(block) {
            return;
        } else if self.outer_list(block).is_some() {
            self.outdent_inner();
            return;
        } else {
            let (item_index, list_path) = (parent[parent.len() - 1], &parent[..parent.len() - 1]);
            let mut before = node_at(&self.doc, list_path).clone();
            let mut after = before.clone();
            after.content = before.content.split_off(item_index + 1);
            let item = before.content.pop();
            if !before.content.is_empty() {
                lifted.push(before);
            }
            lifted.extend(item.into_iter().flat_map(|item| item.content));
            if !after.content.is_empty() {
                match lifted.last_mut() {
                    Some(last) if last.kind == after.kind => last.content.extend(after.content),
                    _ => lifted.push(after),
                }
            }
            list_path
        };
        if let Some((index, above)) = outer.split_last() {
            let container = self.node_mut(above);
            container.content.splice(index..=index, lifted);
        }
        self.end_with_text();
        self.reselect(block);
    }

    pub(super) fn reselect(&mut self, block: usize) {
        let block = block.min(self.block_count() - 1);
        let offset = self.selection.head.offset.min(self.block_len(block));
        self.selection = Selection::caret(Pos { block, offset });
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
    fn bos_ic_maddede_enter_ust_listeye_cikar() {
        let mut editor = at("- bir\n  - iki", 1, 3);
        editor.split_block();
        editor.split_block();
        editor.insert_text("üç");
        assert_eq!(editor.doc().to_markdown(), "- bir\n  - iki\n- üç");
    }

    #[test]
    fn satir_basinda_geri_silme_isareti_kaldirir() {
        for (before, block, after) in [
            ("- bir", 0, "bir"),
            ("- bir\n- iki\n- üç", 1, "- bir\n\niki\n\n- üç"),
            ("- bir\n  - iki", 1, "- bir\n- iki"),
            ("> bir\n>\n> iki", 0, "bir\n\n> iki"),
            ("bir\n\n- [x] iki", 1, "bir\n\niki"),
        ] {
            let mut editor = at(before, block, 0);
            editor.delete_backward();
            assert_eq!(editor.doc().to_markdown(), after);
            assert_eq!(editor.selection().head, Pos { block, offset: 0 });
            editor.undo();
            assert_eq!(editor.doc().to_markdown(), before);
        }
    }

    #[test]
    fn bos_satirda_enter_alintidan_cikar() {
        let mut editor = at("> bir\n>\n> iki", 0, 3);
        editor.split_block();
        editor.split_block();
        editor.insert_text("ara");
        assert_eq!(editor.doc().to_markdown(), "> bir\n\nara\n\n> iki");
    }

    #[test]
    fn disari_alinan_madde_sirasini_korur() {
        let mut editor = at("- [ ] bir\n  - iki\n  - üç\n  - dört", 2, 0);
        editor.outdent();
        assert_eq!(
            editor.doc().to_markdown(),
            "- [ ] bir\n  - iki\n- [ ] üç\n  - dört"
        );
        assert_eq!(editor.selection().head.block, 2);
    }
}
