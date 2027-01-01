//! Drawing of a table: columns shared out by the length of their texts.

use crate::document::{Align, Kind, Node};
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement as _, Styled as _, TextLayout,
    canvas, div, prelude::FluentBuilder as _, px, relative,
};

use crate::{render::BlockLook, view::EditorView};

/// Space beside the text of a cell.
const PADDING: f32 = 6.0;
/// Space beside the blocks of the note (`p_4`).
const NOTE_PADDING: f32 = 16.0;
/// Width of a letter, as a part of the font size. Bold headers and monospaced fonts are this wide.
const LETTER: f32 = 0.62;

/// Length of the longest line of a cell, in characters.
fn longest_line(cell: &Node) -> usize {
    let (mut longest, mut line) = (0, 0);
    for node in &cell.content {
        if node.kind == Kind::HardBreak {
            line = 0;
        }
        line += node.text.as_deref().map_or(0, |text| text.chars().count());
        longest = longest.max(line);
    }
    longest
}

/// Length of the longest word of a cell, in characters.
fn longest_word(cell: &Node) -> usize {
    let texts = cell.content.iter().filter_map(|node| node.text.as_deref());
    let words = texts.flat_map(str::split_whitespace);
    words.map(|word| word.chars().count()).max().unwrap_or(0)
}

/// Width of each column, as a part of the table. The steps are wide apart: a column must not
/// change width with every letter typed.
///
/// `letter` and `padding` are parts of the table too. A column too narrow for its longest word
/// takes the missing width from the others, unless the words do not fit side by side.
fn column_widths(table: &Node, letter: f32, padding: f32) -> Vec<f32> {
    let columns = table.content.first().map_or(0, |row| row.content.len());
    let longest = |column: usize, length: fn(&Node) -> usize| {
        let rows = table.content.iter();
        let cells = rows.filter_map(|row| row.content.get(column));
        cells.map(length).max().unwrap_or(0)
    };
    let shares: Vec<f32> = (0..columns)
        .map(|column| match longest(column, longest_line) {
            0..=8 => 2.0,
            9..=20 => 3.0,
            21..=40 => 4.0,
            _ => 6.0,
        })
        .collect();
    let least: Vec<f32> = (0..columns)
        .map(|column| longest(column, longest_word) as f32 * letter + padding)
        .collect();
    let words_fit = least.iter().sum::<f32>() <= 1.0;
    let mut widths: Vec<Option<f32>> = vec![None; columns];
    loop {
        let taken: f32 = widths.iter().flatten().sum();
        let open = shares
            .iter()
            .zip(&widths)
            .filter(|(_, width)| width.is_none());
        let total: f32 = open.map(|(share, _)| share).sum();
        let width = |share: f32| share / total * (1.0 - taken);
        let narrow: Vec<usize> = (0..columns)
            .filter(|column| widths[*column].is_none() && width(shares[*column]) < least[*column])
            .collect();
        if narrow.is_empty() || !words_fit {
            let given = widths.iter().zip(&shares);
            return given
                .map(|(given, share)| given.unwrap_or_else(|| width(*share)))
                .collect();
        }
        for column in narrow {
            widths[column] = Some(least[column]);
        }
    }
}

impl EditorView {
    pub(crate) fn build_table(
        &self,
        table: &Node,
        counter: &mut usize,
        layouts: &mut Vec<Option<TextLayout>>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let theme = &self.theme;
        // Unknown until the first frame: then no word is too long.
        let whole = f32::from(self.scroll.bounds().size.width) - 2.0 * NOTE_PADDING;
        let known = if whole > 0.0 { 1.0 / whole } else { 0.0 };
        let letter = f32::from(theme.font_size) * LETTER * known;
        let widths = column_widths(table, letter, (PADDING * 2.0 + 1.0) * known);
        let mut rows = Vec::with_capacity(table.content.len());
        for (index, row) in table.content.iter().enumerate() {
            let is_header = index == 0;
            let mut cells = Vec::with_capacity(row.content.len());
            for (column, (cell, width)) in row.content.iter().zip(&widths).enumerate() {
                let look = BlockLook {
                    size: theme.font_size,
                    line_height: theme.line_height,
                    weight: is_header.then_some(FontWeight::BOLD),
                    code_block: false,
                    align: match cell.attrs.get("align").and_then(serde_json::Value::as_str) {
                        Some("center") => Align::Center,
                        Some("right") => Align::Right,
                        _ => Align::Left,
                    },
                };
                let block = *counter;
                let text = self.text_block(cell, counter, layouts, look, cx);
                let boxes = self.cell_boxes.clone();
                // The pointer belongs to the whole cell, not only to its text.
                let measure = canvas(
                    move |bounds, _, _| {
                        boxes.borrow_mut().insert(block, bounds);
                    },
                    |_, (), _, _| {},
                );
                cells.push(
                    div()
                        .relative()
                        .flex_none()
                        .w(relative(*width))
                        .px(px(PADDING))
                        .py(px(3.0))
                        .border_color(theme.border)
                        .when(column > 0, |cell| cell.border_l_1())
                        .child(text)
                        .child(measure.absolute().top_0().left_0().size_full()),
                );
            }
            rows.push(
                div()
                    .w_full()
                    .flex()
                    .border_color(theme.border)
                    .when(index > 0, |row| row.border_t_1())
                    .when(is_header, |row| row.bg(theme.code_background))
                    .children(cells),
            );
        }
        div()
            .w_full()
            .flex()
            .flex_col()
            .border_1()
            .border_color(theme.border)
            .children(rows)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_columns_are_wider_and_all_of_them_fill_the_table() {
        let note = Node::from_markdown(
            "| Gün | Plan |\n| --- | --- |\n| Salı | Uzun uzun yazılmış bir plan satırı |",
        );
        let widths = column_widths(&note.content[0], 0.0, 0.0);
        assert!(widths[1] > widths[0]);
        assert!((widths.iter().sum::<f32>() - 1.0).abs() < 0.001);
    }

    #[test]
    fn a_column_is_as_wide_as_its_longest_word_while_the_words_fit() {
        let note = Node::from_markdown(
            "| Eksiler | Plan |\n| --- | --- |\n| az | Uzun uzun yazılmış bir plan satırı ve devamı da var |",
        );
        let table = &note.content[0];
        assert!(column_widths(table, 0.0, 0.0)[0] < 0.3);
        let widths = column_widths(table, 0.04, 0.02);
        assert!((widths[0] - 0.3).abs() < 0.001);
        assert!((widths.iter().sum::<f32>() - 1.0).abs() < 0.001);
        // 14 harf yan yana sığmaz: oranlar olduğu gibi kalır.
        assert_eq!(
            column_widths(table, 0.1, 0.0),
            column_widths(table, 0.0, 0.0)
        );
    }
}
