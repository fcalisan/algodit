//! Öndeki tarayıcının açık sekmesi. macOS her tarayıcı için ayrı bir Otomasyon
//! izni ister. Buradaki hiçbir okuma izin penceresi açmaz, yalnızca `ask` açar.

/// Sistem Ayarları'nda iznin verildiği yer.
pub const SETTINGS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Automation";

/// Açık sekme. Adres günlüğe düşmesin diye `Debug` yazılmaz.
pub enum Tab {
    Url(String),
    /// Gizli ya da boş pencere, yanıt vermeyen tarayıcı.
    Unknown,
    /// Bu tarayıcı için Otomasyon izni yok.
    NotAllowed,
}

#[cfg(target_os = "macos")]
mod imp {
    use objc2::rc::Retained;
    use objc2_core_services::AEDeterminePermissionToAutomateTarget;
    use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventSendOptions, NSString};

    use super::Tab;

    /// Bir soru en çok bu kadar beklenir. Sekme üç soruda okunur.
    const TIMEOUT_SECS: f64 = 0.5;
    /// `errAEEventNotPermitted`: izin daha önce reddedildi.
    const DENIED: i32 = -1743;
    /// `errAEEventWouldRequireUserConsent`: henüz sorulmadı.
    const NOT_ASKED: i32 = -1744;
    /// `kAEDoNotPromptForUserConsent`
    const DO_NOT_PROMPT: usize = 0x0002_0000;

    /// Öndeki pencerenin açık sekmesi. En çok 1,5 saniye bekletir, bu yüzden
    /// arka planda çağrılır.
    pub fn open_tab(pid: i32) -> Tab {
        let browser = NSAppleEventDescriptor::descriptorWithProcessIdentifier(pid);
        match read(&browser) {
            Ok(Some(url)) => Tab::Url(url),
            Err(DENIED | NOT_ASKED) => Tab::NotAllowed,
            _ => Tab::Unknown,
        }
    }

    /// macOS'un izin penceresini açar ve yanıtı bekler; izin var mı, onu döner.
    /// Daha önce reddedildiyse macOS yeniden sormaz.
    pub fn ask(bundle_id: &str) -> bool {
        let id = NSString::from_str(bundle_id);
        let browser = NSAppleEventDescriptor::descriptorWithBundleIdentifier(&id);
        permission(&browser, true) == 0
    }

    /// Süre sınırı yoktur: tarayıcı donmuşsa o çözülene kadar bekler.
    fn permission(browser: &NSAppleEventDescriptor, ask: bool) -> i32 {
        let any = code(b"****");
        // SAFETY: Tanımlayıcı çağrı boyunca yaşar.
        unsafe { AEDeterminePermissionToAutomateTarget(browser.aeDesc(), any, any, ask) }
    }

    /// Hata macOS'un hata numarasıdır.
    fn read(browser: &NSAppleEventDescriptor) -> Result<Option<String>, i32> {
        let first = NSAppleEventDescriptor::descriptorWithInt32(1);
        let id = get(browser, &property(b"ID  ", &window(b"indx", &first)))?;
        // Araya başka pencere girmesin diye gerisi kimliğiyle sorulur.
        let window = window(b"ID  ", &id);
        // Gizli pencerenin adresi hiç istenmez.
        let mode = get(browser, &property(b"mode", &window))?;
        if mode
            .stringValue()
            .is_none_or(|mode| mode.to_string() != "normal")
        {
            return Ok(None);
        }
        let url = get(browser, &property(b"URL ", &property(b"acTa", &window)))?;
        Ok(url.stringValue().map(|url| url.to_string()))
    }

    type Descriptor = Retained<NSAppleEventDescriptor>;

    /// `get` olayını gönderir, yanıttaki değeri döner.
    fn get(browser: &NSAppleEventDescriptor, what: &Descriptor) -> Result<Descriptor, i32> {
        /// `errAEDescNotFound`: yanıtta değer yok, örneğin açık pencere kalmadı.
        const NOT_FOUND: i32 = -1701;
        const ANY_RETURN_ID: i16 = -1;
        let event = NSAppleEventDescriptor::appleEventWithEventClass_eventID_targetDescriptor_returnID_transactionID(
            code(b"core"),
            code(b"getd"),
            Some(browser),
            ANY_RETURN_ID,
            0,
        );
        event.setParamDescriptor_forKeyword(what, code(b"----"));
        let options = NSAppleEventSendOptions::WaitForReply
            | NSAppleEventSendOptions::NeverInteract
            | NSAppleEventSendOptions::from_bits_retain(DO_NOT_PROMPT);
        let reply = event
            .sendEventWithOptions_timeout_error(options, TIMEOUT_SECS)
            .map_err(|error| error.code() as i32)?;
        reply
            .paramDescriptorForKeyword(code(b"----"))
            .ok_or_else(|| {
                // Tarayıcının kendi hatası yanıtın içinde gelir.
                let error = reply.paramDescriptorForKeyword(code(b"errn"));
                error.map_or(NOT_FOUND, |error| error.int32Value())
            })
    }

    fn window(form: &[u8; 4], key: &NSAppleEventDescriptor) -> Descriptor {
        let app = NSAppleEventDescriptor::nullDescriptor();
        object(b"cwin", form, key, &app)
    }

    fn property(name: &[u8; 4], of: &NSAppleEventDescriptor) -> Descriptor {
        let name = NSAppleEventDescriptor::descriptorWithTypeCode(code(name));
        object(b"prop", b"prop", &name, of)
    }

    /// AppleScript'in "şunun şusu" dediği nesne tarifi.
    fn object(
        class: &[u8; 4],
        form: &[u8; 4],
        key: &NSAppleEventDescriptor,
        of: &NSAppleEventDescriptor,
    ) -> Descriptor {
        let class = NSAppleEventDescriptor::descriptorWithTypeCode(code(class));
        let form = NSAppleEventDescriptor::descriptorWithEnumCode(code(form));
        let record = NSAppleEventDescriptor::recordDescriptor();
        record.setDescriptor_forKeyword(&class, code(b"want"));
        record.setDescriptor_forKeyword(&form, code(b"form"));
        record.setDescriptor_forKeyword(key, code(b"seld"));
        record.setDescriptor_forKeyword(of, code(b"from"));
        // Bu dört alanı olan kayıt her zaman nesneye çevrilir.
        record
            .coerceToDescriptorType(code(b"obj "))
            .unwrap_or(record)
    }

    fn code(name: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*name)
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::Tab;

    pub fn open_tab(_: i32) -> Tab {
        Tab::Unknown
    }

    pub fn ask(_: &str) -> bool {
        true
    }
}

pub use imp::{ask, open_tab};
