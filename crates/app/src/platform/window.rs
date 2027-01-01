//! Ana pencere, işlerin pencereleri ve başka programların üstünde açılanlar. macOS'un yuvarlak köşeleri ve kendi
//! düğmeleri kaldırılır; çerçeveyi tema çizer.

use std::collections::HashMap;

use algodit_core::db::{recorder::Shown, search::Target};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, DisplayId, Entity, Global, Pixels,
    Render, Size, WeakEntity, Window, WindowBounds, WindowId, WindowKind, WindowOptions, point, px,
    size,
};

use crate::{
    model::{Model, NewImage, Place},
    platform::{is_driven, noted_app::NotedApp},
    screens::{Capture, ImagePlace, ItemWindow, Player, Shell, Unlock},
};
#[cfg(target_os = "macos")]
use {objc2::rc::Retained, objc2_app_kit::NSView};

const SIZE: (f32, f32) = (900., 600.);
const CAPTURE_SIZE: (f32, f32) = (560., 380.);
const UNLOCK_SIZE: (f32, f32) = (520., 236.);
const IMAGE_SIZE: (f32, f32) = (560., 400.);
/// YouTube oynatıcının en az 480×270 olmasını önerir; gerisi başlık ve alt satır.
const PLAYER_SIZE: (f32, f32) = (504., 366.);
/// Oynatıcının ekranın kenarına uzaklığı.
const PLAYER_GAP: f32 = 20.;
/// Yeni pencere öncekinin bu kadar sağında ve altında açılır.
const STEP: f32 = 28.;

struct MainWindow {
    handle: AnyWindowHandle,
    shell: WeakEntity<Shell>,
}

impl Global for MainWindow {}

/// Başka programların üstünde açılan pencereler, adlarıyla. Açılırken boştur.
#[derive(Default)]
struct Panels(HashMap<&'static str, Option<AnyWindowHandle>>);

impl Global for Panels {}

/// Kendi penceresinde açık duran iş, fikir ve projeler.
#[derive(Default)]
struct ItemWindows(Vec<OpenItem>);

struct OpenItem {
    shown: Shown,
    /// Pencere açılırken boştur.
    window: Option<(AnyWindowHandle, WeakEntity<ItemWindow>)>,
}

impl Global for ItemWindows {}

/// Pencereyi öne getirir, kapalıysa açar.
pub fn open_main_window(model: &Entity<Model>, cx: &mut App) {
    with_main_window(model, cx, |_, _, _| {});
}

/// Ana pencereyi öne getirir, kapalıysa açar; sonra `action`'ı içinde çalıştırır.
pub fn with_main_window(
    model: &Entity<Model>,
    cx: &mut App,
    action: impl FnOnce(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
) {
    if let Some(main) = cx.try_global::<MainWindow>() {
        let handle = main.handle;
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            cx.activate(true);
            return in_main_window(cx, action);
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
            in_main_window(cx, action);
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

/// İşi, fikri ya da projeyi kendi penceresinde açar; zaten açıksa öne getirir.
/// `opener`, açılmasını isteyen penceredir.
pub fn open_item(shown: Shown, model: &Entity<Model>, opener: &Window, cx: &mut App) {
    let open = &cx.default_global::<ItemWindows>().0;
    let last = open.last().and_then(|item| item.window.as_ref());
    let last = last.map(|(handle, _)| *handle);
    if let Some(item) = open.iter().find(|item| item.shown == shown) {
        if let Some((handle, _)) = item.window {
            handle
                .update(cx, |_, window, _| window.activate_window())
                .ok();
        }
        return;
    }
    let (first, minimum) = match shown {
        Shown::Task(_) => ((900., 640.), (760., 500.)),
        Shown::Idea(_) => ((720., 600.), (560., 420.)),
        Shown::Project(_) => ((860., 600.), (700., 420.)),
    };
    let sizes = model.read(cx).data.settings.windows;
    let kept = match shown {
        Shown::Task(_) => sizes.task,
        Shown::Idea(_) => sizes.idea,
        Shown::Project(_) => sizes.project,
    };
    let minimum = size(px(minimum.0), px(minimum.1));
    let wanted = kept.map_or(size(px(first.0), px(first.1)), |[width, height]| {
        size(px(width), px(height))
    });
    // Açan pencere şu an kullanımdadır, ona yeniden girilemez.
    let last = last.and_then(|last| match opener.window_handle() == last {
        true => Some(opener.bounds()),
        false => last.update(cx, |_, window, _| window.bounds()).ok(),
    });
    let (bounds, options) = beside(last, wanted, minimum, opener, cx);
    cx.global_mut::<ItemWindows>().0.push(OpenItem {
        shown,
        window: None,
    });
    let model = model.clone();
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        square_corners(window, false);
        // Çerçeve kalkınca boy 1 piksel büyür; hatırlanan boyut her açılışta uzardı.
        window.resize(bounds.size);
        cx.new(|cx| ItemWindow::new(shown, model, window, cx))
    });
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| {
            let items = &mut cx.global_mut::<ItemWindows>().0;
            match opened {
                Ok((handle, view)) => {
                    if let Some(item) = items.iter_mut().find(|item| item.shown == shown) {
                        item.window = Some((handle, view.downgrade()));
                    }
                }
                Err(error) => {
                    eprintln!("pencere açılamadı: {error}");
                    items.retain(|item| item.shown != shown);
                }
            }
        });
    })
    .detach();
}

