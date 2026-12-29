//! Program ve site kilidi: ne zaman sürdüğü ve neye ne kadar izin olduğu.

use std::time::{Duration, SystemTime};

use crate::{focus::Phase, task::parse_estimate};

/// Algodit'in kendisi ve masaüstünü de gösteren Finder kilitlenmez.
const NEVER_LOCKED: [&str; 2] = ["com.algoriel.algodit", "com.apple.finder"];

pub fn can_lock(bundle_id: &str) -> bool {
    !NEVER_LOCKED.contains(&bundle_id)
}

/// Kilit turda sürer, tur duraklatılınca da. Molada ve soru beklerken açıktır.
pub fn is_on(phase: Phase) -> bool {
    matches!(phase, Phase::Focus | Phase::Paused)
}

/// Kilitlenebilen program ya da site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    App(i64),
    Site(i64),
}

/// İzin isterken yazılanlardaki eksik.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    Reason,
    Length,
}

impl Missing {
    pub fn message(self) -> &'static str {
        match self {
            Self::Reason => "Önce neden açtığını yaz.",
            Self::Length => "Süre anlaşılmadı. Örnek: 15dk, 1 sa.",
        }
    }
}

/// Yazılan sebep ve süre. Süre boşsa izin iş bitene kadardır.
pub fn read_request(reason: &str, length: &str) -> Result<(String, Option<Duration>), Missing> {
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(Missing::Reason);
    }
    let length = parse_estimate(length).ok_or(Missing::Length)?;
    Ok((reason.to_owned(), length))
}

/// Tek işin izinleri. Başka iş başlayınca hepsi silinir.
#[derive(Clone, Debug, Default)]
pub struct Permits {
    task: Option<i64>,
    list: Vec<Permit>,
}

#[derive(Clone, Copy, Debug)]
struct Permit {
    target: Target,
    /// Boşsa izin iş bitene kadardır.
    until: Option<SystemTime>,
}

impl Permits {
    /// İş başladı. Bırakılan iş yeniden başlarsa izinleri durur.
    pub fn enter(&mut self, task: i64) {
        if self.task != Some(task) {
            self.task = Some(task);
            self.list.clear();
        }
    }

    /// Eski izninin yerine geçer. `length` boşsa iş bitene kadardır.
    pub fn allow(&mut self, task: i64, target: Target, length: Option<Duration>, now: SystemTime) {
        self.enter(task);
        self.list.retain(|permit| permit.target != target);
        self.list.push(Permit {
            target,
            until: length.and_then(|length| now.checked_add(length)),
        });
    }

    /// Kalan süre. İzin yoksa ya da dolduysa `None`, iş bitene kadarsa `Some(None)`.
    pub fn left(&self, target: Target, now: SystemTime) -> Option<Option<Duration>> {
        let permit = self.list.iter().find(|permit| permit.target == target)?;
        let Some(until) = permit.until else {
            return Some(None);
        };
        let left = until.duration_since(now).ok()?;
        (!left.is_zero()).then_some(Some(left))
    }

    /// Dolmayı bekleyen bir izin var mı?
    pub fn is_counting(&self, now: SystemTime) -> bool {
        let mut ends = self.list.iter().filter_map(|permit| permit.until);
        ends.any(|until| until > now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASK: i64 = 7;
    const CHROME: Target = Target::App(1);
    /// Kimliği aynı olsa da programla karışmaz.
    const YOUTUBE: Target = Target::Site(1);
    const MINUTE: Duration = Duration::from_secs(60);

    #[test]
    fn kilit_yalnizca_turda_ve_duraklatinca_surer() {
        let now = SystemTime::now();
        assert!(is_on(Phase::Focus));
        assert!(is_on(Phase::Paused));
        for phase in [
            Phase::AskDone,
            Phase::Break {
                planned: MINUTE,
                ends_at: now,
            },
            Phase::Ready,
            Phase::Idle,
        ] {
            assert!(!is_on(phase), "{phase:?}");
        }
    }

    #[test]
    fn sureli_izin_dolunca_biter() {
        let now = SystemTime::now();
        let mut permits = Permits::default();
        permits.allow(TASK, CHROME, Some(15 * MINUTE), now);
        assert_eq!(
            permits.left(CHROME, now + 5 * MINUTE),
            Some(Some(10 * MINUTE))
        );
        assert!(permits.is_counting(now + 5 * MINUTE));
        assert_eq!(permits.left(CHROME, now + 15 * MINUTE), None);
        assert!(!permits.is_counting(now + 15 * MINUTE));
    }

    #[test]
    fn suresiz_izin_is_bitene_kadar_surer() {
        let now = SystemTime::now();
        let mut permits = Permits::default();
        permits.allow(TASK, CHROME, None, now);
        assert_eq!(permits.left(CHROME, now + 600 * MINUTE), Some(None));
        assert!(!permits.is_counting(now));
    }

    #[test]
    fn sonraki_is_kilitli_baslar() {
        let now = SystemTime::now();
        let mut permits = Permits::default();
        permits.allow(TASK, CHROME, None, now);
        permits.allow(TASK, YOUTUBE, Some(30 * MINUTE), now);
        // Bırakılıp yeniden başlayan iş aynı iştir.
        permits.enter(TASK);
        assert_eq!(permits.left(CHROME, now), Some(None));
        permits.enter(TASK + 1);
        assert_eq!(permits.left(CHROME, now), None);
        assert_eq!(permits.left(YOUTUBE, now), None);
    }

    #[test]
    fn izin_yalnizca_istenen_seyi_acar() {
        let now = SystemTime::now();
        let mut permits = Permits::default();
        permits.allow(TASK, CHROME, None, now);
        assert_eq!(permits.left(YOUTUBE, now), None);
    }

    #[test]
    fn yeni_izin_eskisinin_yerine_gecer() {
        let now = SystemTime::now();
        let mut permits = Permits::default();
        permits.allow(TASK, CHROME, None, now);
        permits.allow(TASK, CHROME, Some(MINUTE), now);
        assert_eq!(permits.left(CHROME, now), Some(Some(MINUTE)));
    }

    #[test]
    fn izin_icin_sebep_sart_sure_degil() {
        assert_eq!(read_request("  ", "15dk"), Err(Missing::Reason));
        assert_eq!(read_request("ders", "biraz"), Err(Missing::Length));
        assert_eq!(read_request(" ders ", ""), Ok(("ders".into(), None)));
        assert_eq!(
            read_request("ders", "15dk"),
            Ok(("ders".into(), Some(15 * MINUTE)))
        );
    }

    #[test]
    fn algodit_ve_finder_kilitlenmez() {
        assert!(!can_lock("com.algoriel.algodit"));
        assert!(!can_lock("com.apple.finder"));
        assert!(can_lock("com.google.Chrome"));
    }
}
