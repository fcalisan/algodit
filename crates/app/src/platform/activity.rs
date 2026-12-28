//! Sayaç çalışırken App Nap'i engeller; yoksa macOS arka plandaki sayacı
//! yavaşlatır ve bildirim gecikir. Bilgisayarın uyumasını engellemez.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::{rc::Retained, runtime::ProtocolObject};
    use objc2_foundation::{NSActivityOptions, NSObjectProtocol, NSProcessInfo, NSString};

    pub struct KeepAwake(Retained<ProtocolObject<dyn NSObjectProtocol>>);

    impl KeepAwake {
        pub fn begin() -> Self {
            let reason = NSString::from_str("Odak sayacı çalışıyor");
            Self(
                NSProcessInfo::processInfo().beginActivityWithOptions_reason(
                    NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
                    &reason,
                ),
            )
        }
    }

    impl Drop for KeepAwake {
        fn drop(&mut self) {
            // SAFETY: Nesne `beginActivity` çağrısından geldi ve bir kez kapatılıyor.
            unsafe { NSProcessInfo::processInfo().endActivity(&self.0) };
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub struct KeepAwake;

    impl KeepAwake {
        pub fn begin() -> Self {
            Self
        }
    }
}

pub use imp::KeepAwake;