/// `last` penceresinin yanında açılacak pencerenin yeri ve ayarları.
pub(super) fn beside(
    last: Option<Bounds<Pixels>>,
    wanted: Size<Pixels>,
    minimum: Size<Pixels>,
    opener: &Window,
    cx: &App,
) -> (Bounds<Pixels>, WindowOptions) {
    let display = opener.display(cx);
    let screen = display.as_ref().map(|display| display.visible_bounds());
    let bounds = place(last, opener.bounds(), wanted.max(&minimum), screen);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(minimum),
        display_id: display.map(|display| display.id()),
        titlebar: None,
        app_owns_titlebar_drag: true,
        ..Default::default()
    };
    (bounds, options)
}

/// Son açılan pencerenin biraz sağ altı. Pencere yoksa ya da oraya sığmıyorsa
/// açanın ortası.
fn place(
    last: Option<Bounds<Pixels>>,
    opener: Bounds<Pixels>,
    wanted: Size<Pixels>,
    screen: Option<Bounds<Pixels>>,
) -> Bounds<Pixels> {
    let wanted = screen.map_or(wanted, |screen| wanted.min(&screen.size));
    let fits =
        |bounds: &Bounds<Pixels>| screen.is_none_or(|screen| bounds.is_contained_within(&screen));
    let beside = last.map(|last| Bounds::new(last.origin + point(px(STEP), px(STEP)), wanted));
    if let Some(beside) = beside.filter(fits) {
        return beside;
    }
    let center = opener.center();
    let mut origin = center - point(wanted.width / 2., wanted.height / 2.);
    if let Some(screen) = screen {
        let last = screen.bottom_right() - point(wanted.width, wanted.height);
        origin.x = origin.x.min(last.x).max(screen.origin.x);
        origin.y = origin.y.min(last.y).max(screen.origin.y);
    }
    Bounds::new(origin, wanted)
}

/// Pencere kapandı; aynı iş yeniden açılabilir.
pub fn forget_item(id: WindowId, cx: &mut App) {
    let items = &mut cx.default_global::<ItemWindows>().0;
    items.retain(|item| {
        item.window
            .as_ref()
            .is_none_or(|(handle, _)| handle.window_id() != id)
    });
}

