//! Ana pencere ve hızlı yakalama penceresi. macOS'un yuvarlak köşeleri ve kendi
//! düğmeleri kaldırılır; çerçeveyi tema çizer.

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, DisplayId, Entity, Global, WeakEntity,
    Window, WindowBounds, WindowId, WindowKind, WindowOptions, px, size,
};

use crate::{
    model::Model,
    platform::is_driven,
    screens::{Capture, Shell},
};

const SIZE: (f32, f32) = (900., 600.);
const CAPTURE_SIZE: (f32, f32) = (520., 118.);

struct MainWindow {
    handle: AnyWindowHandle,
    shell: WeakEntity<Shell>,
}

impl Global for MainWindow {}

/// Hızlı yakalama penceresi; açılırken boştur.
struct CaptureWindow(Option<AnyWindowHandle>);

impl Global for CaptureWindow {}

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
        square_corners(window, false);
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

/// Kapanan pencere ana pencere mi?
pub fn is_main_window(id: WindowId, cx: &App) -> bool {
    cx.try_global::<MainWindow>()
        .is_some_and(|main| main.handle.window_id() == id)
}

/// Hızlı yakalama penceresini farenin olduğu ekranda açar. Algodit öne gelmez;
/// pencere kapanınca klavye önceki programa döner.
pub fn open_capture_window(model: &Entity<Model>, cx: &mut App) {
    if let Some(CaptureWindow(open)) = cx.try_global() {
        let Some(handle) = *open else {
            return;
        };
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            return;
        }
    }
    cx.set_global(CaptureWindow(None));
    // Panel bütün programların üstünde durur ve klavyeyi alır.
    let panel = !is_driven();
    let display_id = display_under_mouse();
    let size = size(px(CAPTURE_SIZE.0), px(CAPTURE_SIZE.1));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            display_id, size, cx,
        ))),
        display_id,
        titlebar: None,
        kind: if panel {
            WindowKind::PopUp
        } else {
            WindowKind::Normal
        },
        is_resizable: false,
        // Köşeleri düzeltildikten sonra gösterilir.
        show: false,
        focus: false,
        ..Default::default()
    };
    let model = model.clone();
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_window_title("Yeni fikir");
        square_corners(window, panel);
        window.activate_window();
        cx.new(|cx| Capture::new(model, window, cx))
    });
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| match opened {
            Ok((handle, _)) => cx.set_global(CaptureWindow(Some(handle))),
            Err(error) => {
                eprintln!("hızlı yakalama penceresi açılamadı: {error}");
                cx.remove_global::<CaptureWindow>();
            }
        });
    })
    .detach();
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

/// `panel`, programı öne getirmeyen penceredir.
#[cfg(target_os = "macos")]
fn square_corners(window: &Window, panel: bool) {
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
        native.setStyleMask(if panel {
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel
        } else {
            NSWindowStyleMask::Borderless
                | NSWindowStyleMask::Resizable
                | NSWindowStyleMask::Miniaturizable
        });
        // Biçim değişince klavye odağı düşer; geri ver.
        native.makeFirstResponder(Some(view));
    }
}

#[cfg(not(target_os = "macos"))]
fn square_corners(_: &Window, _: bool) {}

#[cfg(target_os = "macos")]
fn display_under_mouse() -> Option<DisplayId> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSEvent, NSScreen};
    use objc2_foundation::{NSNumber, NSPointInRect, ns_string};

    let mouse = NSEvent::mouseLocation();
    let screens = NSScreen::screens(MainThreadMarker::new()?);
    let screen = screens
        .iter()
        .find(|screen| NSPointInRect(mouse, screen.frame()))?;
    let number = screen
        .deviceDescription()
        .objectForKey(ns_string!("NSScreenNumber"))?;
    let number = number.downcast_ref::<NSNumber>()?.unsignedIntValue();
    Some(DisplayId::new(number.into()))
}

#[cfg(not(target_os = "macos"))]
fn display_under_mouse() -> Option<DisplayId> {
    None
}
