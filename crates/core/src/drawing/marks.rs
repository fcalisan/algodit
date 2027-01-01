//! Şemanın çizim sırası. Pencere de SVG de bunu çizer; şekiller tek yerde
//! hesaplandığı için ikisi aynı görünür.

use std::fmt::Write as _;

use super::{Drawing, Form, Kind, Rect, inner_width, label_box, lines};

/// Yazının boyu ve satır yüksekliği.
pub const FONT: f32 = 14.;
pub const LINE: f32 = 20.;
const STROKE: f32 = 1.5;
/// Ok ucunun boyu ve yarı eni.
const HEAD: (f32, f32) = (11., 5.);
/// SVG'nin kenar boşluğu.
const MARGIN: i32 = 12;
/// Elips dört eğriyle çizilir; kolların uzunluğu çemberden gelir.
const ARC: f32 = 0.552_284_8;

/// Rengin görevi; kendisini tema bilir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// Çizgi ve yazı.
    Ink,
    /// Kâğıt.
    Paper,
    /// Etiket rengi.
    Tone(u8),
    /// Etiket renginin açığı, kutunun içi.
    Tint(u8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Move([f32; 2]),
    Line([f32; 2]),
    /// Tutamaklar ve varış.
    Curve([f32; 2], [f32; 2], [f32; 2]),
    Close,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    Fill {
        steps: Vec<Step>,
        ink: Ink,
    },
    Stroke {
        steps: Vec<Step>,
        ink: Ink,
        width: f32,
    },
    /// Tek satır; `center` satırın ortasıdır.
    Text {
        center: [f32; 2],
        line: String,
        ink: Ink,
    },
}

/// Renklerin SVG'deki yazılışı ve yazı tipleri.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    pub ink: String,
    pub paper: String,
    pub tones: Vec<String>,
    pub tints: Vec<String>,
    /// Sırayla denenecek yazı tipleri.
    pub font: String,
}

impl Palette {
    fn color(&self, ink: Ink) -> &str {
        // Temada olmayan etiket, etiketsiz gibi çizilir.
        match ink {
            Ink::Ink => &self.ink,
            Ink::Paper => &self.paper,
            Ink::Tone(tone) => self.tones.get(usize::from(tone)).unwrap_or(&self.ink),
            Ink::Tint(tone) => self.tints.get(usize::from(tone)).unwrap_or(&self.paper),
        }
    }
}

impl Drawing {
    /// Alttan üste.
    pub fn marks(&self) -> Vec<Mark> {
        let mut marks = Vec::new();
        for shape in &self.shapes {
            let line = shape.tone.map_or(Ink::Ink, Ink::Tone);
            match &shape.kind {
                Kind::Box { form, at, text } => {
                    if let Some(steps) = outline(*form, at) {
                        marks.push(Mark::Fill {
                            steps: steps.clone(),
                            ink: shape.tone.map_or(Ink::Paper, Ink::Tint),
                        });
                        marks.push(stroke(steps, line));
                    }
                    let ink = if *form == Form::Plain { line } else { Ink::Ink };
                    write(&mut marks, text, inner_width(*form, at.w), at.center(), ink);
                }
                Kind::Stroke { points } => marks.push(stroke(smooth(points), line)),
                Kind::Arrow { text, head, .. } => {
                    let Some((from, to)) = self.arrow_ends(shape) else {
                        continue;
                    };
                    let tip = head.then(|| arrow_head(from, to));
                    // Çizgi ucun tabanında biter: kalın çizgi ucu kütleştirirdi.
                    let end = tip.as_ref().map_or(to, |(_, base)| *base);
                    marks.push(stroke(vec![Step::Move(from), Step::Line(end)], line));
                    marks.extend(tip.map(|(steps, _)| Mark::Fill { steps, ink: line }));
                    if !text.is_empty() {
                        let at = label_box(text, from, to);
                        let behind = Rect {
                            x: at.x - 4,
                            w: at.w + 8,
                            ..at
                        };
                        let steps = outline(Form::Rectangle, &behind).unwrap_or_default();
                        marks.push(Mark::Fill {
                            steps,
                            ink: Ink::Paper,
                        });
                        write(&mut marks, text, super::WIDEST, at.center(), Ink::Ink);
                    }
                }
            }
        }
        marks
    }
}

fn stroke(steps: Vec<Step>, ink: Ink) -> Mark {
    Mark::Stroke {
        steps,
        ink,
        width: STROKE,
    }
}

fn write(marks: &mut Vec<Mark>, text: &str, width: i32, [x, y]: [f32; 2], ink: Ink) {
    let lines = lines(text, width);
    let top = y - lines.len() as f32 * LINE / 2.;
    for (index, line) in lines
        .into_iter()
        .enumerate()
        .filter(|(_, line)| !line.is_empty())
    {
        let center = [x, top + (index as f32 + 0.5) * LINE];
        marks.push(Mark::Text { center, line, ink });
    }
}

