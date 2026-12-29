//! Kenarlar: Windows 95'te yüzey kabartmalı, öteki temalarda tek çizgidir.
//! Klasik Mac'te asıl kenarlar siyah, ayırıcı çizgiler gridir.

use gpui_kit::{BoxShadow, Rgba, Styled, point, px};

use crate::theme::{Roles, Style};

/// Gölgeler sırayla üst üste çizilir: önce iç kenar, sonra dış kenar.
pub trait Bevel: Styled + Sized {
    /// Düğme gibi kalkık.
    fn raised(self, roles: &Roles) -> Self {
        self.shadow(match roles.style {
            Style::Win95 => bump(0., roles),
            Style::Mac | Style::Fosfor => vec![line(roles)],
        })
    }

    /// Düğmenin zemini.
    fn face(self, roles: &Roles) -> Self {
        match roles.style {
            Style::Win95 | Style::Fosfor => self.bg(roles.surface),
            Style::Mac => self.bg(roles.field),
        }
    }

    /// Ekrandaki asıl düğme: siyah çerçevenin içinde kalkık. Mac'te düğmeyi
    /// ikinci ve kalın bir çerçeve sarar, Fosfor'da çerçeve yazı kadar parlak.
    fn raised_primary(self, roles: &Roles) -> Self {
        let framed = |this: Self| this.border_1().border_color(roles.ink);
        match roles.style {
            Style::Win95 => framed(self).shadow(bump(1., roles)),
            Style::Mac => self.shadow(ringed(roles.edge_dark, roles)),
            Style::Fosfor => framed(self).shadow(vec![around(1., roles.ink)]),
        }
    }

    /// Basılamayan düğme. Mac'te kenarı da soluktur.
    fn faded(self, primary: bool, roles: &Roles) -> Self {
        let this = self.text_color(roles.edge_shade);
        match roles.style {
            Style::Win95 | Style::Fosfor => this,
            Style::Mac if primary => this.shadow(ringed(roles.edge_soft, roles)),
            Style::Mac => this.shadow(vec![inner(1., roles.edge_soft)]),
        }
    }

    /// Seçili görünüm gibi basılı duran düğme.
    fn held(self, roles: &Roles) -> Self {
        match roles.style {
            Style::Win95 | Style::Fosfor => self.bg(roles.empty).sunken(roles),
            Style::Mac => self.bg(roles.ink).text_color(roles.field),
        }
    }

    /// Kanban kartı.
    fn card(self, selected: bool, roles: &Roles) -> Self {
        let this = match roles.style {
            Style::Win95 | Style::Fosfor => self.bg(roles.surface).raised(roles),
            Style::Mac => self
                .bg(roles.field)
                .shadow(vec![dropped(1., roles.edge_shade), line(roles)]),
        };
        if selected {
            this.bg(roles.selection).text_color(roles.selection_ink)
        } else {
            this
        }
    }

    /// Ana pencerenin üstünde duran pencere.
    fn floating(self, roles: &Roles) -> Self {
        self.shadow(match roles.style {
            Style::Win95 => bump(0., roles),
            Style::Mac => vec![dropped(3., shade(roles)), line(roles)],
            // Koyu zeminde gölge seçilmez; çerçeve parlar.
            Style::Fosfor => vec![around(1., roles.accent_line)],
        })
    }

    /// Açılır listenin kutusu: ince gölgeli.
    fn popup(self, roles: &Roles) -> Self {
        self.shadow(vec![dropped(1., roles.edge_dark), line(roles)])
    }

    /// Fare basılıyken.
    fn pushed(self, roles: &Roles) -> Self {
        match roles.style {
            Style::Win95 => self.sunken(roles),
            Style::Mac => self
                .sunken(roles)
                .bg(roles.selection)
                .text_color(roles.selection_ink),
            Style::Fosfor => self.sunken(roles).bg(roles.empty),
        }
    }

    /// Klavye odağı düğmenin üstündeyken.
    fn focused(self, roles: &Roles) -> Self {
        let ringed = self.border_1().border_color(roles.accent_line);
        match roles.style {
            Style::Win95 => ringed,
            Style::Mac | Style::Fosfor => ringed.shadow(vec![around(2., roles.accent_line)]),
        }
    }