/// Programdan çıkılırken açık pencerelerdeki son yazıları modele verir.
pub fn put_items_away(cx: &mut App) {
    let items = std::mem::take(&mut cx.default_global::<ItemWindows>().0);
    for (handle, view) in items.into_iter().filter_map(|item| item.window) {
        handle
            .update(cx, |_, window, cx| {
                view.update(cx, |view, cx| view.put_away(window, cx)).ok();
            })
            .ok();
    }
}

/// Hızlı not penceresini açar. Öndeki program şimdi sorulur: pencere açılınca
/// klavyeyi o alır.
pub fn open_capture_window(model: &Entity<Model>, cx: &mut App) {
    let app = NotedApp::front();
    let model = model.clone();
    open_panel("Yeni fikir", CAPTURE_SIZE, cx, |window, cx| {
        Capture::new(app, model, window, cx)
    });
}

/// Kilitli programın sebebini soran pencereyi açar.
pub fn open_unlock_window(model: &Entity<Model>, cx: &mut App) {
    let model = model.clone();
    open_panel("Program kilidi", UNLOCK_SIZE, cx, |window, cx| {
        Unlock::new(model, window, cx)
    });
}

/// Tarayıcıdan gelen görselin yerini soran pencereyi açar.
pub fn open_image_window(model: &Entity<Model>, cx: &mut App) {
    let model = model.clone();
    open_panel("Görseli ekle", IMAGE_SIZE, cx, |window, cx| {
        ImagePlace::new(model, window, cx)
    });
}

/// Müzik bağlantısının oynatıcısını ekranın sağ alt köşesinde açar. Klavyeyi
/// çalışılan pencereden almaz.
pub fn open_player_window(model: &Entity<Model>, cx: &mut App) {
    let display = display_under_mouse().and_then(|id| cx.find_display(id));
    let display = display.or_else(|| cx.primary_display());
    let wanted = size(px(PLAYER_SIZE.0), px(PLAYER_SIZE.1));
    let screen = display.as_ref().map(|display| display.visible_bounds());
    let bounds = screen.map_or(Bounds::new(point(px(0.), px(0.)), wanted), |screen| {
        let corner = screen.bottom_right() - point(px(PLAYER_GAP), px(PLAYER_GAP));
        Bounds::new(corner - point(wanted.width, wanted.height), wanted)
    });
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(wanted),
        display_id: display.map(|display| display.id()),
        titlebar: None,
        app_owns_titlebar_drag: true,
        focus: false,
        ..Default::default()
    };
    let opened = model.clone();
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        square_corners(window, false);
        window.resize(bounds.size);
        cx.new(|cx| Player::new(opened, window, cx))
    });
    let model = model.clone();
    cx.spawn(async move |cx| {
        if let Err(error) = opening.await {
            eprintln!("oynatıcı açılamadı: {error}");
            cx.update(|cx| model.update(cx, |model, cx| model.player_closed(cx)));
        }
    })
    .detach();
}

/// Görseli, penceresi açık olan nota ekler; açık değilse `false` döner.
pub fn add_to_open_note(image: &NewImage, cx: &mut App) -> bool {
    let shown = match image.place {
        Place::On(Target::Task(id)) => Shown::Task(id),
        Place::On(Target::Idea(id)) => Shown::Idea(id),
        Place::On(Target::Project(_)) | Place::NewIdea => return false,
    };
    let items = &cx.default_global::<ItemWindows>().0;
    let item = items.iter().find(|item| item.shown == shown);
    let Some((handle, view)) = item.and_then(|item| item.window.clone()) else {
        return false;
    };
    let added = handle.update(cx, |_, _, cx| {
        view.update(cx, |view, cx| view.append_image(image, cx))
    });
    matches!(added, Ok(Ok(())))
}

