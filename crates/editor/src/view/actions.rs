//! Keyboard actions: navigation, editing, clipboard.

use gpui::{ClipboardItem, Context, Pixels, TextLayout, Window, point};
/// Clipboard metadata marking Markdown copied by an editor.
pub(super) const MARKDOWN: &str = "gpui-editor-markdown";

use crate::document::{
    Editor, Format, Kind, MarkKind, Pos, Selection, TableEdit, TableTemplate, looks_like_markdown,
};

use crate::keys;

use super::{EditorEvent, EditorView, images::copied_images};

/// Whether the whole text is a web or mail address.
fn is_address(text: &str) -> bool {
    ["https://", "http://", "mailto:"].iter().any(|scheme| {
        text.strip_prefix(scheme)
            .is_some_and(|rest| !rest.is_empty())
    }) && !text.contains(|c: char| c.is_whitespace() || matches!(c, '<' | '>'))
}

impl EditorView {
    // --- Actions: navigation ---

    pub(super) fn nav(&mut self, cx: &mut Context<Self>, run: impl FnOnce(&mut Editor)) {
        run(&mut self.editor);
        self.goal_x = None;
        self.row_start = None;
        self.caret_moved();
        self.sync_slash();
        self.sync_mention(cx);
        cx.notify();
    }

    pub(crate) fn on_left(&mut self, _: &keys::Left, _: &mut Window, cx: &mut Context<Self>) {
        if self.step_from_image(false, cx) || self.select_image_beside(false, cx) {
            return;
        }
        self.nav(cx, |e| e.move_left(false));
    }

    pub(crate) fn on_right(&mut self, _: &keys::Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.step_from_image(true, cx) || self.select_image_beside(true, cx) {
            return;
        }
        self.nav(cx, |e| e.move_right(false));
    }

