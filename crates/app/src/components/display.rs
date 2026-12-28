//! Yedi parçalı kırmızı gösterge: kalan süre ve puan.

use gpui_kit::{
    AnyElement, InteractiveElement as _, IntoElement, ParentElement as _, PathBuilder, Pixels,
    Point, Role, StatefulInteractiveElement as _, Styled as _, canvas, div, point, px,
};

use crate::{components::bevel::Bevel as _, theme::Roles};

/// Bir rakamın çizim ölçüsü: 10×20 birim, aralarında 2 birim boşluk.
const DIGIT: f32 = 10.;
const HEIGHT: f32 = 20.;
const SPACE: f32 = 2.;

/// Parçalar a-g sırasıyla: üst, sağ üst, sağ alt, alt, sol alt, sol üst, orta.
const SEGMENTS: [&[(f32, f32)]; 7] = [
    &[(1., 0.), (9., 0.), (7., 2.), (3., 2.)],
    &[(10., 1.), (10., 9.), (8., 7.5), (8., 3.)],
    &[(10., 11.), (10., 19.), (8., 17.), (8., 12.5)],
    &[(1., 20.), (9., 20.), (7., 18.), (3., 18.)],
    &[(0., 11.), (0., 19.), (2., 17.), (2., 12.5)],
    &[(0., 1.), (0., 9.), (2., 7.5), (2., 3.)],
    &[
        (1., 10.),
        (2.5, 9.),
        (7.5, 9.),
        (9., 10.),
        (7.5, 11.),
        (2.5, 11.),
    ],
];

/// Rakamların yanan parçaları; en sağdaki bit `a`.
const DIGITS: [u8; 10] = [
    0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111,
    0b1111111, 0b1101111,
];

/// `text` yalnızca rakam ve `:` içerir; `label` ekran okuyucu içindir.
pub fn display(
    id: &'static str,
    text: String,
    label: String,
    height: f32,
    roles: &Roles,
) -> AnyElement {
    let (on, off) = (roles.display, roles.display_dim);
    let scale = height / HEIGHT;
    let units: f32 = text.chars().map(advance).sum::<f32>() - SPACE;
    div()
        .id(id)
        .role(Role::Label)
        .aria_label(label)
        .flex_none()
        .bg(roles.display_ground)
        .grooved(roles)
        .px_2()
        .py(px(6.))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let mut left = 0.;
                    for ch in text.chars() {
                        let at = |(x, y): (f32, f32)| {
                            bounds.origin + point(px((left + x) * scale), px(y * scale))
                        };
                        if let Some(digit) = ch.to_digit(10) {
                            for (index, shape) in SEGMENTS.iter().enumerate() {
                                let lit = DIGITS[digit as usize] >> index & 1 == 1;
                                paint(
                                    shape.iter().copied().map(at),
                                    if lit { on } else { off },
                                    window,
                                );
                            }
                        } else {
                            for top in [6., 12.] {
                                let dot = [(0., top), (2., top), (2., top + 2.), (0., top + 2.)];
                                paint(dot.into_iter().map(at), on, window);
                            }
                        }
                        left += advance(ch);
                    }
                },
            )
            .w(px(units * scale))
            .h(px(height)),
        )
        .into_any_element()
}

fn advance(ch: char) -> f32 {
    if ch == ':' { SPACE * 2. } else { DIGIT + SPACE }
}

fn paint(
    points: impl Iterator<Item = Point<Pixels>>,
    color: gpui_kit::Rgba,
    window: &mut gpui_kit::Window,
) {
    let points: Vec<_> = points.collect();
    let mut builder = PathBuilder::fill();
    builder.add_polygon(&points, true);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}
