//! Kilitli programı gizler. Kapatmaz: kaydedilmemiş iş durur. İzin istemez.
//!
//! `hide`, `unhide` ve benzerleri başarılıyken de `false` dönebilir; sonuç
//! `is_hidden` ile sorulur.

use super::is_driven;

/// Betikle sürülürken yalnızca deneme programına dokunulur.
const TEST_APPS: &str = "com.algodit.deneme.";

fn is_reachable(bundle_id: &str) -> bool {
    !is_driven() || bundle_id.starts_with(TEST_APPS)
}

#[cfg(target_os = "macos")]
mod imp {
    use std::{cell::RefCell, collections::HashSet, ptr::NonNull, rc::Rc};

    use block2::RcBlock;
    use objc2::{rc::Retained, runtime::ProtocolObject};
    use objc2_app_kit::{
        NSApplicationActivationOptions, NSRunningApplication, NSWorkspace,
        NSWorkspaceApplicationKey, NSWorkspaceDidActivateApplicationNotification,
        NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceDidUnhideApplicationNotification,
    };
    use objc2_foundation::{
        NSNotification, NSNotificationName, NSObjectProtocol, NSOperationQueue, NSString,
    };
    use smol::channel::Sender;

    use super::{is_driven, is_reachable};
    use crate::platform::front_app;

    /// Kilitli programları bekler; bırakılınca beklemez.
    pub struct Locker {
        state: Rc<State>,
        observers: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
    }

    struct State {
        locked: RefCell<HashSet<String>>,
        /// Öne gelen programlar, sonuncusu sonda. Biri sonradan kilitlenebilir:
        /// izni dolunca kendisine geri dönülmez.
        fronts: RefCell<Vec<i32>>,
        /// Öne gelen kilitli programın kimliği.
        opened: Sender<String>,
    }

    impl State {
        fn is_locked(&self, bundle_id: &str) -> bool {
            self.locked.borrow().contains(bundle_id) && is_reachable(bundle_id)
        }

        fn on_front(&self, app: &NSRunningApplication) {
            let id = app.bundleIdentifier().map(|id| id.to_string());
            match id.filter(|id| self.is_locked(id)) {
                Some(id) => {
                    app.hide();
                    // Kanal sınırsızdır; dinleyen kalmadıysa sorulacak bir şey de yoktur.
                    self.opened.try_send(id).ok();
                }
                None => {
                    let pid = app.processIdentifier();
                    let mut fronts = self.fronts.borrow_mut();
                    fronts.retain(|front| *front != pid);
                    fronts.push(pid);
                }
            }
        }

        /// Gizli programa tıklanınca macOS önce bunu bildirir. Program hemen
        /// gizlenince öne gelme haberi hiç gelmeyebilir; soru buradan da sorulur.
        fn on_unhidden(&self, app: &NSRunningApplication) {
            let id = app.bundleIdentifier().map(|id| id.to_string());
            if let Some(id) = id.filter(|id| self.is_locked(id)) {
                app.hide();
                self.opened.try_send(id).ok();
            }
        }

        /// Açılmakta olan program gizlenemez; açılınca bir daha gizlenir.
        /// Arkada açıldıysa soru sorulmaz.
        fn on_launched(&self, app: &NSRunningApplication) {
            let id = app.bundleIdentifier().map(|id| id.to_string());
            if id.is_some_and(|id| self.is_locked(&id)) {
                app.hide();
            }
        }
    }

    impl Locker {
        pub fn new(opened: Sender<String>) -> Self {
            let state = Rc::new(State {
                locked: RefCell::default(),
                fronts: RefCell::new(
                    front_app::front()
                        .map(|front| front.pid)
                        .into_iter()
                        .collect(),
                ),
                opened,
            });
            // SAFETY: AppKit'in sabit adları.
            let (activated, launched, unhidden) = unsafe {
                (
                    NSWorkspaceDidActivateApplicationNotification,
                    NSWorkspaceDidLaunchApplicationNotification,
                    NSWorkspaceDidUnhideApplicationNotification,
                )
            };
            let observers = vec![
                observe(activated, &state, State::on_front),
                observe(launched, &state, State::on_launched),
                observe(unhidden, &state, State::on_unhidden),
            ];
            Self { state, observers }
        }