    pub(crate) fn on_select_left(
        &mut self,
        _: &keys::SelectLeft,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_left(true));
    }

    pub(crate) fn on_select_right(
        &mut self,
        _: &keys::SelectRight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_right(true));
    }

    pub(crate) fn on_word_left(
        &mut self,
        _: &keys::WordLeft,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_word_left(false));
    }

    pub(crate) fn on_word_right(
        &mut self,
        _: &keys::WordRight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_word_right(false));
    }

    pub(crate) fn on_select_word_left(
        &mut self,
        _: &keys::SelectWordLeft,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_word_left(true));
    }

    pub(crate) fn on_select_word_right(
        &mut self,
        _: &keys::SelectWordRight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_word_right(true));
    }

    /// Moves to the start or the end of the visual line holding the caret.
    fn move_to_row_edge(&mut self, end: bool, extend: bool, cx: &mut Context<Self>) {
        if let Some(edge) = self.row_edge(end) {
            self.move_to_point(edge, extend);
            let row_start = self.row_start;
            self.nav(cx, |_| {});
            self.row_start = row_start;
        } else if end {
            // Not painted since the last change: the whole block counts as the line.
            self.nav(cx, |e| e.move_to_block_end(extend));
        } else {
            self.nav(cx, |e| e.move_to_block_start(extend));
        }
    }

    pub(crate) fn on_home(&mut self, _: &keys::Home, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to_row_edge(false, false, cx);
    }

    pub(crate) fn on_end(&mut self, _: &keys::End, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to_row_edge(true, false, cx);
    }

    pub(crate) fn on_select_home(
        &mut self,
        _: &keys::SelectHome,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to_row_edge(false, true, cx);
    }

    pub(crate) fn on_select_end(
        &mut self,
        _: &keys::SelectEnd,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to_row_edge(true, true, cx);
    }

    pub(crate) fn on_doc_start(
        &mut self,
        _: &keys::DocStart,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_to_doc_start(false));
    }

    pub(crate) fn on_doc_end(&mut self, _: &keys::DocEnd, _: &mut Window, cx: &mut Context<Self>) {
        self.nav(cx, |e| e.move_to_doc_end(false));
    }

    pub(crate) fn on_select_doc_start(
        &mut self,
        _: &keys::SelectDocStart,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_to_doc_start(true));
    }

    pub(crate) fn on_select_doc_end(
        &mut self,
        _: &keys::SelectDocEnd,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, |e| e.move_to_doc_end(true));
    }

    pub(crate) fn on_select_all(
        &mut self,
        _: &keys::SelectAll,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav(cx, Editor::select_all);
    }

    /// Moves one visual line up or down, keeping the starting column.
    pub(super) fn vertical(&mut self, direction: f32, extend: bool, cx: &mut Context<Self>) {
        let head = self.editor.selection().head;
        let Some(origin) = self.caret_point(head) else {
            return;
        };
        let Some(layout) = self.layouts[head.block].clone() else {
            return;
        };
        let line = layout.line_height();
        let x = *self.goal_x.get_or_insert(origin.x);
        let target = point(x, origin.y + line / 2.0 + line * direction);
        let at_edge =
            (direction < 0.0 && head.block == 0 && origin.y - layout.bounds().top() < line / 2.0)
                || (direction > 0.0
                    && head.block + 1 == self.layouts.len()
                    && layout.bounds().bottom() - origin.y < line * 1.5);
        let goal = self.goal_x;
        let bounds = layout.bounds();
        let down = direction > 0.0;
        // Another cell may be as close as the one below: the column decides, not the distance.
        let leaves_cell = self.editor.cell_place(head.block).is_some()
            && if down {
                bounds.bottom() - origin.y < line * 1.5
            } else {
                origin.y - bounds.top() < line / 2.0
            };
        if leaves_cell {
            self.leave_cell(down, extend, x, cx);
        } else if at_edge {
            self.row_start = None;
            if direction < 0.0 {
                self.editor.move_to_doc_start(extend);
            } else {
                self.editor.move_to_doc_end(extend);
            }
        } else {
            self.move_to_point(target, extend);
        }
        self.goal_x = goal;
        self.caret_moved();
        self.sync_slash();
        self.sync_mention(cx);
        cx.notify();
    }

    /// Moves the caret from a cell to the text under or over it, keeping the column.
    fn leave_cell(&mut self, down: bool, extend: bool, x: Pixels, cx: &mut Context<Self>) {
        let head = self.editor.selection().head;
        self.row_start = None;
        let Some(next) = self.editor.block_beside_cell(head.block, down) else {
            match (down, extend) {
                (false, true) => self.editor.move_to_doc_start(true),
                (false, false) => self.edit(cx, Editor::write_above_table),
                (true, _) => {}
            }
            return;
        };
        match self.layouts.get(next).and_then(Option::as_ref) {
            Some(layout) => {
                let (bounds, half) = (layout.bounds(), layout.line_height() / 2.0);
                let y = if down {
                    bounds.top() + half
                } else {
                    bounds.bottom() - half
                };
                self.move_to_point(point(x, y), extend);
            }
            None => self.editor.move_to(
                Pos {
                    block: next,
                    offset: 0,
                },
                extend,
            ),
        }
    }

    /// Moves the caret by one "page" (visible height minus one line), keeping the column.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub(super) fn page(&mut self, direction: f32, extend: bool, cx: &mut Context<Self>) {
        let head = self.editor.selection().head;
        let Some(line) = self
            .layouts
            .get(head.block)
            .and_then(Option::as_ref)
            .map(TextLayout::line_height)
        else {
            return;
        };
        let lines = (self.scroll.bounds().size.height / line).floor().max(2.0) - 1.0;
        for _ in 0..(lines as usize) {
            self.vertical(direction, extend, cx);
        }
    }

    pub(crate) fn on_page_up(&mut self, _: &keys::PageUp, _: &mut Window, cx: &mut Context<Self>) {
        self.page(-1.0, false, cx);
    }

    pub(crate) fn on_page_down(
        &mut self,
        _: &keys::PageDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.page(1.0, false, cx);
    }

    pub(crate) fn on_select_page_up(
        &mut self,
        _: &keys::SelectPageUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.page(-1.0, true, cx);
    }

    pub(crate) fn on_select_page_down(
        &mut self,
        _: &keys::SelectPageDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.page(1.0, true, cx);
    }

    pub(crate) fn on_up(&mut self, _: &keys::Up, _: &mut Window, cx: &mut Context<Self>) {
        if self.slash_step(-1, cx) || self.mention_step(-1, cx) || self.step_from_image(false, cx) {
            return;
        }
        self.vertical(-1.0, false, cx);
    }

    pub(crate) fn on_down(&mut self, _: &keys::Down, _: &mut Window, cx: &mut Context<Self>) {
        if self.slash_step(1, cx) || self.mention_step(1, cx) || self.step_from_image(true, cx) {
            return;
        }
        self.vertical(1.0, false, cx);
    }

    pub(crate) fn on_select_up(
        &mut self,
        _: &keys::SelectUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.vertical(-1.0, true, cx);
    }

    pub(crate) fn on_select_down(
        &mut self,
        _: &keys::SelectDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.vertical(1.0, true, cx);
    }

    // --- Actions: editing ---

    pub(super) fn edit(&mut self, cx: &mut Context<Self>, run: impl FnOnce(&mut Editor)) {
        if self.image.is_some() {
            // The selection is an image, not the text `run` would change.
            return;
        }
        let before = self.editor.revision();
        run(&mut self.editor);
        self.marked = None;
        if self.editor.revision() == before {
            // Nothing changed (undo with no history, blocked deletion): only the caret may move.
            self.nav(cx, |_| {});
        } else {
            self.changed(cx);
        }
    }

    pub(crate) fn on_backspace(
        &mut self,
        _: &keys::Backspace,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_or_select_image(false, cx);
    }

    /// Deletes the selected image, or the text beside the caret. Where an image keeps the caret
    /// from deleting anything, selects it.
    fn delete_or_select_image(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self.remove_image(cx) {
            return;
        }
        let before = self.editor.revision();
        self.edit(
            cx,
            if forward {
                Editor::delete_forward
            } else {
                Editor::delete_backward
            },
        );
        if self.editor.revision() == before {
            self.select_image_beside(forward, cx);
        }
    }

    pub(crate) fn on_delete(&mut self, _: &keys::Delete, _: &mut Window, cx: &mut Context<Self>) {
        self.delete_or_select_image(true, cx);
    }

    /// Deletes the selection, or what `extend` adds to the caret. At the start of a block it is a
    /// plain backspace, which knows how to join blocks.
    fn delete_back(&mut self, cx: &mut Context<Self>, extend: impl FnOnce(&mut Editor)) {
        self.edit(cx, |editor| {
            let selection = editor.selection();
            if selection.is_collapsed() && selection.head.offset > 0 {
                extend(editor);
            }
            editor.delete_backward();
        });
    }

    pub(crate) fn on_delete_word_left(
        &mut self,
        _: &keys::DeleteWordLeft,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_back(cx, |e| e.move_word_left(true));
    }

    pub(crate) fn on_delete_word_right(
        &mut self,
        _: &keys::DeleteWordRight,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |editor| {
            let selection = editor.selection();
            let head = selection.head;
            if selection.is_collapsed() && head.offset < editor.block_len(head.block) {
                editor.move_word_right(true);
            }
            editor.delete_forward();
        });
    }

    pub(crate) fn on_delete_to_line_start(
        &mut self,
        _: &keys::DeleteToLineStart,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = self.row_edge(false).and_then(|edge| self.hit_test(edge));
        self.delete_back(cx, |e| match start {
            Some(start) => e.move_to(start, true),
            None => e.move_to_block_start(true),
        });
    }

    pub(crate) fn on_enter(&mut self, _: &keys::Enter, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_image().is_some_and(|image| image.cropping) {
            self.finish_crop(true, cx);
            return;
        }
        if self.write_after_image(cx) {
            return;
        }
        if let Some(slash) = self.slash
            && !self.slash_items().is_empty()
        {
            self.run_slash(slash.selected, cx);
            return;
        }
        if let Some(menu) = self.mention
            && !self.mention_items.is_empty()
        {
            self.run_mention(menu.selected, cx);
            return;
        }
        self.slash = None;
        self.mention = None;
        self.edit(cx, Editor::split_block);
    }

    pub(crate) fn on_hard_break(
        &mut self,
        _: &keys::HardBreak,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, Editor::insert_hard_break);
    }

    pub(crate) fn on_indent(&mut self, _: &keys::Indent, _: &mut Window, cx: &mut Context<Self>) {
        if self.editor.in_table() {
            self.edit(cx, Editor::next_cell);
        } else {
            self.edit(cx, Editor::indent);
        }
    }

    pub(crate) fn on_outdent(&mut self, _: &keys::Outdent, _: &mut Window, cx: &mut Context<Self>) {
        if self.editor.in_table() {
            self.edit(cx, Editor::previous_cell);
        } else {
            self.edit(cx, Editor::outdent);
        }
    }

    /// Whether the caret is in a table.
    #[must_use]
    pub fn in_table(&self) -> bool {
        self.image.is_none() && self.editor.in_table()
    }

    /// Whether the change applies to the table holding the caret.
    #[must_use]
    pub fn can_edit_table(&self, edit: TableEdit) -> bool {
        self.image.is_none() && self.editor.can_edit_table(edit)
    }

    /// Changes the table holding the caret and goes on editing: for a toolbar or a menu.
    pub fn edit_table(&mut self, edit: TableEdit, window: &mut Window, cx: &mut Context<Self>) {
        self.focus(window, cx);
        self.edit(cx, |e| e.edit_table(edit));
    }

    /// Inserts a table under the caret and goes on editing in it.
    pub fn insert_table(
        &mut self,
        template: TableTemplate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus(window, cx);
        self.edit(cx, |e| e.insert_table(template));
    }

    pub(crate) fn on_undo(&mut self, _: &keys::Undo, _: &mut Window, cx: &mut Context<Self>) {
        self.travel(cx, Editor::undo);
    }

    pub(crate) fn on_redo(&mut self, _: &keys::Redo, _: &mut Window, cx: &mut Context<Self>) {
        self.travel(cx, Editor::redo);
    }

    /// Whether the whole selection has the format.
    #[must_use]
    pub fn has_format(&self, format: &Format) -> bool {
        self.editor.has_format(format)
    }

    /// Turns the format on or off for the selection and goes on editing: for a toolbar.
    pub fn toggle_format(&mut self, format: &Format, window: &mut Window, cx: &mut Context<Self>) {
        self.focus(window, cx);
        self.edit(cx, |e| e.toggle_format(format));
    }

    pub(crate) fn on_bold(&mut self, _: &keys::Bold, _: &mut Window, cx: &mut Context<Self>) {
        self.edit(cx, |e| e.toggle_mark(MarkKind::Bold));
    }

    pub(crate) fn on_italic(&mut self, _: &keys::Italic, _: &mut Window, cx: &mut Context<Self>) {
        self.edit(cx, |e| e.toggle_mark(MarkKind::Italic));
    }

    pub(crate) fn on_underline(
        &mut self,
        _: &keys::Underline,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |e| e.toggle_mark(MarkKind::Underline));
    }

    pub(crate) fn on_strike(&mut self, _: &keys::Strike, _: &mut Window, cx: &mut Context<Self>) {
        self.edit(cx, |e| e.toggle_mark(MarkKind::Strike));
    }

    pub(crate) fn on_code(&mut self, _: &keys::Code, _: &mut Window, cx: &mut Context<Self>) {
        self.edit(cx, |e| e.toggle_mark(MarkKind::Code));
    }

    pub(crate) fn on_heading1(
        &mut self,
        _: &keys::Heading1,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |e| e.toggle_heading(1));
    }

    pub(crate) fn on_heading2(
        &mut self,
        _: &keys::Heading2,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |e| e.toggle_heading(2));
    }

    pub(crate) fn on_heading3(
        &mut self,
        _: &keys::Heading3,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |e| e.toggle_heading(3));
    }

    pub(crate) fn on_code_block(
        &mut self,
        _: &keys::CodeBlock,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, Editor::toggle_code_block);
    }

    pub(crate) fn on_bullet_list(
        &mut self,
        _: &keys::BulletList,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |e| e.toggle_list(Kind::BulletList));
    }

    pub(crate) fn on_ordered_list(
        &mut self,
        _: &keys::OrderedList,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |e| e.toggle_list(Kind::OrderedList));
    }

    pub(crate) fn on_task_list(
        &mut self,
        _: &keys::TaskList,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |e| e.toggle_list(Kind::TaskList));
    }

    pub(crate) fn on_toggle_task(
        &mut self,
        _: &keys::ToggleTask,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, Editor::toggle_task_checked);
    }

    pub(crate) fn toggle_task_at(&mut self, block: usize, cx: &mut Context<Self>) {
        self.take_image(cx);
        self.edit(cx, |e| {
            e.set_selection(Selection::caret(Pos { block, offset: 0 }));
            e.toggle_task_checked();
        });
    }

    // --- Clipboard ---

    /// Puts the selection on the clipboard: Markdown when plain text would lose formatting.
    fn copy_selection(&mut self, cx: &mut Context<Self>) {
        if self.copy_image(cx) {
            return;
        }
        if let Some(markdown) = self.image_markdown() {
            let item = ClipboardItem::new_string_with_metadata(markdown, MARKDOWN.into());
            self.write_to_clipboard(item, cx);
            return;
        }
        if self.editor.selection().is_collapsed() {
            return;
        }
        let item = match self.editor.selected_markdown() {
            Some(markdown) => ClipboardItem::new_string_with_metadata(markdown, MARKDOWN.into()),
            None => ClipboardItem::new_string(self.editor.selected_text()),
        };
        self.write_to_clipboard(item, cx);
    }

    pub(crate) fn on_copy(&mut self, _: &keys::Copy, _: &mut Window, cx: &mut Context<Self>) {
        self.copy_selection(cx);
    }

    pub(crate) fn on_cut(&mut self, _: &keys::Cut, _: &mut Window, cx: &mut Context<Self>) {
        if self.image.is_some() {
            self.copy_selection(cx);
            self.remove_image(cx);
        } else if !self.editor.selection().is_collapsed() {
            self.copy_selection(cx);
            self.edit(cx, Editor::delete_backward);
        }
    }

    /// Pastes the clipboard; `raw` never interprets it as Markdown. An address becomes a link, on
    /// the selected text if there is some.
    fn paste(&mut self, raw: bool, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else {
            return;
        };
        if let Some(markdown) = self.copied_image(&item, cx) {
            self.write_after_image(cx);
            self.edit(cx, |e| e.paste_markdown(&markdown));
            return;
        }
        let images = copied_images(&item);
        if !images.is_empty() {
            cx.emit(EditorEvent::ImagesGiven(images));
            return;
        }
        let Some(text) = item.text() else {
            return;
        };
        self.write_after_image(cx);
        let text = text.replace("\r\n", "\n");
        let line = text.trim();
        let in_code = {
            let block = self.editor.selection().start().block;
            self.editor.block_kind(block) == Kind::CodeBlock
        };
        if !raw && !in_code && is_address(line) {
            self.edit(cx, |e| {
                if e.selection().is_collapsed() {
                    e.paste_markdown(&format!("<{line}>"));
                } else {
                    e.set_link(Some(line));
                }
            });
            return;
        }
        let named_link = line.starts_with('[')
            && line.ends_with(')')
            && line.contains("](")
            && !line.contains('\n');
        let own = item.metadata().is_some_and(|metadata| metadata == MARKDOWN)
            || self.copied_markdown == item.text();
        if !raw && (own || named_link || looks_like_markdown(&text)) {
            self.edit(cx, |e| e.paste_markdown(&text));
        } else {
            self.edit(cx, |e| e.insert_text(&text));
        }
    }

    pub(crate) fn on_paste(&mut self, _: &keys::Paste, _: &mut Window, cx: &mut Context<Self>) {
        self.paste(false, cx);
    }

    pub(crate) fn on_paste_plain(
        &mut self,
        _: &keys::PastePlain,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.paste(true, cx);
    }
}
