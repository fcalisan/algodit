//! Günün görevleri: hangileri gelir, ne zaman tamam olur, kaç puan eder.

use crate::settings::Settings;

/// Gün bu saatten önce başladıysa sabah görevi gelir.
const MORNING_UNTIL: i32 = 11;
const ROUND_MINUTES: i32 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Finish,
    Morning,
    Minutes,
    Round,
    Overdue,
}

impl Kind {
    const ALL: [Self; 5] = [
        Self::Finish,
        Self::Morning,
        Self::Minutes,
        Self::Round,
        Self::Overdue,
    ];

    /// Veritabanındaki adı.
    pub fn code(self) -> &'static str {
        match self {
            Self::Finish => "finish",
            Self::Morning => "morning",
            Self::Minutes => "minutes",
            Self::Round => "round",
            Self::Overdue => "overdue",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.code() == code)
    }
}

/// Günün şu ana kadarki hali. Alt işler hiçbir sayıya girmez.
#[derive(Clone, Copy, Debug, Default, sqlx::FromRow)]
pub struct Day {
    pub hour: i32,
    /// Günü geçmiş açık iş var mı?
    pub has_overdue: bool,
    pub finished: i64,
    pub finished_by_noon: i64,
    pub finished_overdue: i64,
    pub focused_secs: i64,
    /// Sonuna kadar götürülen en uzun tur.
    pub longest_round_secs: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Challenge {
    pub kind: Kind,
    /// Kaç iş ya da kaç dakika.
    pub target: i32,
    pub bonus: i32,
}

impl Challenge {
    pub fn label(&self) -> String {
        let target = self.target;
        match self.kind {
            Kind::Finish => format!("{target} iş bitir"),
            Kind::Morning => format!("Öğleden önce {target} iş bitir"),
            Kind::Minutes => format!("{target} dakika odaklan"),
            Kind::Round => format!("{target} dakikalık turu tamamla"),
            Kind::Overdue => "Dünden kalan bir iş bitir".to_owned(),
        }
    }

    pub fn is_met(&self, day: &Day) -> bool {
        let reached = match self.kind {
            Kind::Finish => day.finished,
            Kind::Morning => day.finished_by_noon,
            Kind::Minutes => day.focused_secs / 60,
            Kind::Round => day.longest_round_secs / 60,
            Kind::Overdue => day.finished_overdue,
        };
        reached >= i64::from(self.target)
    }
}

/// Günün üç görevi. Her biri günlük hedefin onda biri kadar bonus verir,
/// yani başakta bir tane doldurur.
pub fn pick(day: &Day, settings: &Settings) -> [Challenge; 3] {
    let goal = settings.daily_goal.max(1);
    // Hedefin %40'ını kazandıran süre.
    let minutes = f64::from(goal) * 4.0 / (10.0 * settings.points_per_minute);
    let first = if day.hour < MORNING_UNTIL {
        (Kind::Morning, 1)
    } else {
        (Kind::Finish, 2)
    };
    let last = if day.has_overdue {
        (Kind::Overdue, 1)
    } else {
        (Kind::Round, ROUND_MINUTES)
    };
    [first, (Kind::Minutes, minutes.ceil().max(1.0) as i32), last].map(|(kind, target)| Challenge {
        kind,
        target,
        bonus: (goal - 1) / 10 + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(daily_goal: i32, points_per_minute: f64) -> Settings {
        Settings {
            daily_goal,
            points_per_minute,
            ..Settings::default()
        }
    }

    fn picked(hour: i32, has_overdue: bool) -> [(Kind, i32); 3] {
        let day = Day {
            hour,
            has_overdue,
            ..Day::default()
        };
        pick(&day, &Settings::default()).map(|challenge| (challenge.kind, challenge.target))
    }

    #[test]
    fn gorevler_saate_ve_kalan_ise_gore_secilir() {
        use Kind::*;
        assert_eq!(
            picked(10, true),
            [(Morning, 1), (Minutes, 40), (Overdue, 1)]
        );
        assert_eq!(picked(11, false), [(Finish, 2), (Minutes, 40), (Round, 25)]);
    }

    #[test]
    fn sure_ve_bonus_hedefle_degisir() {
        let sizes = |goal, rate| {
            let [_, minutes, _] = pick(&Day::default(), &settings(goal, rate));
            (minutes.target, minutes.bonus)
        };
        assert_eq!(sizes(100, 1.0), (40, 10));
        assert_eq!(sizes(35, 1.0), (14, 4));
        assert_eq!(sizes(100, 1.5), (27, 10));
        assert_eq!(sizes(101, 1.0), (41, 11));
        // Veritabanı sıfırı kabul etmez.
        assert_eq!(sizes(1, 10.0), (1, 1));
    }

    #[test]
    fn gorev_sayisina_ulasinca_tamam_olur() {
        let met = |kind, target, day: Day| {
            let challenge = Challenge {
                kind,
                target,
                bonus: 10,
            };
            challenge.is_met(&day)
        };
        let day = Day {
            finished: 2,
            focused_secs: 40 * 60 - 1,
            longest_round_secs: 25 * 60,
            ..Day::default()
        };
        assert!(met(Kind::Finish, 2, day));
        assert!(!met(Kind::Finish, 3, day));
        assert!(!met(Kind::Morning, 1, day), "öğleden sonra biten sayılmaz");
        assert!(!met(Kind::Overdue, 1, day), "bugünün işi sayılmaz");
        assert!(!met(Kind::Minutes, 40, day));
        assert!(met(Kind::Minutes, 39, day));
        assert!(met(Kind::Round, 25, day));
    }

    #[test]
    fn veritabanindaki_ad_geri_okunur() {
        for kind in Kind::ALL {
            assert_eq!(Kind::from_code(kind.code()), Some(kind));
        }
    }
}
