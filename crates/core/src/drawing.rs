//! Şema: kutular, oklar ve serbest çizgiler.
//!
//! Burada renk ve yazı tipi yoktur. Ok kutuya numarasıyla bağlıdır, yeri her
//! çizimde hesaplanır; bu yüzden kutu taşınınca ok da gider.

mod layout;
mod marks;
mod text;

use serde::{Deserialize, Serialize};

pub use marks::{FONT, Ink, LINE, Mark, Palette, Step, size, svg};
pub use text::Added;

/// Yazının kutunun kenarına uzaklığı.
const PAD: (i32, i32) = (14, 12);
/// Kendiliğinden boylanan kutuda satırın en uzun hâli.
const WIDEST: i32 = 200;
const LEAST: (i32, i32) = (100, 44);
/// Alttan üste giden okun istediği boşluk; dizilen kutuların arası daha açıktır.
const TALL: i32 = 40;
/// Elle küçültülen kutunun sınırı.
const SMALLEST: i32 = 20;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Drawing {
    /// Alttan üste.
    pub shapes: Vec<Shape>,
    /// Yazıdan şema kutusunda son duran yazı.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    pub id: u32,
    /// Temanın etiket renklerinden biri; yoksa yazı rengindedir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<u8>,
    #[serde(flatten)]
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Kind {
    Box {
        form: Form,
        at: Rect,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
    },
    Stroke {
        points: Vec<[i32; 2]>,
    },
    Arrow {
        from: End,
        to: End,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
        /// Ucu var mı?
        head: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Rectangle,
    Ellipse,
    /// Çerçevesiz yazı.
    Plain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum End {
    Shape(u32),
    Point([i32; 2]),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

const SCHEME: &str = "sema:";

/// Şemanın nottaki adresi.
pub fn address(id: i64) -> String {
    format!("{SCHEME}{id}")
}

/// Adresin gösterdiği şema. Başka bir şeyin adresiyse boştur.
pub fn id_of(address: &str) -> Option<i64> {
    address.strip_prefix(SCHEME)?.parse().ok()
}

/// Notun gösterdiği şemalar.
pub fn ids_in(note: &str) -> Vec<i64> {
    let digits = |rest: &str| {
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..end].parse().ok()
    };
    note.split(SCHEME).skip(1).filter_map(digits).collect()
}

impl Rect {
    /// Karşılıklı iki köşesinden.
    pub fn between(a: [i32; 2], b: [i32; 2]) -> Self {
        Self {
            x: a[0].min(b[0]),
            y: a[1].min(b[1]),
            w: (a[0] - b[0]).abs(),
            h: (a[1] - b[1]).abs(),
        }
    }

    fn around(points: &[[i32; 2]]) -> Option<Self> {
        let first = points.first()?;
        Some(
            points
                .iter()
                .fold(Self::between(*first, *first), |all, point| {
                    all.union(Self::between(*point, *point))
                }),
        )
    }

    pub fn right(&self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }

    pub fn center(&self) -> [f32; 2] {
        [
            self.x as f32 + self.w as f32 / 2.,
            self.y as f32 + self.h as f32 / 2.,
        ]
    }

    pub fn union(self, other: Self) -> Self {
        Self::between(
            [self.x.min(other.x), self.y.min(other.y)],
            [
                self.right().max(other.right()),
                self.bottom().max(other.bottom()),
            ],
        )
    }

    pub fn grown(self, by: i32) -> Self {
        Self {
            x: self.x - by,
            y: self.y - by,
            w: self.w + 2 * by,
            h: self.h + 2 * by,
        }
    }

    pub fn holds(&self, [x, y]: [i32; 2]) -> bool {
        (self.x..=self.right()).contains(&x) && (self.y..=self.bottom()).contains(&y)
    }

    fn encloses(&self, other: &Self) -> bool {
        self.holds([other.x, other.y]) && self.holds([other.right(), other.bottom()])
    }
}

impl Drawing {
    pub fn get(&self, id: u32) -> Option<&Shape> {
        self.shapes.iter().find(|shape| shape.id == id)
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut Shape> {
        self.shapes.iter_mut().find(|shape| shape.id == id)
    }

    /// En üste ekler ve numarasını verir.
    pub fn add(&mut self, kind: Kind, tone: Option<u8>) -> u32 {
        let id = self.shapes.iter().map(|shape| shape.id).max().unwrap_or(0) + 1;
        self.shapes.push(Shape { id, tone, kind });
        id
    }

    /// Kutular bağlı oklarıyla birlikte silinir.
    pub fn remove(&mut self, ids: &[u32]) {
        let gone = |end: &End| matches!(end, End::Shape(id) if ids.contains(id));
        self.shapes.retain(|shape| {
            let loose =
                matches!(&shape.kind, Kind::Arrow { from, to, .. } if gone(from) || gone(to));
            !loose && !ids.contains(&shape.id)
        });
    }

    /// Kopyaları ekler ve numaralarını verir. Oklar kopyalanan kutuya bağlanır.
    pub fn duplicate(&mut self, ids: &[u32], by: [i32; 2]) -> Vec<u32> {
        let next = self.shapes.iter().map(|shape| shape.id).max().unwrap_or(0) + 1;
        let copied: Vec<Shape> = self
            .shapes
            .iter()
            .filter(|s| ids.contains(&s.id))
            .cloned()
            .collect();
        let numbers: Vec<(u32, u32)> = (next..)
            .zip(&copied)
            .map(|(new, old)| (old.id, new))
            .collect();
        for mut shape in copied {
            let renumber = |id: u32| {
                numbers
                    .iter()
                    .find(|(old, _)| *old == id)
                    .map(|(_, new)| *new)
            };
            shape.id = renumber(shape.id).unwrap_or(shape.id);
            if let Kind::Arrow { from, to, .. } = &mut shape.kind {
                for end in [from, to] {
                    if let End::Shape(id) = end {
                        *id = renumber(*id).unwrap_or(*id);
                    }
                }
            }
            self.shapes.push(shape);
        }
        let new: Vec<u32> = numbers.into_iter().map(|(_, new)| new).collect();
        self.shift(&new, by);
        new
    }

    pub fn shift(&mut self, ids: &[u32], [dx, dy]: [i32; 2]) {
        let moved = |[x, y]: [i32; 2]| [x + dx, y + dy];
        for shape in self
            .shapes
            .iter_mut()
            .filter(|shape| ids.contains(&shape.id))
        {
            match &mut shape.kind {
                Kind::Box { at, .. } => [at.x, at.y] = moved([at.x, at.y]),
                Kind::Stroke { points } => points.iter_mut().for_each(|p| *p = moved(*p)),
                Kind::Arrow { from, to, .. } => {
                    for end in [from, to] {
                        if let End::Point(point) = end {
                            *point = moved(*point);
                        }
                    }
                }
            }
        }
    }

    /// Kutunun sağ alt köşesini taşır.
    pub fn resize(&mut self, id: u32, corner: [i32; 2]) {
        if let Some(Kind::Box { at, .. }) = self.get_mut(id).map(|shape| &mut shape.kind) {
            at.w = (corner[0] - at.x).max(SMALLEST);
            at.h = (corner[1] - at.y).max(SMALLEST);
        }
    }

    pub fn set_tone(&mut self, ids: &[u32], tone: Option<u8>) {
        for shape in self
            .shapes
            .iter_mut()
            .filter(|shape| ids.contains(&shape.id))
        {
            shape.tone = tone;
        }
    }

    pub fn text_of(&self, id: u32) -> Option<&str> {
        match &self.get(id)?.kind {
            Kind::Box { text, .. } | Kind::Arrow { text, .. } => Some(text),
            Kind::Stroke { .. } => None,
        }
    }

    /// Yazının yazıldığı yer: kutunun kendisi ya da okun ortası.
    pub fn text_place(&self, id: u32) -> Option<Rect> {
        let shape = self.get(id)?;
        match &shape.kind {
            Kind::Box { at, .. } => Some(*at),
            Kind::Arrow { text, .. } => {
                let (from, to) = self.arrow_ends(shape)?;
                Some(label_box(text, from, to))
            }
            Kind::Stroke { .. } => None,
        }
    }

    /// Boyu elle değiştirilmemiş kutu ve çerçevesiz yazı, yazısı kadardır. Ötekiler
    /// yalnızca yazı sığmıyorsa büyür. Ortası yerinde kalır. Boş bırakılan
    /// çerçevesiz yazı silinir.
    pub fn set_text(&mut self, id: u32, new: &str) {
        let new = new.trim();
        let Some(shape) = self.get_mut(id) else {
            return;
        };
        match &mut shape.kind {
            Kind::Box {
                form: Form::Plain, ..
            } if new.is_empty() => self.remove(&[id]),
            Kind::Box { form, at, text } => {
                let own = (at.w, at.h) == size_for(text, *form);
                new.clone_into(text);
                let (w, h) = match form {
                    _ if own => size_for(new, *form),
                    Form::Plain => size_for(new, *form),
                    _ => {
                        let lines = lines(new, inner_width(*form, at.w));
                        let (least, _) = size_for(new, *form);
                        let needed = outer_height(*form, lines.len());
                        // Kelime sığmıyorsa en de büyür.
                        match lines
                            .iter()
                            .any(|line| line_width(line) > inner_width(*form, at.w))
                        {
                            true => (at.w.max(least), at.h.max(size_for(new, *form).1)),
                            false => (at.w, at.h.max(needed)),
                        }
                    }
                };
                at.x -= (w - at.w) / 2;
                at.y -= (h - at.h) / 2;
                (at.w, at.h) = (w, h);
            }
            Kind::Arrow { text, .. } => new.clone_into(text),
            Kind::Stroke { .. } => {}
        }
    }

    /// Noktanın üstünde durduğu en üstteki şekil. Çizgiye `near` kadar yakınlık yeter.
    pub fn hit(&self, point: [i32; 2], near: f32) -> Option<u32> {
        let at = point.map(|n| n as f32);
        let found = self.shapes.iter().rev().find(|shape| match &shape.kind {
            Kind::Box { form, at: rect, .. } => inside(*form, rect, at),
            Kind::Stroke { points } => {
                let points: Vec<_> = points.iter().map(|p| p.map(|n| n as f32)).collect();
                match &points[..] {
                    [only] => distance(at, *only, *only) <= near,
                    points => points
                        .windows(2)
                        .any(|pair| distance(at, pair[0], pair[1]) <= near),
                }
            }
            Kind::Arrow { text, .. } => self.arrow_ends(shape).is_some_and(|(from, to)| {
                distance(at, from, to) <= near
                    || (!text.is_empty() && label_box(text, from, to).holds(point))
            }),
        });
        found.map(|shape| shape.id)
    }

    /// Okun bağlanabileceği kutu.
    pub fn box_at(&self, point: [i32; 2]) -> Option<u32> {
        let at = point.map(|n| n as f32);
        let found = self.shapes.iter().rev().find(|shape| {
            matches!(&shape.kind, Kind::Box { form, at: rect, .. } if inside(*form, rect, at))
        });
        found.map(|shape| shape.id)
    }

    /// Tamamı dikdörtgenin içinde kalanlar.
    pub fn within(&self, rect: &Rect) -> Vec<u32> {
        let shapes = self.shapes.iter();
        let inside =
            shapes.filter(|shape| self.bounds_of(shape).is_some_and(|b| rect.encloses(&b)));
        inside.map(|shape| shape.id).collect()
    }

    pub fn bounds_of(&self, shape: &Shape) -> Option<Rect> {
        match &shape.kind {
            Kind::Box { at, .. } => Some(*at),
            Kind::Stroke { points } => Rect::around(points),
            Kind::Arrow { text, .. } => {
                let (from, to) = self.arrow_ends(shape)?;
                let line =
                    Rect::between(from.map(|n| n.round() as i32), to.map(|n| n.round() as i32));
                Some(match text.is_empty() {
                    true => line,
                    false => line.union(label_box(text, from, to)),
                })
            }
        }
    }

    pub fn bounds(&self) -> Option<Rect> {
        let all = self.shapes.iter().filter_map(|shape| self.bounds_of(shape));
        all.reduce(Rect::union)
    }

    /// Okun görünen iki ucu. İki kutu, birbirine bakan kenarlarının ortasından
    /// bağlanır. Üst üste binmiş kutuların arasında ok görünmez.
    pub fn arrow_ends(&self, shape: &Shape) -> Option<([f32; 2], [f32; 2])> {
        let Kind::Arrow { from, to, .. } = &shape.kind else {
            return None;
        };
        let (from, to) = match (self.place_of(from)?, self.place_of(to)?) {
            (Place::Box(a, one), Place::Box(b, two)) => {
                facing((a, &one), (b, &two), self.beside(shape, from, to))?
            }
            (Place::Box(form, at), Place::Point(point)) => (edge_toward(form, &at, point)?, point),
            (Place::Point(point), Place::Box(form, at)) => (point, edge_toward(form, &at, point)?),
            (Place::Point(from), Place::Point(to)) => (from, to),
        };
        let length = (to[0] - from[0]).hypot(to[1] - from[1]);
        (length >= 1.).then_some((from, to))
    }

    fn place_of(&self, end: &End) -> Option<Place> {
        match end {
            End::Point(point) => Some(Place::Point(point.map(|n| n as f32))),
            End::Shape(id) => match &self.get(*id)?.kind {
                Kind::Box { form, at, .. } => Some(Place::Box(*form, *at)),
                _ => None,
            },
        }
    }

    /// Aynı iki kutu arasındaki oklar üst üste binmez, yan yana durur.
    fn beside(&self, shape: &Shape, from: &End, to: &End) -> f32 {
        let (End::Shape(a), End::Shape(b)) = (from, to) else {
            return 0.;
        };
        let pair = |shape: &&Shape| match &shape.kind {
            Kind::Arrow {
                from: End::Shape(x),
                to: End::Shape(y),
                ..
            } => (x, y) == (a, b) || (x, y) == (b, a),
            _ => false,
        };
        let same: Vec<u32> = self
            .shapes
            .iter()
            .filter(pair)
            .map(|shape| shape.id)
            .collect();
        let index = same.iter().position(|id| *id == shape.id).unwrap_or(0);
        (index as f32 - (same.len() - 1) as f32 / 2.) * 18.
    }

    /// Kutuları bağlantılarına göre yukarıdan aşağı dizer. Serbest çizgiler ve
    /// bağlantısız yazılar yerinde kalır.
    pub fn arrange(&mut self) {
        let links = self.links();
        let linked = |id: u32| links.iter().any(|(a, b)| *a == id || *b == id);
        let boxes: Vec<(u32, Rect)> = self
            .shapes
            .iter()
            .filter_map(|shape| match &shape.kind {
                Kind::Box { form, at, .. } if *form != Form::Plain || linked(shape.id) => {
                    Some((shape.id, *at))
                }
                _ => None,
            })
            .collect();
        let Some(all) = boxes.iter().map(|(_, at)| *at).reduce(Rect::union) else {
            return;
        };
        self.place(
            &boxes.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            [all.x, all.y],
        );
    }

    fn links(&self) -> Vec<(u32, u32)> {
        let link = |shape: &Shape| match &shape.kind {
            Kind::Arrow {
                from: End::Shape(a),
                to: End::Shape(b),
                ..
            } => Some((*a, *b)),
            _ => None,
        };
        self.shapes.iter().filter_map(link).collect()
    }

    /// Verilen kutuları sol üst köşesi `origin` olacak şekilde dizer.
    fn place(&mut self, ids: &[u32], origin: [i32; 2]) {
        let index = |id: u32| ids.iter().position(|known| *known == id);
        let links: Vec<(usize, usize)> = self
            .links()
            .into_iter()
            .filter_map(|(a, b)| Some((index(a)?, index(b)?)))
            .collect();
        let size = |id: &u32| match self.get(*id).map(|shape| &shape.kind) {
            Some(Kind::Box { at, .. }) => (at.w, at.h),
            _ => (0, 0),
        };
        let sizes: Vec<(i32, i32)> = ids.iter().map(size).collect();
        for (id, [x, y]) in ids.iter().zip(layout::arrange(&sizes, &links)) {
            if let Some(Kind::Box { at, .. }) = self.get_mut(*id).map(|shape| &mut shape.kind) {
                (at.x, at.y) = (origin[0] + x, origin[1] + y);
            }
        }
    }
}

// ----- Yazının yeri -----

/// Harfin eni. Yazı tipi temaya göre değişir; satırlar her temada ve PDF'te aynı
/// yerden bölünsün diye en geniş olanına yakın bir tahmin kullanılır.
fn letter_width(letter: char) -> f32 {
    FONT * match letter {
        'i' | 'ı' | 'l' | 'j' | '.' | ',' | ':' | '\'' | '|' => 0.5,
        'm' | 'w' | 'M' | 'W' | '@' | '%' => 0.9,
        letter if letter.is_uppercase() => 0.72,
        letter if (letter as u32) >= 0x2e80 => 1.1,
        _ => 0.6,
    }
}

fn line_width(line: &str) -> i32 {
    line.chars().map(letter_width).sum::<f32>().ceil() as i32
}

/// Yazıyı `width` genişliğine böler. Kelime bölünmez, sığmasa da tek satırda durur.
pub(crate) fn lines(text: &str, width: i32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let longer = format!("{line} {word}");
            if line.is_empty() {
                line = word.to_owned();
            } else if line_width(&longer) <= width {
                line = longer;
            } else {
                lines.push(std::mem::replace(&mut line, word.to_owned()));
            }
        }
        lines.push(line);
    }
    lines
}

fn inner_width(form: Form, width: i32) -> i32 {
    match form {
        Form::Rectangle => width - 2 * PAD.0,
        // Elipsin içine sığan dikdörtgen.
        Form::Ellipse => (width as f32 / std::f32::consts::SQRT_2) as i32 - 8,
        Form::Plain => width,
    }
}

fn outer_height(form: Form, lines: usize) -> i32 {
    let text = i32::try_from(lines).unwrap_or(1).max(1) * LINE as i32;
    match form {
        Form::Rectangle => text + 2 * PAD.1,
        Form::Ellipse => ((text + 8) as f32 * std::f32::consts::SQRT_2) as i32,
        Form::Plain => text,
    }
}

/// Yazıya göre boy. En 20'nin katıdır: ortası ızgaraya oturur, alt alta duran
/// kutuların arasındaki ok dik olur.
pub fn size_for(text: &str, form: Form) -> (i32, i32) {
    let lines = lines(text, WIDEST);
    let widest = lines.iter().map(|line| line_width(line)).max().unwrap_or(0);
    let height = outer_height(form, lines.len());
    let (width, least) = match form {
        Form::Rectangle => (widest + 2 * PAD.0, LEAST),
        Form::Ellipse => (
            ((widest + 8) as f32 * std::f32::consts::SQRT_2) as i32,
            LEAST,
        ),
        Form::Plain => (widest, (20, LINE as i32)),
    };
    let up = |n: i32, step: i32| n.div_euclid(step) * step + if n % step == 0 { 0 } else { step };
    (up(width.max(least.0), 20), up(height.max(least.1), 4))
}

/// Ok yazısının yeri: çizginin ortası.
fn label_box(text: &str, from: [f32; 2], to: [f32; 2]) -> Rect {
    let lines = lines(text, WIDEST);
    let width = lines.iter().map(|line| line_width(line)).max().unwrap_or(0);
    let height = i32::try_from(lines.len()).unwrap_or(1) * LINE as i32;
    Rect {
        x: f32::midpoint(from[0], to[0]) as i32 - width / 2,
        y: f32::midpoint(from[1], to[1]) as i32 - height / 2,
        w: width,
        h: height,
    }
}

// ----- Geometri -----

fn inside(form: Form, rect: &Rect, [x, y]: [f32; 2]) -> bool {
    let [cx, cy] = rect.center();
    let (dx, dy) = (
        (x - cx) / (rect.w as f32 / 2.),
        (y - cy) / (rect.h as f32 / 2.),
    );
    match form {
        Form::Ellipse => dx * dx + dy * dy <= 1.,
        Form::Rectangle | Form::Plain => dx.abs() <= 1. && dy.abs() <= 1.,
    }
}

/// Noktanın doğru parçasına uzaklığı.
fn distance([x, y]: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx * dx + dy * dy;
    let t = if length == 0. {
        0.
    } else {
        (((x - a[0]) * dx + (y - a[1]) * dy) / length).clamp(0., 1.)
    };
    (x - a[0] - t * dx).hypot(y - a[1] - t * dy)
}

/// Okun ucundaki şey.
enum Place {
    Point([f32; 2]),
    Box(Form, Rect),
}

/// Bakan kenarlar. Arada bir satırlık yer varsa ok alttan üste gider: yandan çıkan
/// ok komşu kutuların üstünden geçerdi. `beside`, kenarın ortasından kaymadır.
fn facing(
    (a, one): (Form, &Rect),
    (b, two): (Form, &Rect),
    beside: f32,
) -> Option<([f32; 2], [f32; 2])> {
    let across = (two.x - one.right()).max(one.x - two.right());
    let along = (two.y - one.bottom()).max(one.y - two.bottom());
    if across.max(along) < 1 {
        return None;
    }
    let (from, to) = (one.center(), two.center());
    if along >= TALL || along >= across {
        let way = (to[1] - from[1]).signum();
        let at = |form, rect: &Rect, [x, y]: [f32; 2], way: f32| {
            let depth = depth(form, beside, rect.w as f32, rect.h as f32);
            [x + beside, y + way * depth]
        };
        Some((at(a, one, from, way), at(b, two, to, -way)))
    } else {
        let way = (to[0] - from[0]).signum();
        let at = |form, rect: &Rect, [x, y]: [f32; 2], way: f32| {
            let depth = depth(form, beside, rect.h as f32, rect.w as f32);
            [x + way * depth, y + beside]
        };
        Some((at(a, one, from, way), at(b, two, to, -way)))
    }
}

/// Kenarın ortasından `aside` kadar kayınca şeklin ortadan uzaklığı.
fn depth(form: Form, aside: f32, width: f32, height: f32) -> f32 {
    let aside = (aside / (width / 2.)).clamp(-1., 1.);
    match form {
        Form::Ellipse => height / 2. * (1. - aside * aside).sqrt(),
        Form::Rectangle | Form::Plain => height / 2.,
    }
}

/// Kutunun ortasından noktaya giden çizginin kutudan çıktığı yer.
fn edge_toward(form: Form, rect: &Rect, point: [f32; 2]) -> Option<[f32; 2]> {
    if inside(form, rect, point) {
        return None;
    }
    let center = rect.center();
    let way = [point[0] - center[0], point[1] - center[1]];
    let scaled = [way[0] / (rect.w as f32 / 2.), way[1] / (rect.h as f32 / 2.)];
    let far = match form {
        Form::Ellipse => scaled[0].hypot(scaled[1]),
        Form::Rectangle | Form::Plain => scaled[0].abs().max(scaled[1].abs()),
    };
    Some([center[0] + way[0] / far, center[1] + way[1] / far])
}

#[cfg(test)]
mod tests;
