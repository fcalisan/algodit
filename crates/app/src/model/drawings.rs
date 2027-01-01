//! Notlardaki şemalar. Bir kez okunur, sonra her pencere buradaki hâlini
//! gösterir; değişiklik hem buraya hem veritabanı sırasına gider.

use std::{rc::Rc, time::SystemTime};

use algodit_core::{
    db::{self, board::Edit},
    drawing::Drawing,
};
use gpui_kit::{AppContext as _, Context, SharedString};

use super::Model;

/// Okunan şema.
#[derive(Clone)]
pub enum Sketch {
    Loading,
    Ready(Rc<Drawing>),
    /// Okunamadı. Üstüne yazılmasın diye düzenlenemez.
    Broken(SharedString),
}

impl Model {
    /// Yeni şemanın numarası. Satırı, ilk çizilen şeyle yazılır.
    pub fn new_drawing(&mut self) -> i64 {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let id = now.map_or(0, |now| i64::try_from(now.as_micros()).unwrap_or(i64::MAX));
        self.drawings.insert(id, Sketch::Ready(Rc::default()));
        id
    }

    pub fn drawing(&self, id: i64) -> Option<&Sketch> {
        self.drawings.get(&id)
    }

    /// Şemayı okutur. Okunmuş olan yeniden okunmaz: buradaki hâli en yenisidir.
    pub fn read_drawing(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(pool) = self.pool.clone() else {
            return;
        };
        if matches!(
            self.drawings.get(&id),
            Some(Sketch::Loading | Sketch::Ready(_))
        ) {
            return;
        }
        self.drawings.insert(id, Sketch::Loading);
        let reading = cx.background_spawn(async move { db::drawings::load(&pool, &[id]).await });
        cx.spawn(async move |this, cx| {
            let sketch = match reading.await {
                Ok(mut found) => Sketch::Ready(Rc::new(found.pop().unwrap_or_default().1)),
                Err(error) => Sketch::Broken(format!("Şema okunamadı: {error}").into()),
            };
            this.update(cx, |this, cx| {
                this.drawings.insert(id, sketch);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn set_drawing(&mut self, id: i64, drawing: Drawing, cx: &mut Context<Self>) {
        self.drawings
            .insert(id, Sketch::Ready(Rc::new(drawing.clone())));
        self.edit_typed(("sema", id, 0), Edit::SetDrawing { id, drawing }, cx);
        cx.notify();
    }

    /// Şema penceresinin boyu.
    pub fn keep_drawing_size(&mut self, size: [f32; 2]) {
        let mut settings = self.data.settings.clone();
        if settings.windows.drawing != Some(size) {
            settings.windows.drawing = Some(size);
            self.store_settings(settings);
        }
    }
}
