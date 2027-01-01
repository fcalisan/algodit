//! How an image is shown: width, alignment and crop, written after its address as in
//! `resim:kedi.png?en=60&hiza=orta&kirp=10-0-90-75`. The image itself is never changed.

use std::ops::Range;

/// Narrowest width, in percent of the text.
pub const MIN_WIDTH: f32 = 5.0;

/// Where an image narrower than the text goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// At the start of the line.
    #[default]
    Left,
    /// In the middle.
    Center,
    /// At the end of the line.
    Right,
}

impl Align {
    /// Width, in percent of the text, of an image whose free edge is dragged to `x`, a fraction of
    /// the text's width.
    #[must_use]
    pub fn width_at(self, x: f32) -> f32 {
        let width = match self {
            Self::Left => x,
            Self::Center => (x - 0.5).abs() * 2.0,
            Self::Right => 1.0 - x,
        };
        (width * 100.0).round().clamp(MIN_WIDTH, 100.0)
    }
}

/// Visible part of an image: its edges as fractions of the whole, from the top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(missing_docs)]
pub struct Crop {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Crop {
    /// The whole image.
    pub const FULL: Self = Self {
        left: 0.0,
        top: 0.0,
        right: 1.0,
        bottom: 1.0,
    };

    /// Visible fraction of the width.
    #[must_use]
    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    /// Visible fraction of the height.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    /// The crop once dragged `by` a fraction of the image. `grip` says which edge moves on each
    /// axis: -1 for the left or top one, 1 for the right or bottom one; `(0, 0)` moves the whole
    /// frame. At least `least` stays visible.
    #[must_use]
    pub fn dragged(self, grip: (i8, i8), by: (f32, f32), least: (f32, f32)) -> Self {
        let axis = |low: f32, high: f32, edge: i8, by: f32, least: f32| match edge {
            -1 => ((low + by).clamp(0.0, (high - least).max(0.0)), high),
            1 => (low, (high + by).clamp((low + least).min(1.0), 1.0)),
            _ if grip == (0, 0) => {
                let by = by.clamp(-low, 1.0 - high);
                (low + by, high + by)
            }
            _ => (low, high),
        };
        let (left, right) = axis(self.left, self.right, grip.0, by.0, least.0);
        let (top, bottom) = axis(self.top, self.bottom, grip.1, by.1, least.1);
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Visible columns and rows of an image of this size in pixels. At least one pixel stays.
    pub(crate) fn pixels(&self, width: usize, height: usize) -> (Range<usize>, Range<usize>) {
        let part = |from: f32, to: f32, length: usize| {
            let at = |edge: f32| (edge * length as f32).round() as usize;
            let start = at(from).min(length.saturating_sub(1));
            start..at(to).clamp(start + 1, length.max(start + 1))
        };
        (
            part(self.left, self.right, width),
            part(self.top, self.bottom, height),
        )
    }

    fn edges(&self) -> [f32; 4] {
        [self.left, self.top, self.right, self.bottom]
    }

    /// Reads `left-top-right-bottom`, in percent.
    fn read(text: &str) -> Option<Self> {
        let edges: Vec<f32> = text
            .split('-')
            .map(|edge| edge.parse::<f32>().ok().map(|percent| percent / 100.0))
            .collect::<Option<_>>()?;
        let [left, top, right, bottom] = edges[..] else {
            return None;
        };
        let inside = |edge: f32| (0.0..=1.0).contains(&edge);
        let valid = [left, top, right, bottom].into_iter().all(inside);
        (valid && left < right && top < bottom).then_some(Self {
            left,
            top,
            right,
            bottom,
        })
    }
}

/// How an image is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageLook {
    /// Width in percent of the text; `None` for the size of the image itself.
    pub width: Option<f32>,
    /// Horizontal placement.
    pub align: Align,
    /// Visible part.
    pub crop: Crop,
}

impl Default for ImageLook {
    fn default() -> Self {
        Self {
            width: None,
            align: Align::Left,
            crop: Crop::FULL,
        }
    }
}

impl ImageLook {
    /// Changes the visible part and keeps the scale of the image.
    pub fn recrop(&mut self, crop: Crop) {
        let ratio = crop.width() / self.crop.width();
        self.width = self
            .width
            .map(|width| (width * ratio).clamp(MIN_WIDTH, 100.0));
        self.crop = crop;
    }

    /// Splits the `src` of an image into its address and its look. An address with parameters of
    /// its own is left whole.
    #[must_use]
    pub fn read(src: &str) -> (&str, Self) {
        let parsed = src
            .split_once('?')
            .and_then(|(name, look)| Some((name, Self::parse(look)?)));
        parsed.unwrap_or((src, Self::default()))
    }

