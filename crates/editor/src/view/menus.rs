//! The `/` menu and the `[[` mention menu.

use crate::document::{BlockCommand, Kind, Pos, TableTemplate};
use gpui::{Context, SharedString, Window};

use crate::keys;

use super::{EditorEvent, EditorView, EmbedCard, MentionItem, MentionMenu, SLASH_COMMANDS, Slash};

/// Lowercase without spaces and Turkish marks, so that `/baslik1` and `/BAŞLIK1` both find
/// "Başlık 1".
fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| *c != '\u{307}' && !c.is_whitespace())
        .map(|c| match c {
            'ı' => 'i',
            'ş' => 's',
            'ğ' => 'g',
            'ü' => 'u',
            'ö' => 'o',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

impl EditorView {
    // --- `/` menu ---

    /// Text typed after the `/` (menu filter).
    pub(super) fn slash_query(&self) -> Option<String> {
        let slash = self.slash?;
        let head = self.editor.selection().head;
        let text = self.editor.block_text(slash.block);
        let chars: Vec<char> = text.chars().collect();
        (head.block == slash.block
            && head.offset > slash.start
            && chars.get(slash.start) == Some(&'/'))
        .then(|| {
            chars[slash.start + 1..head.offset.min(chars.len())]
                .iter()
                .collect()
        })
    }

    /// Commands matching the filter.
    pub(crate) fn slash_items(&self) -> Vec<(SharedString, BlockCommand)> {
        let query = plain(&self.slash_query().unwrap_or_default());
        SLASH_COMMANDS
            .iter()
            .filter(|(_, command)| match command {
                BlockCommand::Image | BlockCommand::Drawing => self.offers_images,
                // The ready tables show up once their name is being typed: the menu stays short.
                BlockCommand::Table(template) => {
                    !query.is_empty() || *template == TableTemplate::Blank
                }
                _ => true,
            })
            .map(|(keywords, command)| (keywords, self.labels.command(*command), *command))
            .filter(|(keywords, label, _)| {
                plain(label).contains(&query) || keywords.contains(query.as_str())
            })
            .map(|(_, label, command)| (label, command))
            .collect()
    }

    /// Labels of the offered commands (tests and integrations).
    #[must_use]
    #[cfg(feature = "test-support")]
    pub fn slash_items_for_tests(&self) -> Vec<String> {
        self.slash_items()
            .into_iter()
            .map(|(label, _)| label.to_string())
            .collect()
    }

    /// Whether the `/` menu is open.
    #[must_use]
    pub fn slash_open(&self) -> bool {
        self.slash.is_some()
    }

    /// Closes the menu once it no longer applies (caret moved away, space typed, `/` deleted).
    pub(super) fn sync_slash(&mut self) {
        let Some(mut slash) = self.slash else { return };
        match self.slash_query() {
            Some(query) if !query.contains(char::is_whitespace) => {
                slash.selected = slash
                    .selected
                    .min(self.slash_items().len().saturating_sub(1));
                self.slash = Some(slash);
            }
            _ => self.slash = None,
        }
    }

    /// Opens the menu when a `/` was just typed at the start of a word (outside code blocks and
    /// tables, where no block can be inserted).
    pub(super) fn maybe_open_slash(&mut self) {
        let selection = self.editor.selection();
        let head = selection.head;
        if !selection.is_collapsed()
            || head.offset == 0
            || matches!(
                self.editor.block_kind(head.block),
                Kind::CodeBlock | Kind::TableCell
            )
        {
            return;
        }
        let chars: Vec<char> = self.editor.block_text(head.block).chars().collect();
        let start = head.offset - 1;
        let after_space = start == 0 || chars.get(start - 1).is_some_and(|c| c.is_whitespace());
        if chars.get(start) == Some(&'/') && after_space {
            self.menu_at = None;
            self.slash = Some(Slash {
                block: head.block,
                start,
                selected: 0,
            });
        }
    }

    /// Applies menu command `index`: removes `/filter` then converts the block.
    pub(crate) fn run_slash(&mut self, index: usize, cx: &mut Context<Self>) {
        let (Some(slash), Some((_, command))) =
            (self.slash, self.slash_items().get(index).cloned())
        else {
            return;
        };
        let head = self.editor.selection().head;
        // Everything up to the caret is replaced: it must still be in the text after the `/`.
        let valid = self.slash_query().is_some();
        self.slash = None;
        if !valid {
            return;
        }
        self.editor.replace_range_with_block(
            Pos {
                block: slash.block,
                offset: slash.start,
            },
            head,
            command,
        );
        self.marked = None;
        self.changed(cx);
        match command {
            BlockCommand::Image => cx.emit(EditorEvent::ImageWanted),
            BlockCommand::Drawing => cx.emit(EditorEvent::DrawingWanted),
            _ => {}
        }
    }

    pub(crate) fn on_cancel(&mut self, _: &keys::Cancel, _: &mut Window, cx: &mut Context<Self>) {
        if self.close_menus() {
            cx.notify();
        } else if !self.cancel_image(cx) {
            // Nothing to close here: let the application react to Escape.
            cx.propagate();
        }
    }

    /// Closes both menus; `false` if none was showing.
    pub(crate) fn close_menus(&mut self) -> bool {
        let showing = self.slash_open() || self.mention_open();
        self.slash = None;
        self.mention = None;
        self.mention_items.clear();
        showing
    }

    /// Text position the open menu belongs to: just after the `/` or the `[[`.
    fn menu_pos(&self) -> Option<Pos> {
        let slash = self.slash.map(|slash| (slash.block, slash.start + 1));
        let mention = self.mention.map(|menu| (menu.block, menu.start + 2));
        slash
            .or(mention)
            .map(|(block, offset)| Pos { block, offset })
    }

    /// Finds where the open menu goes, relative to its block, once the text is laid out. Returns
    /// true if that changed.
    pub(crate) fn place_menu(&mut self) -> bool {
        let at = self.menu_pos().and_then(|pos| {
            let origin = self.layouts.get(pos.block)?.as_ref()?.bounds().origin;
            Some(self.caret_point(pos)? - origin)
        });
        std::mem::replace(&mut self.menu_at, at) != at
    }

    /// Moves the selected menu row; `false` if the menu is not open.
    pub(super) fn slash_step(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        let count = self.slash_items().len();
        let Some(slash) = self.slash.as_mut() else {
            return false;
        };
        if count == 0 {
            return false;
        }
        slash.selected = slash.selected.saturating_add_signed(delta).min(count - 1);
        cx.notify();
        true
    }

    // --- `[[` menu ---

    /// Text typed after `[[`, as long as the menu still applies.
    pub(super) fn mention_query_now(&self) -> Option<String> {
        let menu = self.mention?;
        let head = self.editor.selection().head;
        let chars: Vec<char> = self.editor.block_text(menu.block).chars().collect();
        let opened = head.block == menu.block
            && head.offset >= menu.start + 2
            && chars.get(menu.start) == Some(&'[')
            && chars.get(menu.start + 1) == Some(&'[');
        let query: String = chars
            .get(menu.start + 2..head.offset.min(chars.len()))?
            .iter()
            .collect();
        (opened && !query.contains([']', '\n']) && query.chars().count() <= 80).then_some(query)
    }

    /// Opens the menu when `[[` was just typed (outside code blocks).
    pub(super) fn maybe_open_mention(&mut self) {
        let selection = self.editor.selection();
        let head = selection.head;
        if !selection.is_collapsed()
            || head.offset < 2
            || self.editor.block_kind(head.block) == Kind::CodeBlock
        {
            return;
        }
        let chars: Vec<char> = self.editor.block_text(head.block).chars().collect();
        if chars.get(head.offset - 2) == Some(&'[') && chars.get(head.offset - 1) == Some(&'[') {
            self.menu_at = None;
            self.mention = Some(MentionMenu {
                block: head.block,
                start: head.offset - 2,
                selected: 0,
            });
            self.mention_items.clear();
            self.mention_query = "\u{0}".into();
        }
    }

    /// Closes the menu when out of context; otherwise reports the new query to the application.
    pub(super) fn sync_mention(&mut self, cx: &mut Context<Self>) {
        if self.mention.is_none() {
            return;
        }
        if let Some(query) = self.mention_query_now() {
            if query != self.mention_query {
                self.mention_query.clone_from(&query);
                if let Some(menu) = self.mention.as_mut() {
                    menu.selected = 0;
                }
                cx.emit(EditorEvent::MentionQuery(query));
            }
        } else {
            self.mention = None;
            self.mention_items.clear();
        }
    }

    /// Targets to offer in the `[[` menu (response to [`EditorEvent::MentionQuery`]).
    pub fn set_mention_items(&mut self, items: Vec<MentionItem>, cx: &mut Context<Self>) {
        if self.mention.is_some() {
            self.mention_items = items;
            if let Some(menu) = self.mention.as_mut() {
                menu.selected = menu
                    .selected
                    .min(self.mention_items.len().saturating_sub(1));
            }
            cx.notify();
        }
    }

    /// Previews to show in place of unknown blocks that carry a `viewId` attribute.
    pub fn set_embeds(
        &mut self,
        embeds: std::collections::HashMap<String, EmbedCard>,
        cx: &mut Context<Self>,
    ) {
        self.embeds = embeds;
        self.heights.borrow_mut().clear();
        cx.notify();
    }

    /// Whether the `[[` menu is showing: only once the application gave it items.
    #[must_use]
    pub fn mention_open(&self) -> bool {
        self.mention.is_some() && !self.mention_items.is_empty()
    }

    /// Inserts menu target `index` in place of `[[query`.
    pub(crate) fn run_mention(&mut self, index: usize, cx: &mut Context<Self>) {
        let (Some(menu), Some(item)) = (self.mention, self.mention_items.get(index).cloned())
        else {
            return;
        };
        let head = self.editor.selection().head;
        self.mention = None;
        self.mention_items.clear();
        self.editor.insert_mention(
            Pos {
                block: menu.block,
                offset: menu.start,
            },
            head,
            &item.id,
            &item.title,
        );
        self.marked = None;
        self.changed(cx);
    }

    pub(super) fn mention_step(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        let count = self.mention_items.len();
        let Some(menu) = self.mention.as_mut() else {
            return false;
        };
        if count == 0 {
            return false;
        }
        menu.selected = menu.selected.saturating_add_signed(delta).min(count - 1);
        cx.notify();
        true
    }
}
