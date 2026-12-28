//! Başka programın pencere başlığı. macOS bunun için Erişilebilirlik izni ister.

/// Sistem Ayarları'nda iznin verildiği yer.
pub const SETTINGS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

#[cfg(target_os = "macos")]
mod imp {
    use std::ptr::{self, NonNull};

    use objc2_application_services::{
        AXError, AXIsProcessTrusted, AXIsProcessTrustedWithOptions, AXUIElement,
        kAXTrustedCheckOptionPrompt,
    };
    use objc2_core_foundation::{CFBoolean, CFDictionary, CFRetained, CFString, CFType};

    /// Donmuş bir program en çok bu kadar beklenir. Başlık iki soruda okunur.
    const TIMEOUT_SECS: f32 = 0.5;

    pub fn is_allowed() -> bool {
        // SAFETY: Bağımsız değişkeni yok, her iş parçacığından çağrılabilir.
        unsafe { AXIsProcessTrusted() }
    }

    /// macOS'un izin penceresini açar ve programı izin listesine ekler.
    pub fn ask() {
        // SAFETY: Anahtar sistemin sabitidir, değeri de belgelendiği gibi CFBoolean.
        unsafe {
            let options =
                CFDictionary::from_slices(&[kAXTrustedCheckOptionPrompt], &[CFBoolean::new(true)]);
            AXIsProcessTrustedWithOptions(Some(options.as_opaque()));
        }
    }

    /// Programın öndeki penceresinin başlığı. En çok 1 saniye bekletir, bu
    /// yüzden arka planda çağrılır.
    pub fn window_title(pid: i32) -> Option<String> {
        // SAFETY: Geçersiz bir `pid` yalnızca hata döndürür.
        let app = unsafe { AXUIElement::new_application(pid) };
        let window = attribute(&app, "AXFocusedWindow")?
            .downcast::<AXUIElement>()
            .ok()?;
        let title = attribute(&window, "AXTitle")?.downcast::<CFString>().ok()?;
        Some(title.to_string())
    }

    fn attribute(element: &AXUIElement, name: &str) -> Option<CFRetained<CFType>> {
        let mut value: *const CFType = ptr::null();
        // SAFETY: `value` çağrı boyunca geçerlidir.
        let error = unsafe {
            element.set_messaging_timeout(TIMEOUT_SECS);
            element.copy_attribute_value(&CFString::from_str(name), NonNull::from(&mut value))
        };
        let value = NonNull::new(value.cast_mut())?;
        // SAFETY: "Copy" çağrısı sahipliği bize verir.
        let value = unsafe { CFRetained::from_raw(value) };
        (error == AXError::Success).then_some(value)
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn is_allowed() -> bool {
        false
    }

    pub fn ask() {}

    pub fn window_title(_: i32) -> Option<String> {
        None
    }
}

pub use imp::{ask, is_allowed, window_title};
