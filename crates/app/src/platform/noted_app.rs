//! Hızlı not alınırken önde duran program.

use std::{thread, time::Duration};

use algodit_core::editor_title;

use super::{accessibility, front_app, is_driven};

/// Betikle sürülürken gerçek programa bakılmaz; yerine buradaki kullanılır:
/// `kimlik|ad|pencere başlığı`.
const GIVEN: &str = "ALGODIT_FRONT";
const GIVEN_DELAY: Duration = Duration::from_millis(800);

pub struct NotedApp {
    pub bundle_id: String,
    pub name: String,
    title: Title,
}

enum Title {
    /// Editör değil ya da Erişilebilirlik izni yok.
    Unread,
    Window(i32),
    Given(String),
}

impl NotedApp {
    /// Algodit öndeyse boştur. Adı boş programı veritabanı kabul etmez, not
    /// kaybolurdu; o da yok sayılır.
    pub fn front() -> Option<Self> {
        let app = match is_driven() {
            true => Self::given(),
            false => Self::opened(),
        };
        app.filter(|app| !app.name.is_empty() && !app.bundle_id.is_empty())
    }

    fn opened() -> Option<Self> {
        let front = front_app::front()?;
        if u32::try_from(front.pid).ok() == Some(std::process::id()) {
            return None;
        }
        let is_read = editor_title::is_editor(&front.bundle_id) && accessibility::is_allowed();
        Some(Self {
            name: front_app::name(front.pid)?,
            bundle_id: front.bundle_id,
            title: match is_read {
                true => Title::Window(front.pid),
                false => Title::Unread,
            },
        })
    }

    fn given() -> Option<Self> {
        let given = std::env::var(GIVEN).ok()?;
        let mut parts = given.splitn(3, '|').map(String::from);
        Some(Self {
            bundle_id: parts.next()?,
            name: parts.next()?,
            title: match parts.next() {
                Some(title) => Title::Given(title),
                None => Title::Unread,
            },
        })
    }

    pub fn has_title(&self) -> bool {
        !matches!(self.title, Title::Unread)
    }

    /// Penceresinin başlığı. En çok 1 saniye bekletir, bu yüzden arka planda
    /// çağrılır.
    pub fn read_title(&self) -> Option<String> {
        match &self.title {
            Title::Unread => None,
            Title::Window(pid) => accessibility::window_title(*pid),
            Title::Given(title) => {
                thread::sleep(GIVEN_DELAY);
                Some(title.clone())
            }
        }
    }
}