    fn parse(text: &str) -> Option<Self> {
        let mut look = Self::default();
        for part in text.split('&') {
            match part.split_once('=')? {
                ("en", width) => {
                    let width: f32 = width.parse().ok()?;
                    look.width = Some(width.clamp(MIN_WIDTH, 100.0));
                }
                ("hiza", "orta") => look.align = Align::Center,
                ("hiza", "sag") => look.align = Align::Right,
                ("kirp", crop) => look.crop = Crop::read(crop)?,
                _ => return None,
            }
        }
        Some(look)
    }

    /// The `src` of the image at the address `name`.
    #[must_use]
    pub fn write(&self, name: &str) -> String {
        let mut parts = Vec::new();
        if let Some(width) = self.width {
            parts.push(format!("en={}", width.round()));
        }
        match self.align {
            Align::Left => {}
            Align::Center => parts.push("hiza=orta".to_owned()),
            Align::Right => parts.push("hiza=sag".to_owned()),
        }
        // A tenth of a percent is finer than a pixel on the screen.
        let edges = self.crop.edges().map(|edge| (edge * 1000.0).round() / 10.0);
        #[allow(clippy::float_cmp)]
        if edges != [0.0, 0.0, 100.0, 100.0] {
            parts.push(format!("kirp={}", edges.map(|e| e.to_string()).join("-")));
        }
        if parts.is_empty() {
            name.to_owned()
        } else {
            format!("{name}?{}", parts.join("&"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Align, Crop, ImageLook, MIN_WIDTH};
    use crate::document::{Editor, Node};

    #[test]
    fn gorunum_markdowndan_gecer() {
        let look = ImageLook {
            width: Some(35.0),
            align: Align::Right,
            crop: Crop {
                left: 0.25,
                ..Crop::FULL
            },
        };
        let mut editor = Editor::new(Node::from_markdown("yazı"));
        let path = editor.insert_image(&look.write("resim:a1.png"), "kedi", None);
        editor.set_image_attr(&path, "title", "Alt & yazı", true);
        let markdown = editor.doc().to_markdown();
        assert_eq!(
            markdown,
            "yazı\n\n![kedi](resim:a1.png?en=35&hiza=sag&kirp=25-0-100-100 \"Alt & yazı\")"
        );
        let doc = Node::from_markdown(&markdown);
        let src = doc.content[1].attrs["src"].as_str().unwrap();
        assert_eq!(ImageLook::read(src), ("resim:a1.png", look));
        assert_eq!(doc.to_markdown(), markdown);
    }

    #[test]
    fn genislik_serbest_kenara_gore() {
        assert_eq!(Align::Left.width_at(0.6), 60.0);
        assert_eq!(Align::Right.width_at(0.6), 40.0);
        assert_eq!(Align::Center.width_at(0.8), 60.0);
        assert_eq!(Align::Center.width_at(0.2), 60.0);
        assert_eq!(Align::Left.width_at(3.0), 100.0);
        assert_eq!(Align::Left.width_at(-1.0), MIN_WIDTH);
    }

    #[test]
    fn kirpma_resmin_disina_cikmaz() {
        let crop = Crop {
            left: 0.25,
            top: 0.25,
            right: 0.75,
            bottom: 0.75,
        };
        let least = (0.125, 0.125);
        let edges = |grip, by| crop.dragged(grip, by, least).edges();
        assert_eq!(edges((-1, 0), (0.125, 0.5)), [0.375, 0.25, 0.75, 0.75]);
        assert_eq!(edges((-1, -1), (-9.0, -9.0)), [0.0, 0.0, 0.75, 0.75]);
        assert_eq!(edges((-1, 0), (9.0, 0.0)), [0.625, 0.25, 0.75, 0.75]);
        assert_eq!(edges((1, 1), (-9.0, 9.0)), [0.25, 0.25, 0.375, 1.0]);
        assert_eq!(edges((0, 0), (0.5, -0.125)), [0.5, 0.125, 1.0, 0.625]);
    }

    #[test]
    fn gorunum_yazilip_geri_okunur() {
        let look = ImageLook {
            width: Some(60.0),
            align: Align::Center,
            crop: Crop {
                left: 0.105,
                top: 0.0,
                right: 0.9,
                bottom: 0.75,
            },
        };
        let src = look.write("resim:42");
        assert_eq!(src, "resim:42?en=60&hiza=orta&kirp=10.5-0-90-75");
        let (name, back) = ImageLook::read(&src);
        assert_eq!(name, "resim:42");
        assert_eq!(back.write(name), src);
        assert_eq!(ImageLook::default().write("resim:42"), "resim:42");
    }

    #[test]
    fn taninmayan_ya_da_bozuk_ek_adreste_kalir() {
        for src in [
            "https://a.com/x.png?size=1&en=5",
            "resim:1?kirp=50-0-40-100",
            "resim:1?en=",
        ] {
            assert_eq!(ImageLook::read(src), (src, ImageLook::default()));
        }
    }
}
