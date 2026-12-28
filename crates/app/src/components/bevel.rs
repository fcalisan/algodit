//! Kabartma: yüzeyi kalkık ya da çökük gösteren kenarlar.

use gpui_kit::{BoxShadow, Rgba, Styled, point, px};

use crate::theme::Roles;

/// Gölgeler sırayla üst üste çizilir: önce iç kenar, sonra dış kenar.
pub trait Bevel: Styled + Sized {
    /// Düğme gibi kalkık.
    fn raised(self, roles: &Roles) -> Self {
        self.raised_inside(0., roles)
    }

    /// Kalınlığı `border` olan bir çerçevenin içinde kalkık.
    fn raised_inside(self, border: f32, roles: &Roles) -> Self {
        self.shadow(vec![
            edge(border + 2., roles.edge_soft),
            edge(-border - 2., roles.edge_shade),
            edge(border + 1., roles.edge_light),
            edge(-border - 1., roles.edge_dark),
        ])
    }

    /// Giriş kutusu gibi çökük.
    fn sunken(self, roles: &Roles) -> Self {
        self.shadow(vec![
            edge(2., roles.edge_dark),
            edge(-2., roles.edge_soft),
            edge(1., roles.edge_shade),
            edge(-1., roles.edge_light),
        ])
    }

    /// Sürüklenen kartın geleceği yer: üst kenarda kalın çizgi.
    fn insertion_line(self, roles: &Roles) -> Self {
        self.shadow(vec![BoxShadow {
            color: roles.accent_line.into(),
            offset: point(px(0.), px(-3.)),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: false,
        }])
    }

    /// Durum çubuğu gibi ince çökük.
    fn grooved(self, roles: &Roles) -> Self {
        self.shadow(vec![
            edge(1., roles.edge_shade),
            edge(-1., roles.edge_light),
        ])
    }
}

impl<T: Styled> Bevel for T {}

/// Artı değer sol ve üst kenarı, eksi değer sağ ve alt kenarı çizer.
fn edge(offset: f32, color: Rgba) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(offset), px(offset)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: true,
    }
}