/// Pencereyi farenin olduğu ekranda açar, zaten açıksa öne getirir. Algodit öne
/// gelmez; pencere kapanınca klavye önceki programa döner.
fn open_panel<T: Render>(
    title: &'static str,
    (width, height): (f32, f32),
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut Context<T>) -> T + 'static,
) {
    match cx.default_global::<Panels>().0.get(title).copied() {
        // Açılıyor.
        Some(None) => return,
        Some(Some(handle)) => {
            let shown = handle.update(cx, |_, window, _| window.activate_window());
            if shown.is_ok() {
                return;
            }
        }
        None => {}
    }
    cx.default_global::<Panels>().0.insert(title, None);
    // Panel bütün programların üstünde durur ve klavyeyi alır.
    let panel = !is_driven();
    let display_id = display_under_mouse();
    let size = size(px(width), px(height));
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
    let opening = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_window_title(title);
        square_corners(window, panel);
        window.activate_window();
        cx.new(|cx| build(window, cx))
    });
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| match opened {
            Ok((handle, _)) => {
                cx.default_global::<Panels>().0.insert(title, Some(handle));
            }
            Err(error) => {
                eprintln!("“{title}” penceresi açılamadı: {error}");
                cx.default_global::<Panels>().0.remove(title);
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

/// Pencerenin içeriğini çizen macOS görünümü.
#[cfg(target_os = "macos")]
pub fn native_view(window: &Window) -> Option<Retained<NSView>> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return None;
    };
    // SAFETY: Görünüm bu pencereye aittir, pencere açık ve ana iş parçacığındayız.
    unsafe { Retained::retain(handle.ns_view.cast().as_ptr()) }
}

/// `panel`, programı öne getirmeyen penceredir.
#[cfg(target_os = "macos")]
pub(super) fn square_corners(window: &Window, panel: bool) {
    use objc2_app_kit::NSWindowStyleMask;

    let Some(view) = native_view(window) else {
        return;
    };
    if let Some(native) = view.window() {
        native.setStyleMask(if panel {
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel
        } else {
            NSWindowStyleMask::Borderless
                | NSWindowStyleMask::Resizable
                | NSWindowStyleMask::Miniaturizable
        });
        // Biçim değişince klavye odağı düşer; geri ver.
        native.makeFirstResponder(Some(&view));
    }
}

#[cfg(not(target_os = "macos"))]
pub(super) fn square_corners(_: &Window, _: bool) {}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    /// 1920×1080 ekranda, üstte menü çubuğu.
    fn screen() -> Option<Bounds<Pixels>> {
        Some(bounds(0., 31., 1920., 1049.))
    }

    const OPENER: (f32, f32, f32, f32) = (510., 240., 900., 600.);

    fn placed(last: Option<Bounds<Pixels>>, width: f32, height: f32) -> Bounds<Pixels> {
        let (x, y, w, h) = OPENER;
        let wanted = size(px(width), px(height));
        place(last, bounds(x, y, w, h), wanted, screen())
    }

    #[test]
    fn ilk_pencere_acanin_ortasinda_acilir() {
        assert_eq!(placed(None, 700., 400.), bounds(610., 340., 700., 400.));
    }

    #[test]
    fn sonraki_pencere_oncekinin_sag_altinda_acilir() {
        let last = Some(bounds(100., 100., 900., 640.));
        assert_eq!(placed(last, 720., 600.), bounds(128., 128., 720., 600.));
    }

    #[test]
    fn kenara_varan_pencere_ortada_acilir() {
        let near = Some(bounds(991., 411., 900., 640.));
        let expected = bounds(1019., 439., 900., 640.);
        assert_eq!(placed(near, 900., 640.), expected);
        let crossing = Some(bounds(1100., 411., 900., 640.));
        assert_eq!(placed(crossing, 900., 640.), placed(None, 900., 640.));
    }

    #[test]
    fn pencere_ekrandan_tasmaz() {
        let corner = bounds(1700., 900., 900., 600.);
        let wanted = size(px(900.), px(640.));
        let placed = place(None, corner, wanted, screen());
        assert_eq!(placed, bounds(1020., 440., 900., 640.));
        let huge = size(px(3000.), px(2000.));
        assert_eq!(Some(place(None, corner, huge, screen())), screen());
    }
}
