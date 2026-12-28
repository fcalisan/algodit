//! Ana pencere. macOS'un yuvarlak köşeleri ve kendi düğmeleri kaldırılır;
//! çerçeveyi tema çizer.

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, Global, WeakEntity, Window,
    WindowBounds, WindowOptions, px, size,
};

use crate::{model::Model, screens::Shell};

const SIZE: (f32, f32) = (900., 600.);

struct MainWindow {
    handle: AnyWindowHandle,
    shell: WeakEntity<Shell>,
}

impl Global for MainWindow {}

/// Pencereyi öne getirir, kapalıysa açar.
pub fn open_main_window(model: &Entity<Model>, cx: &mut App) {
    if let Some(main) = cx.try_global::<MainWindow>() {
        let handle = main.handle;
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            cx.activate(true);
            return;
        }
    }
    let minimum = size(px(SIZE.0), px(SIZE.1));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, minimum, cx))),
        window_min_size: Some(minimum),
        titlebar: None,
        app_owns_titlebar_drag: true,
        ..Default::default()
    };
    let model = model.clone();
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        square_corners(window);
        cx.new(|cx| Shell::new(model, window, cx))
    });
    cx.spawn(async move |cx| match opening.await {
        Ok((handle, shell)) => cx.update(|cx| {
            let shell = shell.downgrade();
            cx.set_global(MainWindow { handle, shell });
        }),
        Err(error) => eprintln!("pencere açılamadı: {error}"),
    })
    .detach();
    cx.activate(true);
}

/// Ana pencere açıksa `action`'ı onun içinde çalıştırır.
pub fn in_main_window(
    cx: &mut App,
    action: impl FnOnce(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
) {
    let Some(main) = cx.try_global::<MainWindow>() else {
        return;
    };
    let (handle, shell) = (main.handle, main.shell.clone());
    // Kısayol pencere güncellenirken gelir; bitmesini bekle.
    cx.defer(move |cx| {
        handle
            .update(cx, |_, window, cx| {
                shell.update(cx, |shell, cx| action(shell, window, cx)).ok();
            })
            .ok();
    });
}

#[cfg(target_os = "macos")]
fn square_corners(window: &Window) {
    use objc2_app_kit::{NSView, NSWindowStyleMask};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    // SAFETY: Görünüm bu pencereye aittir, pencere açık ve ana iş parçacığındayız.
    let view: &NSView = unsafe { handle.ns_view.cast().as_ref() };
    if let Some(native) = view.window() {
        native.setStyleMask(
            NSWindowStyleMask::Borderless
                | NSWindowStyleMask::Resizable
                | NSWindowStyleMask::Miniaturizable,
        );
        // Biçim değişince klavye odağı düşer; geri ver.
        native.makeFirstResponder(Some(view));
    }
}

#[cfg(not(target_os = "macos"))]
fn square_corners(_: &Window) {}
