//! Yazıdan şema: her satır bir zincirdir.
//!
//! ```text
//! Giriş -> Ana sayfa -> Ayarlar
//! Giriş -> Hata: parola yanlış
//! (Başla) -> Giriş
//! Giriş -- Kayıt
//! ```

use super::{Drawing, End, Form, Kind, Rect, size_for};

/// Yeni kutuların eskilerin altında bıraktığı boşluk.
const GAP: i32 = 60;

/// Yazının şemaya kattıkları.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Added {
    pub boxes: Vec<u32>,
    pub arrows: Vec<u32>,
}

struct Name {
    text: String,
    form: Option<Form>,
}

struct Chain {
    names: Vec<Name>,
    /// Her bağın ucu var mı? Adlardan bir eksiktir.
    heads: Vec<bool>,
    /// Son bağın yazısı.
    label: String,
}

impl Drawing {
    /// Yazıdaki kutuları ve okları ekler. Aynı adlı kutu varsa o kullanılır, var
    /// olan ok bir daha çizilmez; yani yazı yeniden eklenince yalnızca yenileri gelir.
    /// Hatalı satır varsa hiçbir şey değişmez.
    pub fn add_text(&mut self, text: &str) -> Result<Added, String> {
        let mut chains = Vec::new();
        for (index, line) in text.lines().enumerate() {
            if !line.trim().is_empty() {
                let chain =
                    read(line).map_err(|problem| format!("{}. satır: {problem}", index + 1))?;
                chains.push(chain);
            }
        }
        let below = self.bounds();
        let mut added = Added::default();
        for chain in chains {
            let boxes: Vec<u32> = chain
                .names
                .iter()
                .map(|name| self.named(name, &mut added))
                .collect();
            let last = chain.heads.len().saturating_sub(1);
            for (index, (pair, head)) in boxes.windows(2).zip(chain.heads).enumerate() {
                let arrow = Kind::Arrow {
                    from: End::Shape(pair[0]),
                    to: End::Shape(pair[1]),
                    text: if index == last {
                        chain.label.clone()
                    } else {
                        String::new()
                    },
                    head,
                };
                if !self.shapes.iter().any(|shape| shape.kind == arrow) {
                    added.arrows.push(self.add(arrow, None));
                }
            }
        }
        let origin = below.map_or([0, 0], |all| [all.x, all.bottom() + GAP]);
        self.place(&added.boxes, origin);
        Ok(added)
    }

    fn named(&mut self, name: &Name, added: &mut Added) -> u32 {
        let known = self.shapes.iter().find(|shape| match &shape.kind {
            Kind::Box { text, .. } => clean(text) == name.text,
            _ => false,
        });
        if let Some(id) = known.map(|shape| shape.id) {
            // Kutunun biçimi yazının herhangi bir satırında söylenebilir.
            if let Some(wanted) = name.form
                && added.boxes.contains(&id)
                && let Some(Kind::Box { form, at, .. }) =
                    self.get_mut(id).map(|shape| &mut shape.kind)
            {
                *form = wanted;
                (at.w, at.h) = size_for(&name.text, wanted);
            }
            return id;
        }
        let form = name.form.unwrap_or(Form::Rectangle);
        let (w, h) = size_for(&name.text, form);
        let at = Rect { x: 0, y: 0, w, h };
        let text = name.text.clone();
        let id = self.add(Kind::Box { form, at, text }, None);
        added.boxes.push(id);
        id
    }
}

fn clean(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn read(line: &str) -> Result<Chain, String> {
    let (mut parts, mut heads) = (Vec::new(), Vec::new());
    let mut rest = line;
    while let Some((at, length, head)) = next_link(rest) {
        parts.push(&rest[..at]);
        heads.push(head);
        rest = &rest[at + length..];
    }
    // İki nokta yalnızca oktan sonra ve ardında boşluk varken yazıyı ayırır:
    // "Saat 10:30" bir kutudur.
    let label = match rest.split_once(": ") {
        Some((name, label)) if !heads.is_empty() => {
            rest = name;
            clean(label)
        }
        _ => String::new(),
    };
    parts.push(rest);
    let count = parts.len();
    let mut names = Vec::with_capacity(count);
    for (index, part) in parts.into_iter().enumerate() {
        let name = name(part);
        if name.text.is_empty() {
            return Err(match index {
                0 if count > 1 => "okun solunda ad yok.".into(),
                index if index + 1 == count => "okun sağında ad yok.".into(),
                _ => "iki okun arasında ad yok.".into(),
            });
        }
        names.push(name);
    }
    if let Some(pair) = names.windows(2).find(|pair| pair[0].text == pair[1].text) {
        return Err(format!("“{}” kendine bağlanamaz.", pair[0].text));
    }
    Ok(Chain {
        names,
        heads,
        label,
    })
}

/// Sıradaki bağın yeri, uzunluğu ve ucu olup olmadığı.
fn next_link(text: &str) -> Option<(usize, usize, bool)> {
    const LINKS: [(&str, bool); 4] = [("-->", true), ("->", true), ("→", true), ("--", false)];
    let found = LINKS
        .iter()
        .filter_map(|(link, head)| Some((text.find(link)?, link.len(), *head)));
    // Aynı yerde başlıyorlarsa uzun olanı: "-->" içinde "--" de vardır.
    found.min_by_key(|(at, length, _)| (*at, std::cmp::Reverse(*length)))
}

fn name(part: &str) -> Name {
    let part = part.trim();
    let within = |open: char, close: char| part.strip_prefix(open)?.strip_suffix(close);
    match (within('(', ')'), within('[', ']')) {
        (Some(text), _) => Name {
            text: clean(text),
            form: Some(Form::Ellipse),
        },
        (_, Some(text)) => Name {
            text: clean(text),
            form: Some(Form::Rectangle),
        },
        _ => Name {
            text: clean(part),
            form: None,
        },
    }
}
