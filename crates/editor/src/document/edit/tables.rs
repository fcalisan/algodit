//! Tables. A cell is a text block: the caret, the marks and the history work in it as they do in
//! a paragraph. No change joins two cells or leaves a row shorter than the others.

use serde_json::Value;

use crate::document::{Kind, Node};

use super::{
    Editor, Pos, Selection,
    atoms::{Atom, atoms_of},
    tree::{Path, blocks_in_order, is_container, node_at, remove_at},
};

/// A table that can be inserted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableTemplate {
    /// Three columns without text.
    Blank,
    /// Two options side by side.
    Compare,
    /// Planned and spent amounts.
    Budget,
    /// One row per day.
    Week,
}

/// A change of the table holding the caret, around the row and the column of the caret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum TableEdit {
    AddRowAbove,
    AddRowBelow,
    MoveRowUp,
    MoveRowDown,
    DeleteRow,
    AddColumnLeft,
    AddColumnRight,
    MoveColumnLeft,
    MoveColumnRight,
    DeleteColumn,
    DeleteTable,
}

impl TableTemplate {
    /// Texts of the cells, and the columns aligned to the right.
    fn cells(self) -> (&'static [&'static [&'static str]], &'static [usize]) {
        match self {
            Self::Blank => (&[&["", "", ""], &["", "", ""], &["", "", ""]], &[]),
            Self::Compare => (
                &[
                    &["Ölçüt", "Seçenek 1", "Seçenek 2"],
                    &["Fiyat", "", ""],
                    &["Artıları", "", ""],
                    &["Eksileri", "", ""],
                    &["Karar", "", ""],
                ],
                &[],
            ),
            Self::Budget => (
                &[
                    &["Kalem", "Planlanan", "Gerçekleşen", "Not"],
                    &["", "", "", ""],
                    &["", "", "", ""],
                    &["", "", "", ""],
                    &["Toplam", "", "", ""],
                ],
                &[1, 2],
            ),
            Self::Week => (
                &[
                    &["Gün", "Plan", "Not"],
                    &["Pazartesi", "", ""],
                    &["Salı", "", ""],
                    &["Çarşamba", "", ""],
                    &["Perşembe", "", ""],
                    &["Cuma", "", ""],
                    &["Cumartesi", "", ""],
                    &["Pazar", "", ""],
                ],
                &[],
            ),
        }
    }

    fn node(self) -> Node {
        let (rows, right) = self.cells();
        let mut table = Node::new(Kind::Table);
        for texts in rows {
            let mut row = Node::new(Kind::TableRow);
            for (column, text) in texts.iter().enumerate() {
                let mut cell = Node::new(Kind::TableCell);
                if right.contains(&column) {
                    cell.attrs.insert("align".into(), Value::from("right"));
                }
                if !text.is_empty() {
                    cell.content.push(Node::text(*text));
                }
                row.content.push(cell);
            }
            table.content.push(row);
        }
        table
    }
}

/// Place of a cell.
struct Cell {
    table: Path,
    row: usize,
    column: usize,
}

impl Cell {
    fn path(&self, row: usize, column: usize) -> Path {
        let mut path = self.table.clone();
        path.extend([row, column]);
        path
    }
}

/// A cell without text, aligned like `other`.
fn blank_like(other: &Node) -> Node {
    let mut cell = Node::new(Kind::TableCell);
    cell.attrs.clone_from(&other.attrs);
    cell
}

/// The text of the blocks as the lines of one cell; `None` if one of them holds more than text.
pub(super) fn cell_lines(blocks: &[Node]) -> Option<Vec<Atom>> {
    fn collect(node: &Node, lines: &mut Vec<Vec<Atom>>) -> Option<()> {
        if node.kind.is_textblock() {
            lines.push(atoms_of(node));
            return Some(());
        }
        let holds_text = is_container(&node.kind) && node.kind != Kind::Table;
        holds_text.then(|| {
            node.content
                .iter()
                .try_for_each(|child| collect(child, lines))
        })?
    }
    let mut lines = Vec::new();
    for block in blocks {
        collect(block, &mut lines)?;
    }
    let mut atoms: Vec<Atom> = Vec::new();
    for (index, line) in lines.into_iter().enumerate() {
        if index > 0 {
            atoms.push(Atom::line_break());
        }
        atoms.extend(line.into_iter().map(|atom| match atom.ch {
            '\n' => Atom::line_break(),
            _ => atom,
        }));
    }
    Some(atoms)
}

impl Editor {
    fn cell(&self, block: usize) -> Option<Cell> {
        let mut table = self.path_of(block);
        if node_at(&self.doc, &table).kind != Kind::TableCell {
            return None;
        }
        let column = table.pop()?;
        let row = table.pop()?;
        Some(Cell { table, row, column })
    }