fn outline(form: Form, at: &Rect) -> Option<Vec<Step>> {
    let (left, top) = (at.x as f32, at.y as f32);
    let (right, bottom) = (at.right() as f32, at.bottom() as f32);
    let [cx, cy] = at.center();
    let (dx, dy) = (at.w as f32 / 2. * ARC, at.h as f32 / 2. * ARC);
    match form {
        Form::Plain => None,
        Form::Rectangle => Some(vec![
            Step::Move([left, top]),
            Step::Line([right, top]),
            Step::Line([right, bottom]),
            Step::Line([left, bottom]),
            Step::Close,
        ]),
        Form::Ellipse => Some(vec![
            Step::Move([cx, top]),
            Step::Curve([cx + dx, top], [right, cy - dy], [right, cy]),
            Step::Curve([right, cy + dy], [cx + dx, bottom], [cx, bottom]),
            Step::Curve([cx - dx, bottom], [left, cy + dy], [left, cy]),
            Step::Curve([left, cy - dy], [cx - dx, top], [cx, top]),
            Step::Close,
        ]),
    }
}

/// Elle çizilen çizgi noktaların arasından yumuşak geçer (Catmull-Rom).
fn smooth(points: &[[i32; 2]]) -> Vec<Step> {
    let points: Vec<[f32; 2]> = points.iter().map(|p| p.map(|n| n as f32)).collect();
    let Some(first) = points.first() else {
        return Vec::new();
    };
    let mut steps = vec![Step::Move(*first)];
    if points.len() == 1 {
        // Tek dokunuş da görünsün.
        steps.push(Step::Line([first[0] + 1., first[1]]));
    }
    let at = |index: usize| points[index.min(points.len() - 1)];
    for index in 1..points.len() {
        let (before, from) = (at(index.saturating_sub(2)), at(index - 1));
        let (to, after) = (at(index), at(index + 1));
        let one = [0, 1].map(|n| from[n] + (to[n] - before[n]) / 6.);
        let two = [0, 1].map(|n| to[n] - (after[n] - from[n]) / 6.);
        steps.push(Step::Curve(one, two, to));
    }
    steps
}

/// Ok ucu ve tabanının ortası.
fn arrow_head(from: [f32; 2], to: [f32; 2]) -> (Vec<Step>, [f32; 2]) {
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    let way = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
    let back = HEAD.0.min(length);
    let base = [to[0] - way[0] * back, to[1] - way[1] * back];
    let side = [-way[1] * HEAD.1, way[0] * HEAD.1];
    let steps = vec![
        Step::Move(to),
        Step::Line([base[0] + side[0], base[1] + side[1]]),
        Step::Line([base[0] - side[0], base[1] - side[1]]),
        Step::Close,
    ];
    (steps, base)
}

/// Boş şemanın yerine duran yazının yeri.
const BLANK: Rect = Rect {
    x: 0,
    y: 0,
    w: 260,
    h: 60,
};

fn page(drawing: &Drawing) -> Rect {
    drawing.bounds().unwrap_or(BLANK).grown(MARGIN)
}

/// Şemanın resim olarak eni ve boyu.
pub fn size(drawing: &Drawing) -> [i32; 2] {
    let page = page(drawing);
    [page.w, page.h]
}

/// Şemanın SVG'si. `shown`, kırpılınca görünen parçadır: sol, üst, sağ ve alt
/// kenar, bütünün oranı olarak. Boş şemada yazı durur.
pub fn svg(drawing: &Drawing, palette: &Palette, shown: [f32; 4]) -> String {
    let mut marks = drawing.marks();
    if drawing.bounds().is_none() {
        write(&mut marks, "Boş şema", BLANK.w, BLANK.center(), Ink::Ink);
    }
    let all = page(drawing);
    let (w, h) = (all.w as f32, all.h as f32);
    let [left, top, right, bottom] = shown;
    let (x, y) = (all.x as f32 + w * left, all.y as f32 + h * top);
    let (w, h) = (w * (right - left), h * (bottom - top));
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{}"/>"#,
        palette.paper
    );
    for mark in &marks {
        // `String`'e yazmak hata vermez.
        let _ = match mark {
            Mark::Fill { steps, ink } => {
                write!(
                    svg,
                    r#"<path d="{}" fill="{}"/>"#,
                    path(steps),
                    palette.color(*ink)
                )
            }
            Mark::Stroke { steps, ink, width } => write!(
                svg,
                r#"<path d="{}" fill="none" stroke="{}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"/>"#,
                path(steps),
                palette.color(*ink)
            ),
            Mark::Text {
                center: [x, y],
                line,
                ink,
            } => write!(
                svg,
                r#"<text x="{x}" y="{}" text-anchor="middle" font-family="{}" font-size="{FONT}" fill="{}">{}</text>"#,
                // Küçük harflerin ortası satırın ortasına gelir.
                y + FONT * 0.35,
                escape(&palette.font),
                palette.color(*ink),
                escape(line)
            ),
        };
    }
    svg + "</svg>"
}

fn path(steps: &[Step]) -> String {
    let mut path = String::new();
    for step in steps {
        let _ = match step {
            Step::Move([x, y]) => write!(path, "M{x} {y}"),
            Step::Line([x, y]) => write!(path, "L{x} {y}"),
            Step::Curve([a, b], [c, d], [x, y]) => write!(path, "C{a} {b} {c} {d} {x} {y}"),
            Step::Close => write!(path, "Z"),
        };
    }
    path
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => escaped += "&amp;",
            '<' => escaped += "&lt;",
            '>' => escaped += "&gt;",
            '"' => escaped += "&quot;",
            // XML'de yeri olmayan işaretler bütün dosyayı okunmaz yapardı.
            letter if letter.is_control() => {}
            letter => escaped.push(letter),
        }
    }
    escaped
}
