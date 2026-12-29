//! Öndeki program, açık programlar ve bilgisayara son dokunuş. Hiçbiri izin istemez.

/// Öndeki program.
#[derive(Clone, Debug)]
pub struct Front {
    pub bundle_id: String,
    pub pid: i32,
}

/// Dock'ta görünen açık program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub bundle_id: String,
    pub name: String,
}

#[cfg(target_os = "macos")]
mod imp {
    use std::time::Duration;

    use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};
    use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};

    use super::{App, Front};

    /// Her türden olay (`kCGAnyInputEventType`).
    const ANY_INPUT: CGEventType = CGEventType(u32::MAX);

    pub fn front() -> Option<Front> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        Some(Front {
            bundle_id: app.bundleIdentifier()?.to_string(),
            pid: app.processIdentifier(),
        })
    }

    pub fn running() -> Vec<App> {
        let apps = NSWorkspace::sharedWorkspace().runningApplications();
        let shown = apps
            .iter()
            .filter(|app| app.activationPolicy() == NSApplicationActivationPolicy::Regular);
        shown
            .filter_map(|app| {
                Some(App {
                    bundle_id: app.bundleIdentifier()?.to_string(),
                    name: app.localizedName()?.to_string(),
                })
            })
            .collect()
    }

    /// Sürecin programının adı.
    pub fn name(pid: i32) -> Option<String> {
        let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
        Some(app.localizedName()?.to_string())
    }

    /// Son tuştan ya da fare hareketinden beri geçen süre.
    pub fn idle() -> Duration {
        let secs = CGEventSource::seconds_since_last_event_type(
            CGEventSourceStateID::CombinedSessionState,
            ANY_INPUT,
        );
        Duration::try_from_secs_f64(secs).unwrap_or_default()
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use std::time::Duration;

    use super::{App, Front};

    pub fn front() -> Option<Front> {
        None
    }

    pub fn running() -> Vec<App> {
        Vec::new()
    }

    pub fn name(_: i32) -> Option<String> {
        None
    }

    pub fn idle() -> Duration {
        Duration::ZERO
    }
}

pub use imp::{front, idle, name, running};
