//! Kenarlar: Windows 95'te yüzey kabartmalı, öteki temalarda tek çizgidir.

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

    /// Ekrandaki asıl düğme: siyah çerçevenin içinde kalkık. Mac'te çerçeve
    /// düğmenin dışında ve kalındır, Fosfor'da yazı kadar parlak.
    fn raised_primary(self, roles: &Roles) -> Self {
        self.border_1()
            .border_color(roles.ink)
            .shadow(match roles.style {
                Style::Win95 => bump(1., roles),
                Style::Mac => vec![around(4., roles.edge_dark), around(2., roles.surface)],
                Style::Fosfor => vec![around(1., roles.ink)],
            })
    }

    /// Ana pencerenin üstünde duran pencere.
    fn floating(self, roles: &Roles) -> Self {
        self.shadow(match roles.style {
            Style::Win95 => bump(0., roles),
            Style::Mac => vec![dropped(2., roles.edge_dark), line(roles)],
            // Koyu zeminde gölge seçilmez; çerçeve parlar.
            Style::Fosfor => vec![around(1., roles.accent_line)],
        })
    }

    /// Fare basılıyken.
    fn pushed(self, roles: &Roles) -> Self {
        match roles.style {
            Style::Win95 => self.sunken(roles),
            Style::Mac | Style::Fosfor => self.sunken(roles).bg(roles.empty),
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
            Style::Mac | Style::Fosfor => vec![line(roles)],
        })
    }

    /// Listenin başlık satırı.
    fn list_heading(self, roles: &Roles) -> Self {
        let heading = self.bg(roles.surface);
        match roles.style {
            Style::Win95 => heading.raised(roles),
            Style::Mac | Style::Fosfor => heading.border_b_1().border_color(roles.edge_dark),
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
        self.shadow(vec![BoxShadow {
            offset: point(px(0.), px(-3.)),
            ..around(0., roles.accent_line)
        }])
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
    BoxShadow {
        inset: true,
        ..around(1., roles.edge_dark)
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
