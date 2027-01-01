//! Şemaların pencereleri.

use std::collections::HashMap;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Entity, Global, SharedString, WeakEntity, Window,
    WindowId, px, size,
};

use super::window::{beside, square_corners};
use crate::{model::Model, screens::DrawingWindow};

type Opened = (AnyWindowHandle, WeakEntity<DrawingWindow>);

/// Açık şemalar. Pencere açılırken boştur.
#[derive(Default)]
struct DrawingWindows(HashMap<i64, Option<Opened>>);

impl Global for DrawingWindows {}

/// Şemayı kendi penceresinde açar; zaten açıksa öne getirir. `opener`, şemanın
/// durduğu notun penceresidir.
pub fn open_drawing(
    id: i64,
    title: SharedString,
    model: &Entity<Model>,
    opener: &Window,
    cx: &mut App,
) {
    if let Some(opened) = cx.default_global::<DrawingWindows>().0.get(&id).cloned() {
        if let Some((handle, _)) = opened {
            handle
                .update(cx, |_, window, _| window.activate_window())
                .ok();
        }
        return;
    }
    let kept = model.read(cx).data.settings.windows.drawing;
    let [width, height] = kept.unwrap_or([920., 640.]);
    let (bounds, options) = beside(
        Some(opener.bounds()),
        size(px(width), px(height)),
        size(px(720.), px(440.)),
        opener,
        cx,
    );
    cx.default_global::<DrawingWindows>().0.insert(id, None);
    let model = model.clone();
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        square_corners(window, false);
        // Çerçeve kalkınca boy 1 piksel büyür; hatırlanan boyut her açılışta uzardı.
        window.resize(bounds.size);
        cx.new(|cx| DrawingWindow::new(id, title, model, window, cx))
    });
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| {
            let windows = &mut cx.default_global::<DrawingWindows>().0;
            match opened {
                Ok((handle, view)) => {
                    windows.insert(id, Some((handle, view.downgrade())));
                }
                Err(error) => {
                    eprintln!("şema penceresi açılamadı: {error}");
                    windows.remove(&id);
                }
            }
        });
    })
    .detach();
}

/// Pencere kapandı; aynı şema yeniden açılabilir.
pub fn forget_drawing(id: WindowId, cx: &mut App) {
    let windows = &mut cx.default_global::<DrawingWindows>().0;
    windows.retain(|_, opened| {
        opened
            .as_ref()
            .is_none_or(|(handle, _)| handle.window_id() != id)
    });
}

/// Programdan çıkılırken açık pencerelerin boyunu modele verir.
pub fn put_drawings_away(cx: &mut App) {
    let windows = std::mem::take(&mut cx.default_global::<DrawingWindows>().0);
    for (handle, view) in windows.into_values().flatten() {
        handle
            .update(cx, |_, window, cx| {
                view.update(cx, |view, cx| view.put_away(window, cx)).ok();
            })
            .ok();
    }
}
