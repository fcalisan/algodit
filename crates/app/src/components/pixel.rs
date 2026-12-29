//! Piksel çizimler: logo ve günlük hedefin başağı.
//! Desenlerde her karakter bir pikseldir.

use std::sync::LazyLock;

use algodit_core::scoring::GRAINS;
use gpui_kit::{Bounds, IntoElement, Pixels, Rgba, Styled, Window, canvas, fill, point, px, size};

use crate::theme::Roles;

/// Algodit simgesi, 16×16. `T` tepe tanesi, `M` altın taneler,
/// `L` yeşil taneler, `S` sap.
pub const LOGO: [&str; 16] = [
    ".......TT.......",
    "......TTTT......",
    "..M...TTTT...M..",
    "..MM..TTTT..MM..",
    "..MMM..SS..MMM..",
    "...MMM.SS.MMM...",
    "..M.MMMSSMMM.M..",
    "..MM..MSSM..MM..",
    "..MMM..SS..MMM..",
    "...MMM.SS.MMM...",
    "..L.MMMSSMMM.L..",
    "..LL..MSSM..LL..",
    "..LLL..SS..LLL..",
    "...LLL.SS.LLL...",
    "....LLLSSLLL....",
    ".......SS.......",
];

const WHEAT_SIZE: (usize, usize) = (17, 58);
/// Sağa bakan yan tane; soldakiler bunun aynasıdır.
const SIDE_GRAIN: [&str; 6] = ["...XX", "..XXX", ".XXXX", "XXXXX", "XXXX.", "XX..."];
const TOP_GRAIN: [&str; 8] = [
    "..X..", ".XXX.", ".XXX.", "XXXXX", "XXXXX", "XXXXX", ".XXX.", ".XXX.",
];

type Cell = (usize, usize);

/// Simge; `stem` sapın rengidir ve zemine göre seçilir.
pub fn logo(side: f32, stem: Rgba, leaf: Rgba, roles: &Roles) -> impl IntoElement + use<> {
    let grain = roles.focus;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let grid = Grid::fit(bounds, (16, 16));
            for (y, row) in LOGO.iter().enumerate() {
                for (x, kind) in row.bytes().enumerate() {
                    let color = match kind {
                        b'T' | b'M' => grain,
                        b'L' => leaf,
                        b'S' => stem,
                        _ => continue,
                    };
                    grid.paint((x, y), color, window);
                }
            }
        },
    )
    .size(px(side))
    .flex_none()
}

/// Başağın bir pikselinin rengi.
#[derive(Clone, Copy, PartialEq)]
enum Shade {
    Stem,
    Full,
    Lit,
    Empty,
    EmptyEdge,
}

/// Başağın tek renkli bir dikdörtgeni.
struct Patch {
    at: Cell,
    size: (usize, usize),
    shade: Shade,
}

/// Her dolulukta başak, `ear_index` sırasıyla. Tarla ekranda yüzden çok başak
/// çizer; desen her karede yeniden hesaplanmaz.
static EARS: LazyLock<Vec<Vec<Patch>>> = LazyLock::new(|| {
    (0..=GRAINS)
        .flat_map(|full| [false, true].map(|growing| patches(&ear_shades(full, growing))))
        .collect()
});

fn ear_index(full: u32, growing: bool) -> usize {
    full.min(GRAINS) as usize * 2 + usize::from(growing)
}

/// Günlük hedef başağı: dolu taneler altın, boşlar soluk. `growing` ise
/// sıradaki tane yarı dolu görünür.
pub fn wheat(full: u32, growing: bool, roles: &Roles) -> impl IntoElement + use<> {
    let roles = *roles;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let grid = Grid::fit(bounds, WHEAT_SIZE);
            // Parçalar üst üste binmez. Tek katmanda çizilirler; yoksa her birinin
            // çizim sırası ayrı aranır ve Tarla'da kaydırma takılır.
            window.paint_layer(|window| {
                for patch in &EARS[ear_index(full, growing)] {
                    let color = match patch.shade {
                        Shade::Stem => roles.growth,
                        Shade::Full => roles.focus,
                        Shade::Lit => roles.focus_light,
                        Shade::Empty => roles.empty,
                        Shade::EmptyEdge => roles.empty_edge,
                    };
                    grid.paint_area(patch.at, patch.size, color, window);
                }
            });
        },
    )
    .size_full()
}

type Shades = [[Option<Shade>; WHEAT_SIZE.0]; WHEAT_SIZE.1];

