//! Şemanın çizilişi: notta resim olarak, kendi penceresinde doğrudan.

use std::{collections::HashMap, sync::Arc};

use algodit_core::drawing::{self, Drawing, FONT, LINE, Mark, Step};
use gpui_kit::{
    App, Asset, Bounds, DevicePixels, Entity, Global, ImageCacheError, ImageSource, IntoElement,
    LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Point, RenderImage, SharedString,
    StrokeOptions, Styled as _, SvgSize, TextAlign, TextRun, Window, WindowId, canvas, font, point,
    px, size,
};

use crate::{
    model::{Model, Sketch},
    theme::ActiveSkin as _,
};

/// Şemanın SVG'sini resme çevirir. Yazı tiplerini bulmak zaman alır, arka planda
/// yapılır.
struct Raster;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Wanted {
    svg: String,
    size: (i32, i32),
    /// Resmi bekleyen pencere. Ortak resimde yalnızca ilk bekleyen uyanırdı.
    window: WindowId,
}

impl Asset for Raster {
    type Source = Wanted;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load(wanted: Wanted, cx: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        let renderer = cx.svg_renderer();
        async move {
            let problem = |error: &dyn std::fmt::Display| {
                ImageCacheError::Asset(format!("Şema çizilemedi: {error}").into())
            };
            let parsed = renderer
                .parse_svg(wanted.svg.as_bytes())
                .map_err(|error| problem(&error))?;
            let (width, height) = wanted.size;
            let size = SvgSize::ExactSize(size(DevicePixels(width), DevicePixels(height)));
            renderer
                .render_parsed(&parsed, size)
                .map_err(|error| problem(&error))
        }
    }
}

/// Pencerelerin beklediği resimler. Çizilirken şema yeniden değişirse eskisini kimse
/// almaz; önbellekten çıkarılmazsa program kapanana kadar dururdu.
#[derive(Default)]
struct Awaited(HashMap<(i64, WindowId), Wanted>);

impl Global for Awaited {}

impl Awaited {
    fn only(id: i64, wanted: &Wanted, cx: &mut App) {
        let open: Vec<WindowId> = cx.windows().iter().map(|one| one.window_id()).collect();
        let awaited = &mut cx.default_global::<Self>().0;
        let stale: Vec<_> = awaited
            .extract_if(|(other, window), old| {
                !open.contains(window) || (*other, *window) == (id, wanted.window) && old != wanted
            })
            .collect();
        awaited.insert((id, wanted.window), wanted.clone());
        for (_, old) in stale {
            cx.remove_asset::<Raster>(&old);
        }
    }

    fn forget(id: i64, wanted: &Wanted, cx: &mut App) {
        cx.default_global::<Self>().0.remove(&(id, wanted.window));
        cx.remove_asset::<Raster>(wanted);
    }
}

/// Resmin piksel olarak boyu. Dev şema küçültülür, yoksa yüzlerce MB tutardı.
fn pixels(size: [i32; 2], scale: f32) -> [i32; 2] {
    const MOST: f32 = 4096. * 4096.;
    const LONGEST: f32 = 8192.;
    let [width, height] = size.map(|side| side as f32 * scale);
    let fit = (MOST / (width * height))
        .sqrt()
        .min(LONGEST / width.max(height))
        .min(1.);
    [width, height].map(|side| ((side * fit).round() as i32).max(1))
}

/// Notun gösterdiği şema. Okunmadıysa okutur.
pub fn sketch_source(id: i64, model: &Entity<Model>) -> ImageSource {
    let model = model.clone();
    ImageSource::from(move |window: &mut Window, cx: &mut App| {
        let drawing = match model.read(cx).drawing(id) {
            None => {
                model.update(cx, |model, cx| model.read_drawing(id, cx));
                return None;
            }
            Some(Sketch::Loading) => return None,
            Some(Sketch::Broken(problem)) => {
                return Some(Err(ImageCacheError::Asset(problem.clone())));
            }
            Some(Sketch::Ready(drawing)) => drawing.clone(),
        };
        // Editör resmin bir pikselini ekranın bir pikseline koyar.
        let scale = window.scale_factor();
        let [width, height] = pixels(drawing::size(&drawing), scale);
        let wanted = Wanted {
            svg: drawing::svg(&drawing, &cx.skin().palette(), [0., 0., 1., 1.]),
            size: (width, height),
            window: window.window_handle().window_id(),
        };
        Awaited::only(id, &wanted, cx);
        let image = window.use_asset::<Raster>(&wanted, cx)?;
        // Resmi artık not tutar.
        Awaited::forget(id, &wanted, cx);
        Some(image)
    })
}

/// Şemayı `origin` noktasından başlayarak, verilen ölçekte çizer.
pub fn paint_marks(
    marks: &[Mark],
    origin: Point<Pixels>,
    scale: f32,
    window: &mut Window,
    cx: &mut App,
) {
    let at = |[x, y]: [f32; 2]| origin + point(px(x * scale), px(y * scale));
    let build = |mut path: PathBuilder, steps: &[Step]| {
        for step in steps {
            match *step {
                Step::Move(to) => path.move_to(at(to)),
                Step::Line(to) => path.line_to(at(to)),
                Step::Curve(one, two, to) => path.cubic_bezier_to(at(to), at(one), at(two)),
                Step::Close => path.close(),
            }
        }
        path.build().ok()
    };
    for mark in marks {
        match mark {
            Mark::Fill { steps, ink } => {
                let color = cx.skin().drawing_ink(*ink);
                if let Some(path) = build(PathBuilder::fill(), steps) {
                    window.paint_path(path, color);
                }
            }
            Mark::Stroke { steps, ink, width } => {
                let color = cx.skin().drawing_ink(*ink);
                let style = PathStyle::Stroke(StrokeOptions {
                    line_width: width * scale,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Default::default()
                });
                if let Some(path) = build(PathBuilder::default().with_style(style), steps) {
                    window.paint_path(path, color);
                }
            }
            Mark::Text { center, line, ink } => {
                let skin = cx.skin();
                let run = TextRun {
                    len: line.len(),
                    font: font(skin.font.notes.clone()),
                    color: skin.drawing_ink(*ink).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let text = SharedString::from(line.clone());
                let text_system = window.text_system().clone();
                let line = text_system.shape_line(text, px(FONT * scale), &[run], None);
                let height = px(LINE * scale);
                let corner = at(*center) - point(line.width / 2., height / 2.);
                line.paint(corner, height, TextAlign::Left, None, window, cx)
                    .ok();
            }
        }
    }
}

/// Küçük, yerine sığdırılan şema.
pub fn sketch(drawing: &Drawing) -> impl IntoElement + use<> {
    let marks = drawing.marks();
    let all = drawing.bounds().unwrap_or_default();
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window, cx| {
            let across = f32::from(bounds.size.width) / all.w.max(1) as f32;
            let along = f32::from(bounds.size.height) / all.h.max(1) as f32;
            let scale = across.min(along).min(1.);
            let [x, y] = all.center().map(|n| px(n * scale));
            paint_marks(&marks, bounds.center() - point(x, y), scale, window, cx);
        },
    )
    .size_full()
}
