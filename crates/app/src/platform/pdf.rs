//! Sayfayı PDF yapar. macOS'un tarayıcı bileşeni sayfayı ekranda göstermeden
//! A4'e böler.

/// PDF'in baytları. Ana iş parçacığında çalışmalıdır. Sayfadaki betik çalışmaz.
#[cfg(target_os = "macos")]
pub use imp::write;

#[cfg(not(target_os = "macos"))]
pub async fn write(
    _: String,
    _: String,
    _: gpui_kit::BackgroundExecutor,
) -> Result<Vec<u8>, String> {
    Err("PDF yalnızca macOS'ta yazılır.".into())
}

#[cfg(target_os = "macos")]
mod imp {
    use std::{
        env, fs,
        path::PathBuf,
        process,
        sync::atomic::{AtomicU32, Ordering},
        time::Duration,
    };

    use gpui_kit::BackgroundExecutor;
    use objc2::{
        DefinedClass as _, MainThreadMarker, MainThreadOnly, define_class, msg_send,
        rc::Retained,
        runtime::{AnyObject, Bool},
        sel,
    };
    use objc2_app_kit::{
        NSBackingStoreType, NSPrintInfo, NSPrintJobSavingURL, NSPrintOperation, NSPrintSaveJob,
        NSWindow, NSWindowStyleMask,
    };
    use objc2_foundation::{NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL};
    use objc2_web_kit::{WKWebView, WKWebViewConfiguration, WKWebsiteDataStore};
    use smol::channel::{Sender, unbounded};

    /// A4, nokta olarak.
    const PAPER: NSSize = NSSize::new(595.28, 841.89);
    const MARGIN: f64 = 51.;
    const LOOK_EVERY: Duration = Duration::from_millis(20);
    const LOAD_WAIT: Duration = Duration::from_secs(20);
    const PRINT_WAIT: Duration = Duration::from_secs(60);

    define_class!(
        /// Yazdırmanın bittiğini duyar.
        // SAFETY: NSObject alt sınıfa koşul koymaz, `Drop` yazılmadı.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[ivars = Sender<bool>]
        struct Listener;

        impl Listener {
            // SAFETY: İmza `didRunSelector` için belgelenendir.
            #[unsafe(method(printed:success:context:))]
            fn on_printed(&self, _: &NSPrintOperation, success: Bool, _: *mut AnyObject) {
                self.ivars().try_send(success.as_bool()).ok();
            }
        }

        // SAFETY: Protokolün ek koşulu yok.
        unsafe impl NSObjectProtocol for Listener {}
    );

    pub async fn write(
        page: String,
        name: String,
        executor: BackgroundExecutor,
    ) -> Result<Vec<u8>, String> {
        let thread = MainThreadMarker::new().ok_or("PDF ana iş parçacığında yazılmadı.")?;
        let frame = NSRect::new(NSPoint::ZERO, PAPER);
        // SAFETY: Ana iş parçacığındayız; sayfa tek bir yazıdır, adresi yoktur.
        let view = unsafe {
            let config = WKWebViewConfiguration::new(thread);
            config.setWebsiteDataStore(&WKWebsiteDataStore::nonPersistentDataStore(thread));
            config
                .defaultWebpagePreferences()
                .setAllowsContentJavaScript(false);
            let view =
                WKWebView::initWithFrame_configuration(WKWebView::alloc(thread), frame, &config);
            view.loadHTMLString_baseURL(&NSString::from_str(&page), None);
            view
        };
        let mut waited = Duration::ZERO;
        // SAFETY: Yalnızca sayfanın durumunu okur.
        while unsafe { view.isLoading() } {
            if waited >= LOAD_WAIT {
                return Err("sayfa hazırlanamadı.".into());
            }
            executor.timer(LOOK_EVERY).await;
            waited += LOOK_EVERY;
        }

        let part = temporary();
        let (said, printed) = unbounded();
        let listener = Listener::alloc(thread).set_ivars(said);
        // SAFETY: Üst sınıf NSObject'tir, `init` koşulsuzdur.
        let listener: Retained<Listener> = unsafe { msg_send![super(listener), init] };
        // SAFETY: Ana iş parçacığındayız. Pencere hiç gösterilmez; o, dinleyici ve
        // sayfa iş bitene kadar bu işlevde yaşar.
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(thread),
                frame,
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                true,
            );
            window.setReleasedWhenClosed(false);
            let job = view.printOperationWithPrintInfo(&print_info(&part));
            job.setJobTitle(Some(&NSString::from_str(&name)));
            job.setShowsPrintPanel(false);
            job.setShowsProgressPanel(false);
            // Boyutu olmayan görünüm boş sayfa basar.
            if let Some(view) = job.view() {
                view.setFrame(frame);
            }
            job.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
                &window,
                Some(&listener),
                Some(sel!(printed:success:context:)),
                std::ptr::null_mut(),
            );
            window
        };
        let is_printed = smol::future::or(async { printed.recv().await.unwrap_or(false) }, async {
            executor.timer(PRINT_WAIT).await;
            false
        })
        .await;
        drop((window, listener, view));
        let file = fs::read(&part);
        fs::remove_file(&part).ok();
        match file {
            Ok(file) if is_printed => Ok(file),
            Ok(_) => Err("PDF yazılamadı.".into()),
            Err(error) => Err(format!("PDF yazılamadı: {error}")),
        }
    }

    fn print_info(to: &std::path::Path) -> Retained<NSPrintInfo> {
        let info = NSPrintInfo::new();
        info.setPaperSize(PAPER);
        info.setTopMargin(MARGIN);
        info.setBottomMargin(MARGIN);
        info.setLeftMargin(MARGIN);
        info.setRightMargin(MARGIN);
        info.setHorizontallyCentered(false);
        info.setVerticallyCentered(false);
        // SAFETY: Anahtar bir dosya adresi bekler, `NSURL` veriyoruz.
        unsafe {
            info.setJobDisposition(NSPrintSaveJob);
            let url = NSURL::fileURLWithPath(&NSString::from_str(&to.to_string_lossy()));
            let _: () =
                msg_send![&*info.dictionary(), setObject: &*url, forKey: NSPrintJobSavingURL];
        }
        info
    }

    fn temporary() -> PathBuf {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        env::temp_dir().join(format!("algodit-{}-{next}.pdf", process::id()))
    }
}