    pub(super) fn is_cell(&self, block: usize) -> bool {
        self.cell(block).is_some()
    }

    /// Row and column of a cell, counted from 1.
    pub(crate) fn cell_place(&self, block: usize) -> Option<(usize, usize)> {
        self.cell(block).map(|cell| (cell.row + 1, cell.column + 1))
    }

    /// Whether the caret is in a table.
    #[must_use]
    pub fn in_table(&self) -> bool {
        self.is_cell(self.selection.head.block)
    }

    /// Numbers of rows and columns.
    fn table_size(&self, table: &[usize]) -> (usize, usize) {
        let rows = &node_at(&self.doc, table).content;
        (rows.len(), rows.first().map_or(0, |row| row.content.len()))
    }

    /// Puts the caret at the start or the end of the text block at `path`.
    fn enter(&mut self, path: &[usize], at_end: bool) {
        let block = self.textblocks().iter().position(|other| other == path);
        let block = block.unwrap_or(self.selection.head.block);
        let offset = if at_end { self.block_len(block) } else { 0 };
        self.move_to(Pos { block, offset }, false);
    }

    /// Inserts a table like an image: after the top-level block holding the caret, in place of an
    /// empty paragraph. The caret goes to its first empty cell.
    pub fn insert_table(&mut self, template: TableTemplate) {
        self.checkpoint();
        self.insert_table_raw(template);
    }

    pub(super) fn insert_table_raw(&mut self, template: TableTemplate) {
        let table = template.node();
        let empty = table.content.iter().enumerate().find_map(|(row, cells)| {
            let column = cells
                .content
                .iter()
                .position(|cell| cell.content.is_empty());
            column.map(|column| [row, column])
        });
        let (index, _) = self.place_block(table, None);
        self.end_with_text();
        let [row, column] = empty.unwrap_or_default();
        self.enter(&[index, row, column], false);
    }

    /// Whether the change applies where the caret is. The first row is the header of the table: it
    /// stays first.
    #[must_use]
    pub fn can_edit_table(&self, edit: TableEdit) -> bool {
        let Some(cell) = self.cell(self.selection.head.block) else {
            return false;
        };
        let (rows, columns) = self.table_size(&cell.table);
        match edit {
            TableEdit::AddRowAbove => cell.row > 0,
            TableEdit::MoveRowUp => cell.row > 1,
            TableEdit::MoveRowDown => cell.row > 0 && cell.row + 1 < rows,
            TableEdit::DeleteRow => rows > 1,
            TableEdit::MoveColumnLeft => cell.column > 0,
            TableEdit::MoveColumnRight => cell.column + 1 < columns,
            TableEdit::DeleteColumn => columns > 1,
            TableEdit::AddRowBelow
            | TableEdit::AddColumnLeft
            | TableEdit::AddColumnRight
            | TableEdit::DeleteTable => true,
        }
    }

    /// Applies the change, if it can be. The caret follows the row or the column that moved, and
    /// enters the new one.
    pub fn edit_table(&mut self, edit: TableEdit) {
        let Some(cell) = self.cell(self.selection.head.block) else {
            return;
        };
        if !self.can_edit_table(edit) {
            return;
        }
        self.checkpoint();
        let (row, column) = (cell.row, cell.column);
        let rows = &mut self.node_mut(&cell.table).content;
        let (row, column) = match edit {
            TableEdit::AddRowAbove | TableEdit::AddRowBelow => {
                let mut blank = Node::new(Kind::TableRow);
                blank.content = rows[row].content.iter().map(blank_like).collect();
                let at = row + usize::from(edit == TableEdit::AddRowBelow);
                rows.insert(at, blank);
                (at, 0)
            }
            TableEdit::MoveRowUp | TableEdit::MoveRowDown => {
                let to = if edit == TableEdit::MoveRowUp {
                    row - 1
                } else {
                    row + 1
                };
                rows.swap(row, to);
                (to, column)
            }
            TableEdit::DeleteRow => {
                rows.remove(row);
                (row.min(rows.len() - 1), column)
            }
            TableEdit::AddColumnLeft | TableEdit::AddColumnRight => {
                let at = column + usize::from(edit == TableEdit::AddColumnRight);
                for cells in rows {
                    cells.content.insert(at, Node::new(Kind::TableCell));
                }
                (0, at)
            }
            TableEdit::MoveColumnLeft | TableEdit::MoveColumnRight => {
                let to = if edit == TableEdit::MoveColumnLeft {
                    column - 1
                } else {
                    column + 1
                };
                for cells in rows {
                    cells.content.swap(column, to);
                }
                (row, to)
            }
            TableEdit::DeleteColumn => {
                for cells in rows.iter_mut() {
                    cells.content.remove(column);
                }
                (row, column.min(rows[0].content.len() - 1))
            }
            TableEdit::DeleteTable => return self.remove_table(&cell.table),
        };
        self.enter(&cell.path(row, column), true);
    }