    /// Giriş kutusu gibi çökük.
    fn sunken(self, roles: &Roles) -> Self {
        self.shadow(match roles.style {
            Style::Win95 => vec![
                edge(2., roles.edge_dark),
                edge(-2., roles.edge_soft),
                edge(1., roles.edge_shade),
                edge(-1., roles.edge_light),
            ],
            Style::Mac | Style::Fosfor => vec![line(roles)],
        })
    }

    /// Durum çubuğu gibi ince çökük.
    fn grooved(self, roles: &Roles) -> Self {
        self.shadow(match roles.style {
            Style::Win95 => vec![edge(1., roles.edge_shade), edge(-1., roles.edge_light)],
            Style::Mac => vec![inner(1., roles.edge_shade)],
            Style::Fosfor => vec![line(roles)],
        })
    }

    /// Listenin başlık satırı.
    fn list_heading(self, roles: &Roles) -> Self {
        let heading = self.bg(roles.surface);
        match roles.style {
            Style::Win95 => heading.raised(roles),
            Style::Mac => heading.border_b_1().border_color(roles.edge_shade),
            Style::Fosfor => heading.border_b_1().border_color(roles.edge_dark),
        }
    }

    /// Bitişik düğmelerin kabı: çizgiler üst üste biner, çift görünmez.
    fn joined(self, roles: &Roles) -> Self {
        match roles.style {
            Style::Win95 => self,
            Style::Mac | Style::Fosfor => self.gap(px(-1.)),
        }
    }

    /// Sürüklenen kartın geleceği yer: üst kenarda kalın çizgi.
    fn insertion_line(self, roles: &Roles) -> Self {
        let mark = BoxShadow {
            offset: point(px(0.), px(-3.)),
            ..around(0., roles.accent_line)
        };
        self.shadow(match roles.style {
            Style::Win95 | Style::Fosfor => vec![mark],
            Style::Mac => vec![mark, line(roles)],
        })
    }
}

impl<T: Styled> Bevel for T {}

/// Kalınlığı `border` olan çerçevenin içinde Windows 95 kabartması.
fn bump(border: f32, roles: &Roles) -> Vec<BoxShadow> {
    vec![
        edge(border + 2., roles.edge_soft),
        edge(-border - 2., roles.edge_shade),
        edge(border + 1., roles.edge_light),
        edge(-border - 1., roles.edge_dark),
    ]
}

/// Dört kenarda tek piksellik çizgi.
fn line(roles: &Roles) -> BoxShadow {
    inner(1., roles.edge_dark)
}

/// Klasik Mac'in asıl düğmesi: kalın çerçeve, boşluk, düğmenin kendi kenarı.
/// Hepsi düğmenin içinde kaldığı için hizası bozulmaz.
fn ringed(color: Rgba, roles: &Roles) -> Vec<BoxShadow> {
    vec![inner(4., color), inner(3., roles.surface), inner(2., color)]
}

/// Pencerenin yere düşen gölgesi; arkası seçilir.
fn shade(roles: &Roles) -> Rgba {
    Rgba {
        a: 0.35,
        ..roles.edge_dark
    }
}

/// Öğenin içinde `width` kalınlığında çerçeve.
fn inner(width: f32, color: Rgba) -> BoxShadow {
    BoxShadow {
        inset: true,
        ..around(width, color)
    }
}

/// Artı değer sol ve üst kenarı, eksi değer sağ ve alt kenarı çizer.
fn edge(offset: f32, color: Rgba) -> BoxShadow {
    BoxShadow {
        inset: true,
        ..dropped(offset, color)
    }
}

/// Sağ alta düşen keskin gölge.
fn dropped(offset: f32, color: Rgba) -> BoxShadow {
    BoxShadow {
        offset: point(px(offset), px(offset)),
        ..around(0., color)
    }
}

/// Öğenin dışını `width` kalınlığında saran çerçeve.
fn around(width: f32, color: Rgba) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(width),
        inset: false,
    }
}
