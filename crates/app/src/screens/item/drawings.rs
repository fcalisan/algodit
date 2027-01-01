//! Notlardaki şemalar: ekleme, açma, değişince yeniden çizme.

use std::rc::Rc;

use algodit_core::drawing::{address, id_of};
use gpui_kit::{App, Context, Window};

use super::ItemWindow;
use crate::{model::Sketch, platform::drawing_window};

impl ItemWindow {
    /// Nota boş bir şema ekler ve penceresini açar.
    pub(super) fn add_drawing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.body.clone() else {
            return;
        };
        let id = self.model.update(cx, |model, _| model.new_drawing());
        editor.update(cx, |editor, cx| {
            editor.insert_image(&address(id), "Şema", cx);
        });
        self.open_drawing(id, window, cx);
    }

    pub(super) fn open_drawing(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let title = format!("Şema: {}", self.title).into();
        drawing_window::open_drawing(id, title, &self.model, window, cx);
    }

    pub(super) fn selected_drawing(&self, cx: &App) -> Option<i64> {
        id_of(&self.body.as_ref()?.read(cx).selected_image()?.name)
    }

    /// Penceresinde değişen şemayı notta da yeniler.
    pub(super) fn sync_drawings(&mut self, cx: &mut Context<Self>) {
        let Some(body) = self.body.clone() else {
            return;
        };
        for name in body.read(cx).image_names() {
            let Some(id) = id_of(&name) else { continue };
            let Some(Sketch::Ready(drawing)) = self.model.read(cx).drawing(id) else {
                continue;
            };
            let drawing = drawing.clone();
            let known = self.sketches.insert(id, drawing.clone());
            if known.is_none_or(|known| !Rc::ptr_eq(&known, &drawing)) {
                body.update(cx, |body, cx| body.reload_image(&name, cx));
            }
        }
    }
}