fn ear_shades(full: u32, growing: bool) -> Shades {
    let mut shades: Shades = [[None; WHEAT_SIZE.0]; WHEAT_SIZE.1];
    for (x, y) in stem_cells() {
        shades[y][x] = Some(Shade::Stem);
    }
    for index in 0..GRAINS {
        let cells = grain_cells(index as usize);
        let has = |x: usize, y: usize| cells.contains(&(x, y));
        for &(x, y) in &cells {
            let lit = !has(x, y - 1) && !has(x - 1, y);
            let inner = has(x + 1, y) && has(x - 1, y) && has(x, y + 1) && has(x, y - 1);
            shades[y][x] = Some(if index < full {
                if lit { Shade::Lit } else { Shade::Full }
            } else if index == full && growing && (x + y) % 2 == 0 {
                Shade::Full
            } else if inner {
                Shade::Empty
            } else {
                Shade::EmptyEdge
            });
        }
    }
    shades
}

/// Aynı renkli komşu pikselleri birleştirir: önce sağa, sonra aşağı uzar.
fn patches(shades: &Shades) -> Vec<Patch> {
    let mut left = *shades;
    let mut patches = Vec::new();
    for y in 0..WHEAT_SIZE.1 {
        for x in 0..WHEAT_SIZE.0 {
            let Some(shade) = left[y][x] else { continue };
            let same = |cell: &&Option<Shade>| **cell == Some(shade);
            let width = left[y][x..].iter().take_while(same).count();
            let height = left[y..]
                .iter()
                .take_while(|row| row[x..x + width].iter().all(|cell| *cell == Some(shade)))
                .count();
            for row in &mut left[y..y + height] {
                row[x..x + width].fill(None);
            }
            patches.push(Patch {
                at: (x, y),
                size: (width, height),
                shade,
            });
        }
    }
    patches
}

/// `X`'leri tek renkle, piksel piksel çizer.
pub fn pattern(rows: &'static [&'static str], color: Rgba) -> impl IntoElement + use<> {
    let columns = rows.first().map_or(0, |row| row.len());
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let grid = Grid::fit(bounds, (columns, rows.len()));
            for cell in pattern_cells(rows, (0, 0), false) {
                grid.paint(cell, color, window);
            }
        },
    )
    .w(px(columns as f32))
    .h(px(rows.len() as f32))
    .flex_none()
}

/// Yan taneler alttan yukarı bir sağda bir solda dizilir, sonuncusu tepededir.
fn grain_cells(index: usize) -> Vec<Cell> {
    if index as u32 == GRAINS - 1 {
        return pattern_cells(&TOP_GRAIN, (6, 6), false);
    }
    let y = 36 - 3 * index;
    if index.is_multiple_of(2) {
        pattern_cells(&SIDE_GRAIN, (9, y), false)
    } else {
        pattern_cells(&SIDE_GRAIN, (3, y), true)
    }
}

fn pattern_cells(pattern: &[&str], (left, top): Cell, mirrored: bool) -> Vec<Cell> {
    let mut cells = Vec::new();
    for (y, row) in pattern.iter().enumerate() {
        for (x, kind) in row.bytes().enumerate() {
            if kind == b'X' {
                let x = if mirrored { row.len() - 1 - x } else { x };
                cells.push((left + x, top + y));
            }
        }
    }
    cells
}

fn stem_cells() -> impl Iterator<Item = Cell> {
    let stem = (14..58).map(|y| (8, y));
    let awns = (0..5)
        .map(|y| (8, y))
        .chain((3..6).flat_map(|y| [(6, y), (10, y)]))
        .chain((1..3).flat_map(|y| [(5, y), (11, y)]));
    let leaf = [
        (9, 53),
        (9, 52),
        (10, 52),
        (10, 51),
        (11, 51),
        (11, 50),
        (12, 50),
        (12, 49),
        (13, 49),
        (13, 48),
        (14, 47),
    ];
    stem.chain(awns).chain(leaf)
}

/// Deseni alana, tam sayı piksellerle ve ortalayarak yerleştirir.
struct Grid {
    origin: gpui_kit::Point<Pixels>,
    cell: f32,
}

impl Grid {
    fn fit(bounds: Bounds<Pixels>, (columns, rows): (usize, usize)) -> Self {
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        let cell = (width / columns as f32).min(height / rows as f32);
        let cell = if cell >= 1. { cell.floor() } else { cell };
        let left = ((width - cell * columns as f32) / 2.).round();
        let top = ((height - cell * rows as f32) / 2.).round();
        Self {
            origin: bounds.origin + point(px(left), px(top)),
            cell,
        }
    }

    fn paint(&self, cell: Cell, color: Rgba, window: &mut Window) {
        self.paint_area(cell, (1, 1), color, window);
    }

    fn paint_area(
        &self,
        (x, y): Cell,
        (columns, rows): (usize, usize),
        color: Rgba,
        window: &mut Window,
    ) {
        let offset = point(px(x as f32 * self.cell), px(y as f32 * self.cell));
        let area = size(px(columns as f32 * self.cell), px(rows as f32 * self.cell));
        window.paint_quad(fill(Bounds::new(self.origin + offset, area), color));
    }
}
