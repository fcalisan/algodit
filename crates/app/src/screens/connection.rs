//! Veritabanına ulaşılamadığında görünen ekran.

use algodit_core::config;
use gpui_kit::{AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, div};

use crate::{
    components::controls::{button, dialog},
    model::Connection,
    screens::Shell,
    theme::ActiveSkin as _,
};

impl Shell {
    pub(super) fn connection_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        let centered = div().flex_1().flex().items_center().justify_center();
        let Connection::Failed(reason) = &self.model.read(cx).connection else {
            return centered
                .child("Veritabanına bağlanılıyor…")
                .into_any_element();
        };
        let model = self.model.clone();
        let file = config::path()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        centered
            .child(
                dialog("Veritabanına ulaşılamıyor")
                    .child("PostgreSQL çalışıyor mu? Başlattıktan sonra tekrar dene.")
                    .child(
                        div()
                            .text_color(cx.skin().roles.ink_muted)
                            .child(reason.clone()),
                    )
                    .child(
                        div()
                            .text_color(cx.skin().roles.ink_muted)
                            .child(format!("Adres şu dosyada: {file}")),
                    )
                    .child(
                        div().flex().justify_end().child(
                            button("tekrar-dene", "Tekrar dene").primary().on_click(
                                move |_, _, cx| model.update(cx, |model, cx| model.connect(cx)),
                            ),
                        ),
                    ),
            )
            .into_any_element()
    }
}
