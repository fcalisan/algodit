//! Program kilidi: ne zaman sürdüğü ve hangi programa ne kadar izin olduğu.

use std::time::{Duration, SystemTime};

use crate::focus::Phase;

/// Algodit'in kendisi ve masaüstünü de gösteren Finder kilitlenmez.
const NEVER_LOCKED: [&str; 2] = ["com.algoriel.algodit", "com.apple.finder"];

pub fn can_lock(bundle_id: &str) -> bool {
    !NEVER_LOCKED.contains(&bundle_id)
}

/// Kilit turda sürer, tur duraklatılınca da. Molada ve soru beklerken açıktır.
pub fn is_on(phase: Phase) -> bool {
    matches!(phase, Phase::Focus | Phase::Paused)
}

/// Tek işin izinleri. Başka iş başlayınca hepsi silinir.
#[derive(Clone, Debug, Default)]
pub struct Permits {
    task: Option<i64>,
    list: Vec<Permit>,
}

#[derive(Clone, Copy, Debug)]
struct Permit {
    app: i64,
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

    /// Programın eski izninin yerine geçer. `length` boşsa iş bitene kadardır.
    pub fn allow(&mut self, task: i64, app: i64, length: Option<Duration>, now: SystemTime) {
        self.enter(task);
        self.list.retain(|permit| permit.app != app);
        self.list.push(Permit {
            app,
            until: length.and_then(|length| now.checked_add(length)),
        });
    }

    /// Kalan süre. İzin yoksa ya da dolduysa `None`, iş bitene kadarsa `Some(None)`.
    pub fn left(&self, app: i64, now: SystemTime) -> Option<Option<Duration>> {
        let permit = self.list.iter().find(|permit| permit.app == app)?;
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
    const CHROME: i64 = 1;
    const FIGMA: i64 = 2;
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
        permits.allow(TASK, FIGMA, Some(30 * MINUTE), now);
        // Bırakılıp yeniden başlayan iş aynı iştir.
        permits.enter(TASK);
        assert_eq!(permits.left(CHROME, now), Some(None));
        permits.enter(TASK + 1);
        assert_eq!(permits.left(CHROME, now), None);
        assert_eq!(permits.left(FIGMA, now), None);
    }

    #[test]
    fn izin_yalnizca_kendi_programini_acar() {
        let now = SystemTime::now();
        let mut permits = Permits::default();
        permits.allow(TASK, CHROME, None, now);
        assert_eq!(permits.left(FIGMA, now), None);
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
    fn algodit_ve_finder_kilitlenmez() {
        assert!(!can_lock("com.algoriel.algodit"));
        assert!(!can_lock("com.apple.finder"));
        assert!(can_lock("com.google.Chrome"));
    }
}