        /// Kilitli programların listesini değiştirir. Yeni kilitlenen program
        /// açıksa gizlenir, öndeyse öne gelmiş sayılır.
        pub fn set_locked(&self, locked: HashSet<String>) {
            let old = self.state.locked.replace(locked);
            let new: Vec<_> = self
                .state
                .locked
                .borrow()
                .difference(&old)
                .cloned()
                .collect();
            for app in new.iter().flat_map(|id| running(id)) {
                if app.isActive() {
                    self.state.on_front(&app);
                } else if !app.isHidden() {
                    app.hide();
                }
            }
        }

        /// Kilitli program gizlenince macOS başka bir programı öne getirir; bu,
        /// önceki programa döndürür. Döndüğü programın süreç numarasını verir.
        pub fn go_back(&self) -> Option<i32> {
            if is_driven() {
                return None;
            }
            let fronts = self.state.fronts.borrow().clone();
            let last = fronts
                .into_iter()
                .rev()
                .filter_map(NSRunningApplication::runningApplicationWithProcessIdentifier)
                .find(|app| {
                    let id = app.bundleIdentifier().map(|id| id.to_string());
                    !id.is_some_and(|id| self.state.is_locked(&id))
                })?;
            if !last.isActive() {
                last.activateWithOptions(NSApplicationActivationOptions::empty());
            }
            Some(last.processIdentifier())
        }
    }

    impl Drop for Locker {
        fn drop(&mut self) {
            let center = NSWorkspace::sharedWorkspace().notificationCenter();
            for observer in &self.observers {
                // SAFETY: Nesne aynı merkezin `addObserver` çağrısından geldi.
                unsafe { center.removeObserver((**observer).as_ref()) };
            }
        }
    }

    fn observe(
        name: &NSNotificationName,
        state: &Rc<State>,
        action: fn(&State, &NSRunningApplication),
    ) -> Retained<ProtocolObject<dyn NSObjectProtocol>> {
        let state = state.clone();
        let block = RcBlock::new(move |note: NonNull<NSNotification>| {
            // SAFETY: macOS geçerli bir bildirim verir ve çağrı bitene kadar tutar.
            let info = unsafe { note.as_ref() }.userInfo();
            // SAFETY: AppKit'in sabit adı.
            let app = info.and_then(|info| info.objectForKey(unsafe { NSWorkspaceApplicationKey }));
            if let Some(app) = app.and_then(|app| app.downcast::<NSRunningApplication>().ok()) {
                action(&state, &app);
            }
        });
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        // SAFETY: Blok ana kuyrukta, yani `state`'in de yaşadığı ana iş
        // parçacığında çalışır.
        unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(name),
                None,
                Some(&NSOperationQueue::mainQueue()),
                &block,
            )
        }
    }

    fn running(bundle_id: &str) -> Vec<Retained<NSRunningApplication>> {
        if !is_reachable(bundle_id) {
            return Vec::new();
        }
        let id = NSString::from_str(bundle_id);
        NSRunningApplication::runningApplicationsWithBundleIdentifier(&id).to_vec()
    }

    pub fn hide(bundle_id: &str) {
        for app in running(bundle_id) {
            app.hide();
        }
    }

    pub fn is_hidden(bundle_id: &str) -> bool {
        running(bundle_id).iter().all(|app| app.isHidden())
    }

    /// Gizlenen programı gösterir ve öne getirir.
    pub fn show(bundle_id: &str) {
        for app in running(bundle_id) {
            app.unhide();
            if !is_driven() {
                app.activateWithOptions(NSApplicationActivationOptions::empty());
            }
        }
    }

    /// macOS arkadaki programın başkasını öne getirmesini geri çevirebilir;
    /// Finder'ın açması çevrilmez.
    pub fn open(bundle_id: &str) {
        if is_driven() {
            return;
        }
        let opened = std::process::Command::new("/usr/bin/open")
            .args(["-b", bundle_id])
            .status();
        if let Err(error) = opened {
            eprintln!("kilidi açılan program öne getirilemedi: {error}");
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use std::collections::HashSet;

    use smol::channel::Sender;

    pub struct Locker;

    impl Locker {
        pub fn new(_: Sender<String>) -> Self {
            Self
        }

        pub fn set_locked(&self, _: HashSet<String>) {}

        pub fn go_back(&self) -> Option<i32> {
            None
        }
    }

    pub fn hide(_: &str) {}

    pub fn is_hidden(_: &str) -> bool {
        true
    }

    pub fn show(_: &str) {}

    pub fn open(_: &str) {}
}

pub use imp::{Locker, hide, is_hidden, open, show};
