//! Hit testing, caret and selection geometry.

use crate::document::Pos;
use gpui::{Bounds, Pixels, Point, TextLayout, point, px, size};

use super::{EditorView, bytes_to_chars, chars_to_bytes};

/// Byte index of the caret position closest to a point. Unlike
/// [`TextLayout::index_for_position`], past the middle of a character it is the one after it.
fn closest_index(layout: &TextLayout, position: Point<Pixels>) -> usize {
    let line_height = layout.line_height();
    let mut origin = layout.bounds().origin;
    if position.y < origin.y {
        return 0;
    }
    let mut start = 0;
    for line in layout.line_layouts() {
        let bottom = origin.y + line.size(line_height).height;
        if position.y <= bottom {
            let (Ok(index) | Err(index)) =
                line.closest_index_for_position(position - origin, line_height);
            return start + index;
        }
        origin.y = bottom;
        start += line.len() + 1;
    }
    start.saturating_sub(1)
}

/// Distance from `at` to the span, zero in it.
fn outside(at: Pixels, start: Pixels, end: Pixels) -> Pixels {
    (start - at).max(at - end).max(px(0.0))
}

impl EditorView {
    // --- Geometry ---

    pub(super) fn ready(&self) -> bool {
        self.painted && self.layouts.len() == self.editor.block_count()
    }

    pub(super) fn block_bytes(&self, block: usize, chars: usize) -> usize {
        chars_to_bytes(&self.editor.block_text(block), chars)
    }

    /// Closest position to a point in the window.
    pub(crate) fn hit_test(&self, position: Point<Pixels>) -> Option<Pos> {
        if !self.ready() {
            return None;
        }
        // Blocks outside the laid-out area cannot be under the pointer.
        let block = self
            .layouts
            .iter()
            .enumerate()
            .filter_map(|(index, layout)| {
                let cell = self.cell_boxes.borrow().get(&index).copied();
                Some((index, cell.unwrap_or(layout.as_ref()?.bounds())))
            })
            .min_by(|(_, a), (_, b)| {
                // The cells of a row are side by side.
                let distance = |bounds: &Bounds<Pixels>| {
                    (
                        outside(position.y, bounds.top(), bounds.bottom()),
                        outside(position.x, bounds.left(), bounds.right()),
                    )
                };
                distance(a)
                    .partial_cmp(&distance(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(index, _)| index)?;
        let bytes = closest_index(self.layouts[block].as_ref()?, position);
        let text = self.editor.block_text(block);
        Some(Pos {
            block,
            offset: bytes_to_chars(&text, bytes.min(text.len())),
        })
    }

    /// URL of the link whose text is under a point in the window. Unlike with
    /// [`EditorView::hit_test`], the empty space around the text belongs to nothing.
    pub(super) fn link_under(&self, position: Point<Pixels>) -> Option<String> {
        if !self.ready() {
            return None;
        }
        let (block, layout) = self
            .layouts
            .iter()
            .enumerate()
            .filter_map(|(index, layout)| Some((index, layout.as_ref()?)))
            .find(|(_, layout)| layout.bounds().contains(&position))?;
        let byte = layout.index_for_position(position).ok()?;
        let offset = bytes_to_chars(&self.editor.block_text(block), byte);
        let (start, end, href) = self.editor.link_at(Pos { block, offset })?;
        (start.offset..end.offset).contains(&offset).then_some(href)
    }

    pub(super) fn caret_point(&self, pos: Pos) -> Option<Point<Pixels>> {
        if !self.ready() {
            return None;
        }
        let layout = self.layouts[pos.block].as_ref()?;
        let point = layout.position_for_index(self.block_bytes(pos.block, pos.offset))?;
        Some(if self.row_start == Some(pos) {
            gpui::point(layout.bounds().left(), point.y + layout.line_height())
        } else {
            point
        })
    }

    /// Moves the caret to the position closest to `target`, on the visual line under it. Where a
    /// long line wraps, the end of a row and the start of the next one are the same position:
    /// `row_start` remembers that the second one is meant.
    pub(super) fn move_to_point(&mut self, target: Point<Pixels>, extend: bool) {
        let Some(pos) = self.hit_test(target) else {
            return;
        };
        self.row_start = None;
        self.editor.move_to(pos, extend);
        let Some(caret) = self.caret_point(pos) else {
            return;
        };
        let Some(layout) = &self.layouts[pos.block] else {
            return;
        };
        let y = target.y.min(layout.bounds().bottom() - px(1.0));
        if caret.y + layout.line_height() <= y {
            self.row_start = Some(pos);
        }
    }

    /// A point past the start or the end of the visual line holding the caret.
    pub(super) fn row_edge(&self, end: bool) -> Option<Point<Pixels>> {
        let head = self.editor.selection().head;
        let caret = self.caret_point(head)?;
        let layout = self.layouts[head.block].as_ref()?;
        let bounds = layout.bounds();
        let x = if end {
            bounds.right() + px(1.0)
        } else {
            bounds.left() - px(1.0)
        };
        Some(point(x, caret.y + layout.line_height() / 2.0))
    }

    /// Caret rectangle (for painting and for the IME candidate window).
    pub(crate) fn caret_bounds(&self) -> Option<Bounds<Pixels>> {
        let head = self.editor.selection().head;
        let origin = self.caret_point(head)?;
        Some(Bounds::new(
            origin,
            size(px(1.5), self.layouts[head.block].as_ref()?.line_height()),
        ))
    }

    /// Selection rectangles, one visual line at a time.
    pub(crate) fn selection_quads(&self) -> Vec<Bounds<Pixels>> {
        let selection = self.editor.selection();
        if selection.is_collapsed() {
            return Vec::new();
        }
        self.range_quads(selection.start(), selection.end())
    }

    /// Rectangles covering `[start, end)`, one visual line at a time.
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    pub(crate) fn range_quads(&self, start: Pos, end: Pos) -> Vec<Bounds<Pixels>> {
        if !self.ready() {
            return Vec::new();
        }
        let mut quads = Vec::new();
        for block in start.block..=end.block {
            // Blocks outside the laid-out area are not visible: nothing to paint.
            let Some(layout) = &self.layouts[block] else {
                continue;
            };
            let len = self.editor.block_len(block);
            let from = if block == start.block {
                start.offset
            } else {
                0
            };
            let to = if block == end.block { end.offset } else { len };
            let bounds = layout.bounds();
            let line = layout.line_height();
            let (Some(a), Some(b)) = (
                layout.position_for_index(self.block_bytes(block, from)),
                layout.position_for_index(self.block_bytes(block, to)),
            ) else {
                continue;
            };
            let newline_selected = block != end.block;
            let tail = if newline_selected { px(6.0) } else { px(0.0) };
            if (a.y - b.y).abs() < line / 2.0 {
                quads.push(Bounds::from_corners(a, point(b.x + tail, a.y + line)));
                continue;
            }
            quads.push(Bounds::from_corners(a, point(bounds.right(), a.y + line)));
            let extra = (((b.y - a.y) / line).round() as i32 - 1).max(0);
            for step in 1..=extra {
                let y = a.y + line * step as f32;
                quads.push(Bounds::from_corners(
                    point(bounds.left(), y),
                    point(bounds.right(), y + line),
                ));
            }
            quads.push(Bounds::from_corners(
                point(bounds.left(), b.y),
                point(b.x + tail, b.y + line),
            ));
        }
        quads
    }
}