    /// Leaves the caret in the text right after the table, or in an empty paragraph in its place.
    fn remove_table(&mut self, table: &[usize]) {
        let Some((&index, above)) = table.split_last() else {
            return;
        };
        let siblings = &mut self.node_mut(above).content;
        let text_follows = siblings
            .get(index + 1)
            .is_some_and(|next| next.kind.is_textblock());
        if text_follows {
            siblings.remove(index);
        } else {
            siblings[index] = Node::new(Kind::Paragraph);
        }
        self.enter(table, false);
    }

    /// Tab: goes to the next cell, in a new row after the last one.
    pub fn next_cell(&mut self) {
        let Some(cell) = self.cell(self.selection.head.block) else {
            return;
        };
        let (rows, columns) = self.table_size(&cell.table);
        if cell.column + 1 < columns {
            self.enter(&cell.path(cell.row, cell.column + 1), true);
        } else if cell.row + 1 < rows {
            self.enter(&cell.path(cell.row + 1, 0), true);
        } else {
            self.edit_table(TableEdit::AddRowBelow);
        }
    }

    /// Shift+Tab: goes to the previous cell, if there is one.
    pub fn previous_cell(&mut self) {
        let head = self.selection.head;
        if self.cell_place(head.block).is_some_and(|at| at != (1, 1)) {
            let block = head.block - 1;
            let offset = self.block_len(block);
            self.move_to(Pos { block, offset }, false);
        }
    }

    /// Enter in a cell: goes to the one below, and under the table from its last row. `false`
    /// outside of a table.
    pub(super) fn leave_cell(&mut self) -> bool {
        let Some(cell) = self.cell(self.selection.head.block) else {
            return false;
        };
        let (rows, _) = self.table_size(&cell.table);
        if cell.row + 1 < rows {
            self.enter(&cell.path(cell.row + 1, cell.column), true);
            return true;
        }
        let Some((&index, above)) = cell.table.split_last() else {
            return true;
        };
        let next = node_at(&self.doc, above).content.get(index + 1);
        if next.is_some_and(|next| next.kind == Kind::Paragraph) {
            let mut path = above.to_vec();
            path.push(index + 1);
            self.enter(&path, false);
        } else {
            self.insert_paragraph(above, index + 1);
        }
        true
    }

    /// The text block under (or over) a cell: the cell of the next row, or the text around the
    /// table. `None` outside of a table and where the document ends.
    #[must_use]
    pub fn block_beside_cell(&self, block: usize, down: bool) -> Option<usize> {
        let cell = self.cell(block)?;
        let (rows, columns) = self.table_size(&cell.table);
        let first = block - cell.row * columns - cell.column;
        let next = match (down, cell.row) {
            (true, row) if row + 1 < rows => block + columns,
            (true, _) => first + rows * columns,
            (false, 0) => first.checked_sub(1)?,
            (false, _) => block - columns,
        };
        (next < self.block_count()).then_some(next)
    }

    /// Adds an empty paragraph over the table holding the caret when no text comes before it.
    pub fn write_above_table(&mut self) {
        let head = self.selection.head.block;
        // In the first row of the first block, the number of the cell is its column.
        if let Some(cell) = self.cell(head).filter(|cell| cell.column == head)
            && let Some((&index, above)) = cell.table.split_last()
        {
            self.insert_paragraph(above, index);
        }
    }

