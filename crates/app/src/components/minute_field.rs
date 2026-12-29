//! Mayın Tarlası gibi dakika alanı: her kare bir dakika, geçen dakika açılır.

use algodit_core::focus::Segment;
use gpui_kit::{
    AnyElement, Bounds, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Rgba,
    Role, StatefulInteractiveElement as _, Styled as _, Window, canvas, div, fill, point,
    prelude::FluentBuilder as _, px, size,
};

use crate::{
    components::{bevel::Bevel as _, mac},
    theme::{Roles, Style},
};

const MAX_CELL: f32 = 40.;
const MIN_CELL: f32 = 14.;
/// Odak ile mola arasındaki boşluk.
const GUTTER: f32 = 6.;
const BORDER: f32 = 3.;

struct Block {
    columns: usize,
    cells: usize,
    opened: usize,
    is_break: bool,
}

/// Alanı `width`×`height` içine sığan en büyük karelerle çizer.
pub fn minute_field(track: &[Segment], width: f32, height: f32, roles: &Roles) -> AnyElement {
    let minutes: u64 = track.iter().map(minutes_of).sum();
    let gutters = GUTTER * track.len().saturating_sub(1) as f32;

    // Kısa iş bir ya da iki satıra yayılır. Uzun işte sütun 5 dakikadır;
    // kareler çok küçülürse satır eklenir.
    let work: u64 = track.iter().filter(|s| !s.is_break).map(minutes_of).sum();
    let choices: &[usize] = match work {
        0..=10 => &[1],
        11..=20 => &[2],
        _ => &[5, 10, 15, 20],
    };
    let (rows, cell) = choices
        .iter()
        .copied()
        .map(|rows| {
            let columns: usize = track.iter().map(|s| columns(s, rows)).sum();
            let by_width = (width - gutters - 2. * BORDER) / columns.max(1) as f32;
            let by_height = (height - 2. * BORDER) / rows as f32;
            (rows, by_width.min(by_height).floor().min(MAX_CELL))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .unwrap_or((5, MIN_CELL));
    let cell = cell.max(MIN_CELL);

    let blocks: Vec<Block> = track
        .iter()
        .map(|segment| {
            let cells = minutes_of(segment) as usize;
            let over = segment.passed >= segment.length;
            Block {
                columns: columns(segment, rows),
                cells,
                opened: if over {
                    cells
                } else {
                    segment.passed.as_secs() as usize / 60
                },
                is_break: segment.is_break,
            }
        })
        .collect();
    let opened: usize = blocks.iter().map(|block| block.opened).sum();
    let columns: usize = blocks.iter().map(|block| block.columns).sum();

    let roles_copy = *roles;
    div()
        .id("dakika-alani")
        .role(Role::Image)
        .aria_label(format!("{minutes} dakikalık alan, {opened} dakika geçti"))
        .flex_none()
        .sunken(roles)
        .map(|this| match roles.style {
            Style::Win95 => this.bg(roles.edge_shade),
            Style::Mac => this.bg(mac::gray(roles)),
            Style::Fosfor => this.bg(roles.surface),
        })
        .p(px(BORDER))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(&blocks, rows, cell, bounds, &roles_copy, window),
            )
            .w(px(columns as f32 * cell + gutters))
            .h(px(rows as f32 * cell)),
        )
        .into_any_element()
}

fn minutes_of(segment: &Segment) -> u64 {
    segment.length.as_secs().div_ceil(60)
}

fn columns(segment: &Segment, rows: usize) -> usize {
    (minutes_of(segment) as usize).div_ceil(rows)
}

fn paint(
    blocks: &[Block],
    rows: usize,
    cell: f32,
    bounds: Bounds<Pixels>,
    roles: &Roles,
    window: &mut Window,
) {
    let mut left = 0.;
    for block in blocks {
        for index in 0..block.cells {
            let (column, row) = (index / rows, index % rows);
            let origin =
                bounds.origin + point(px(left + column as f32 * cell), px(row as f32 * cell));
            let painter = Cell { origin, side: cell };
            if index < block.opened {
                painter.opened(block.is_break, roles, window);
            } else {
                painter.closed(block.is_break, roles, window);
            }
        }
        left += block.columns as f32 * cell + GUTTER;
    }
}

struct Cell {
    origin: gpui_kit::Point<Pixels>,
    side: f32,
}

impl Cell {
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Rgba, window: &mut Window) {
        let bounds = Bounds::new(self.origin + point(px(x), px(y)), size(px(w), px(h)));
        window.paint_quad(fill(bounds, color));
    }

    fn closed(&self, is_break: bool, roles: &Roles, window: &mut Window) {
        let side = self.side;
        let face = match (is_break, roles.style) {
            (true, _) => roles.rest,
            (false, Style::Mac) => roles.field,
            (false, _) => roles.surface,
        };
        self.rect(0., 0., side, side, face, window);
        if roles.style == Style::Mac {
            return self.grid(roles.edge_soft, window);
        }
        if roles.style == Style::Fosfor {
            // Komşu kareler aynı çizgiyi paylaşır.
            for at in [-1., side - 1.] {
                self.rect(-1., at, side + 1., 1., roles.edge_dark, window);
                self.rect(at, -1., 1., side + 1., roles.edge_dark, window);
            }
            return;
        }
        self.rect(1., 1., side - 2., 1., roles.edge_soft, window);
        self.rect(1., 1., 1., side - 2., roles.edge_soft, window);
        self.rect(1., side - 2., side - 2., 1., roles.edge_shade, window);
        self.rect(side - 2., 1., 1., side - 2., roles.edge_shade, window);
        self.rect(0., 0., side, 1., roles.edge_light, window);
        self.rect(0., 0., 1., side, roles.edge_light, window);
        self.rect(0., side - 1., side, 1., roles.edge_dark, window);
        self.rect(side - 1., 0., 1., side, roles.edge_dark, window);
    }

    /// Karenin sağ ve alt çizgisi; komşu kareler aynı çizgiyi paylaşır.
    fn grid(&self, color: Rgba, window: &mut Window) {
        let side = self.side;
        self.rect(0., side - 1., side, 1., color, window);
        self.rect(side - 1., 0., 1., side, color, window);
    }

    /// Açılan karede bir buğday tanesi durur; molada kare boş kalır.
    fn opened(&self, is_break: bool, roles: &Roles, window: &mut Window) {
        let side = self.side;
        self.rect(0., 0., side, side, roles.opened, window);
        if roles.style == Style::Mac {
            self.grid(roles.edge_soft, window);
        } else {
            self.rect(0., 0., side, 1., roles.empty_edge, window);
            self.rect(0., 0., 1., side, roles.empty_edge, window);
        }
        if is_break {
            let dot = (side / 8.).floor().max(2.);
            let at = ((side - dot) / 2.).floor();
            return self.rect(at, at, dot, dot, roles.growth, window);
        }
        let unit = (side / 14.).floor().max(1.);
        let at = ((side - 6. * unit) / 2.).floor();
        let mut part = |x: f32, y: f32, w: f32, h: f32, color| {
            self.rect(
                at + x * unit,
                at + y * unit,
                w * unit,
                h * unit,
                color,
                window,
            );
        };
        part(2., 0., 2., 6., roles.focus_edge);
        part(1., 1., 4., 4., roles.focus_edge);
        part(2., 1., 2., 4., roles.focus);
    }
}
