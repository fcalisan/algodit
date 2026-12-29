//! Tarla: her günün başağı ve günlerin aylara dizilmesi.

use std::time::Duration;

use jiff::{Span, ToSpan as _, civil::Date};

use crate::scoring::{GRAINS, full_grains};

/// Bir gün ve başağı.
#[derive(Clone, Debug, PartialEq)]
pub struct Plot {
    pub day: Date,
    pub points: i32,
    /// O günün kendi hedefi.
    pub goal: i32,
    pub focused: Duration,
    pub challenges: i64,
    pub challenges_done: i64,
}

impl Plot {
    pub fn grains(&self) -> u32 {
        full_grains(self.points, self.goal)
    }
}

/// Programın açıldığı bütün günler, eskiden yeniye.
#[derive(Clone, Debug, Default)]
pub struct Farm(pub Vec<Plot>);

impl Farm {
    pub fn plot(&self, day: Date) -> Option<&Plot> {
        let index = self.0.binary_search_by_key(&day, |plot| plot.day).ok()?;
        self.0.get(index)
    }

    /// Tarlanın başladığı gün.
    pub fn first(&self, today: Date) -> Date {
        self.0.first().map_or(today, |plot| plot.day.min(today))
    }

    /// Sıraların ayları, bu aydan geriye doğru; her ay ilk günüyle.
    pub fn months(&self, today: Date) -> Vec<Date> {
        let oldest = self.first(today).first_of_month();
        std::iter::successors(Some(today.first_of_month()), |month| {
            month.checked_sub(1.month()).ok()
        })
        .take_while(|month| *month >= oldest)
        .collect()
    }

    /// Ok tuşuyla gidilen gün. Tarlanın dışına çıkmaz.
    pub fn step(&self, day: Date, by: Span, today: Date) -> Date {
        let next = day.checked_add(by).unwrap_or(day);
        next.clamp(self.first(today), today)
    }

    /// `from` gününden bu yana hedefi dolan günler.
    pub fn full_since(&self, from: Date) -> usize {
        let full = |plot: &&Plot| plot.day >= from && plot.grains() == GRAINS;
        self.0.iter().filter(full).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn farm(days: &[(Date, i32, i32)]) -> Farm {
        let plot = |&(day, points, goal)| Plot {
            day,
            points,
            goal,
            focused: Duration::ZERO,
            challenges: 3,
            challenges_done: 0,
        };
        Farm(days.iter().map(plot).collect())
    }

    #[test]
    fn aylar_bugunden_geriye_dizilir() {
        let farm = farm(&[(date(2026, 12, 28), 0, 100), (date(2027, 2, 3), 0, 100)]);
        assert_eq!(
            farm.months(date(2027, 2, 28)),
            [date(2027, 2, 1), date(2027, 1, 1), date(2026, 12, 1)]
        );
        assert_eq!(farm.months(date(2026, 12, 31)), [date(2026, 12, 1)]);
        // Hiç gün yoksa ya da bilgisayarın saati geri alındıysa bu ay yine durur.
        assert_eq!(Farm::default().months(date(2027, 5, 9)), [date(2027, 5, 1)]);
        assert_eq!(farm.months(date(2026, 11, 9)), [date(2026, 11, 1)]);
    }

    #[test]
    fn ok_tuslari_tarlada_kalir() {
        let farm = farm(&[(date(2026, 12, 28), 0, 100)]);
        let today = date(2028, 3, 31);
        let step = |day, by| farm.step(day, by, today);
        assert_eq!(step(date(2027, 12, 31), 1.day()), date(2028, 1, 1));
        assert_eq!(step(today, (-1).month()), date(2028, 2, 29));
        assert_eq!(step(today, 1.day()), today);
        assert_eq!(step(date(2028, 3, 5), 1.month()), today);
        assert_eq!(step(date(2027, 1, 5), (-1).month()), date(2026, 12, 28));
    }

    #[test]
    fn dolu_basaklar_kendi_hedefiyle_sayilir() {
        let farm = farm(&[
            (date(2026, 12, 30), 50, 50),
            (date(2026, 12, 31), 50, 100),
            (date(2027, 1, 1), 120, 100),
        ]);
        assert_eq!(farm.full_since(date(2026, 12, 30)), 2);
        assert_eq!(farm.full_since(date(2027, 1, 1)), 1);
        assert_eq!(farm.plot(date(2026, 12, 31)).map(Plot::grains), Some(5));
        assert_eq!(farm.plot(date(2027, 1, 2)), None);
    }
}