    /// Backspace at the start of a cell does nothing, except in a table without any text, which it
    /// removes. At the start of the text right after a table it goes back to the last cell, and
    /// takes an empty paragraph away. `false` where there is no table.
    pub(super) fn backspace_beside_table(&mut self) -> bool {
        let head = self.selection.head;
        if !self.selection.is_collapsed() || head.offset > 0 {
            return false;
        }
        if let Some(cell) = self.cell(head.block) {
            let rows = &node_at(&self.doc, &cell.table).content;
            let mut cells = rows.iter().flat_map(|row| &row.content);
            if (cell.row, cell.column) == (0, 0) && cells.all(|cell| cell.content.is_empty()) {
                self.checkpoint();
                self.remove_table(&cell.table);
            }
            return true;
        }
        let Some(previous) = head
            .block
            .checked_sub(1)
            .filter(|block| self.is_cell(*block))
        else {
            return false;
        };
        if self.block_kind(head.block) != Kind::Paragraph {
            return false;
        }
        if self.block_len(head.block) == 0 {
            self.checkpoint();
            let path = self.path_of(head.block);
            remove_at(self.doc_mut(), &path);
            self.end_with_text();
        }
        let offset = self.block_len(previous);
        self.move_to(
            Pos {
                block: previous,
                offset,
            },
            false,
        );
        true
    }

    /// Whether joining the two text blocks would take a cell out of its table.
    pub(super) fn touches_table(&self, first: usize, last: usize) -> bool {
        first != last && (self.is_cell(first) || self.is_cell(last))
    }

    /// Deletes a range that starts or ends in a cell, without joining anything. A table that is
    /// selected whole together with text outside of it goes away; the other cells are emptied.
    pub(super) fn delete_around_cells(&mut self, start: Pos, end: Pos) -> Pos {
        let (from, to) = (self.cell(start.block), self.cell(end.block));
        let inside = matches!((&from, &to), (Some(from), Some(to)) if from.table == to.table);
        let whole_from = !inside
            && start.offset == 0
            && matches!(&from, Some(cell) if (cell.row, cell.column) == (0, 0));
        let whole_to = !inside
            && end.offset == self.block_len(end.block)
            && matches!(&to, Some(cell)
                if self.table_size(&cell.table) == (cell.row + 1, cell.column + 1));
        let kept: Vec<Path> = [(from, whole_from), (to, whole_to)]
            .into_iter()
            .filter_map(|(cell, whole)| cell.filter(|_| !whole))
            .map(|cell| cell.table)
            .collect();
        let (first, last) = (self.path_of(start.block), self.path_of(end.block));
        let blocks = self.textblocks().to_vec();
        let doomed: Vec<Path> = blocks_in_order(&self.doc)
            .into_iter()
            .map(|(path, _)| path)
            .filter(|path| (&first..=&last).contains(&path))
            .filter(|path| match path {
                path if *path == first => whole_from,
                path if *path == last => whole_to,
                path => !kept.iter().any(|table| path.starts_with(table)),
            })
            .collect();
        let selected = blocks.iter().enumerate().take(end.block + 1);
        for (block, path) in selected.skip(start.block) {
            if doomed.contains(path) {
                continue;
            }
            let atoms = self.atoms(block);
            let mut left = Vec::new();
            if block == start.block {
                left.extend_from_slice(&atoms[..start.offset.min(atoms.len())]);
            }
            if block == end.block {
                left.extend_from_slice(&atoms[end.offset.min(atoms.len())..]);
            }
            self.set_atoms(block, &left);
        }
        for path in doomed.iter().rev() {
            remove_at(self.doc_mut(), path);
        }
        self.ensure_textblock();
        self.end_with_text();
        let offset = if whole_from { 0 } else { start.offset };
        self.clamp(Pos {
            block: start.block,
            offset,
        })
    }

    /// The selected blocks that can become a heading, a list or code: a cell cannot.
    pub(super) fn convertible_blocks(&self) -> Vec<usize> {
        self.selected_blocks()
            .filter(|block| !self.is_cell(*block))
            .collect()
    }

    /// Puts a line break at the caret.
    pub(super) fn insert_break(&mut self) {
        let head = self.selection.head;
        let mut atoms = self.atoms(head.block);
        let at = head.offset.min(atoms.len());
        atoms.insert(at, Atom::line_break());
        self.set_atoms(head.block, &atoms);
        self.selection = Selection::caret(Pos {
            block: head.block,
            offset: at + 1,
        });
    }
}

#[cfg(test)]
mod tests;
