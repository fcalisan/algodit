//! İstatistik: bir haftanın ya da ayın odağı ve tahminlerin ne kadar tuttuğu.

use std::{cmp::Reverse, iter::successors, time::Duration};

use jiff::{ToSpan as _, civil::Date};

use crate::{
    day::{format_short_day, month_name},
    report::round_together,
};

/// Odağın ait olduğu yer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Project {
        id: i64,
        name: String,
    },
    NoProject,
    /// İş silindi, süresi kaldı.
    Deleted,
}

impl Source {
    pub fn name(&self) -> &str {
        match self {
            Self::Project { name, .. } => name,
            Self::NoProject => "Projesiz",
            Self::Deleted => "Silinen işler",
        }
    }
}

/// Bir yerin bir gündeki odağı.
#[derive(Clone, Debug)]
pub struct Focused {
    pub day: Date,
    pub source: Source,
    pub spent: Duration,
}

/// Süre yazılmış, biten iş.
#[derive(Clone, Debug, PartialEq)]
pub struct Finished {
    pub title: String,
    pub day: Date,
    /// Ek süre katılmamış tahmin.
    pub estimate: Duration,
    /// Bütün günlerdeki odağı.
    pub worked: Duration,
}

/// Bütün günlerin kayıtları. Hafta ya da ay seçilince yeniden okunmaz.
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub focused: Vec<Focused>,
    /// Yeniden eskiye.
    pub finished: Vec<Finished>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unit {
    #[default]
    Week,
    Month,
}

/// Bir takvim haftası ya da ayı. Hafta pazartesi başlar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub unit: Unit,
    pub first: Date,
    pub last: Date,
}

impl Range {
    /// `day` gününü içeren hafta ya da ay.
    pub fn of(unit: Unit, day: Date) -> Self {
        let (first, last) = match unit {
            Unit::Week => {
                let passed = i64::from(day.weekday().to_monday_zero_offset());
                let first = day.saturating_sub(passed.days());
                (first, first.saturating_add(6.days()))
            }
            Unit::Month => (day.first_of_month(), day.last_of_month()),
        };
        Self { unit, first, last }
    }

    pub fn before(self) -> Self {
        Self::of(self.unit, self.first.saturating_sub(1.day()))
    }

    /// Gelecek haftanın ve ayın kaydı olmaz.
    pub fn after(self, today: Date) -> Option<Self> {
        let next = self.last.saturating_add(1.day());
        (next <= today).then(|| Self::of(self.unit, next))
    }

    pub fn contains(self, day: Date) -> bool {
        (self.first..=self.last).contains(&day)
    }

    pub fn days(self) -> impl Iterator<Item = Date> {
        successors(Some(self.first), |day| day.tomorrow().ok())
            .take_while(move |day| *day <= self.last)
    }

    /// `Bu hafta, 28 Aralık - 3 Ocak` ya da `Kasım 2026`.
    pub fn title(self, today: Date) -> String {
        let is_near = |range: Self| range.contains(today);
        let near = match self.unit {
            Unit::Week if is_near(self) => "Bu hafta, ",
            Unit::Month if is_near(self) => "Bu ay, ",
            Unit::Week if self.after(today).is_some_and(is_near) => "Geçen hafta, ",
            Unit::Month if self.after(today).is_some_and(is_near) => "Geçen ay, ",
            _ => "",
        };
        let days = match self.unit {
            Unit::Month => format!("{} {}", month_name(self.first), self.first.year()),
            Unit::Week => {
                let first = match self.first.month() == self.last.month() {
                    true => self.first.day().to_string(),
                    false => format_short_day(self.first),
                };
                let year = match self.last.year() == today.year() || !near.is_empty() {
                    true => String::new(),
                    false => format!(" {}", self.last.year()),
                };
                format!("{first} - {}{year}", format_short_day(self.last))
            }
        };
        format!("{near}{days}")
    }
}

/// Önceki haftanın ya da ayın aynı uzunluktaki kısmıyla fark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub earlier: Duration,
    /// Aralık sürüyor: önceki aralığın yalnızca aynı günlerine bakıldı.
    pub is_partial: bool,
}

/// Seçilen aralığın özeti. Günlerin, projelerin ve toplamın dakikaları
/// birbirini tutar; günler Tarla'dakiyle aynıdır.
#[derive(Clone, Debug)]
pub struct Summary {
    pub total: Duration,
    /// Aralığın bütün günleri, boş olanlar da.
    pub days: Vec<(Date, Duration)>,
    /// Uzundan kısaya; projesi olmayanlar sonda.
    pub sources: Vec<(Source, Duration)>,
    /// Önceki aralığın kaydı yoksa boştur.
    pub change: Option<Change>,
    /// Tahmini ve en az bir dakika odağı olan biten işler, yeniden eskiye.
    pub finished: Vec<Finished>,
    /// Odak başlatılmadan bitenler; tahminleri ölçülemez.
    pub unfocused: usize,
}

impl Summary {
    /// `since`, kaydın başladığı gündür.
    pub fn new(stats: &Stats, range: Range, since: Date, today: Date) -> Self {
        let mut days = Vec::new();
        let mut sources: Vec<(Source, Duration, Duration)> = Vec::new();
        for day in range.days() {
            let (spent, cells) = stats.day(day);
            for (source, rounded, exact) in cells {
                match sources.iter_mut().find(|(known, ..)| *known == source) {
                    Some((_, total, all)) => {
                        *total += rounded;
                        *all += exact;
                    }
                    None => sources.push((source, rounded, exact)),
                }
            }
            days.push((day, spent));
        }
        // Dakikayı bulmayan yer kendi süresiyle kalır.
        let mut sources: Vec<_> = sources
            .into_iter()
            .map(|(source, total, exact)| match total.is_zero() {
                true => (source, exact.min(Duration::from_secs(59))),
                false => (source, total),
            })
            .collect();
        sources.sort_by_key(|(source, spent)| {
            let is_project = matches!(source, Source::Project { .. });
            (!is_project, Reverse(*spent), source.name().to_owned())
        });
        let done = |finished: &&Finished| range.contains(finished.day);
        let (finished, unfocused): (Vec<_>, Vec<_>) = stats
            .finished
            .iter()
            .filter(done)
            .cloned()
            .partition(|finished| !whole_minutes(finished.worked).is_zero());
        Self {
            total: sum(&days),
            days,
            sources,
            change: stats.change(range, since, today),
            finished,
            unfocused: unfocused.len(),
        }
    }

    /// Bitenlerin tahminleri ve odakları toplamı.
    pub fn estimated(&self) -> (Duration, Duration) {
        let finished = self.finished.iter();
        finished.fold((Duration::ZERO, Duration::ZERO), |(estimate, worked), f| {
            (estimate + f.estimate, worked + whole_minutes(f.worked))
        })
    }

    /// Odaklanılan gün sayısı.
    pub fn active_days(&self) -> usize {
        self.days
            .iter()
            .filter(|(_, spent)| !spent.is_zero())
            .count()
    }

    pub fn longest(&self) -> Option<(Date, Duration)> {
        let days = self.days.iter().rev().copied();
        days.max_by_key(|(_, spent)| *spent)
            .filter(|(_, spent)| !spent.is_zero())
    }
}

impl Stats {
    /// Günün odağı ve yerlere dağılımı: tam dakikası ve kendisi.
    fn day(&self, day: Date) -> (Duration, Vec<(Source, Duration, Duration)>) {
        let focused = self.focused.iter().filter(|focused| focused.day == day);
        let mut cells: Vec<_> = focused
            .map(|focused| (focused.source.clone(), focused.spent, focused.spent))
            .collect();
        let spent = cells.iter().map(|(_, _, exact)| *exact).sum();
        round_together(spent, cells.iter_mut().map(|(_, time, _)| time).collect());
        for (_, time, _) in &mut cells {
            *time = whole_minutes(*time);
        }
        (spent, cells)
    }

    fn change(&self, range: Range, since: Date, today: Date) -> Option<Change> {
        let earlier = range.before();
        if earlier.first < since {
            return None;
        }
        let is_partial = range.contains(today) && today < range.last;
        let passed = match is_partial {
            true => range.days().take_while(|day| *day <= today).count(),
            false => usize::MAX,
        };
        let days = earlier.days().take(passed);
        let days: Vec<_> = days.map(|day| (day, self.day(day).0)).collect();
        Some(Change {
            earlier: sum(&days),
            is_partial,
        })
    }
}

/// Günler tek tek yazıldığı için toplam da onların tam dakikalarıdır.
fn sum(days: &[(Date, Duration)]) -> Duration {
    days.iter().map(|(_, spent)| whole_minutes(*spent)).sum()
}

pub fn whole_minutes(time: Duration) -> Duration {
    Duration::from_secs(time.as_secs() / 60 * 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    /// Çarşamba.
    const TODAY: Date = date(2026, 12, 30);
    const START: Date = date(2026, 12, 21);

    fn project(id: i64) -> Source {
        let name = format!("Proje {id}");
        Source::Project { id, name }
    }

    fn stats(focused: &[(Date, Source, u64)]) -> Stats {
        let focused = focused.iter().cloned();
        let focused = focused.map(|(day, source, secs)| Focused {
            day,
            source,
            spent: Duration::from_secs(secs),
        });
        Stats {
            focused: focused.collect(),
            finished: Vec::new(),
        }
    }

    fn minutes(time: Duration) -> u64 {
        time.as_secs() / 60
    }

    #[test]
    fn hafta_pazartesi_baslar_ve_gelecege_gidilmez() {
        let week = Range::of(Unit::Week, TODAY);
        assert_eq!(
            (week.first, week.last),
            (date(2026, 12, 28), date(2027, 1, 3))
        );
        assert_eq!(week.days().count(), 7);
        assert_eq!(week.after(TODAY), None);
        assert_eq!(week.before().after(TODAY), Some(week));
        let month = Range::of(Unit::Month, TODAY);
        assert_eq!(month.days().count(), 31);
        assert_eq!(month.before().last, date(2026, 11, 30));
    }

    #[test]
    fn aralik_adiyla_yazilir() {
        let week = Range::of(Unit::Week, TODAY);
        assert_eq!(week.title(TODAY), "Bu hafta, 28 Aralık - 3 Ocak");
        assert_eq!(week.before().title(TODAY), "Geçen hafta, 21 - 27 Aralık");
        assert_eq!(week.before().before().title(TODAY), "14 - 20 Aralık");
        let old = Range::of(Unit::Week, date(2025, 3, 5));
        assert_eq!(old.title(TODAY), "3 - 9 Mart 2025");
        let month = Range::of(Unit::Month, TODAY);
        assert_eq!(month.title(TODAY), "Bu ay, Aralık 2026");
        assert_eq!(month.before().title(TODAY), "Geçen ay, Kasım 2026");
        assert_eq!(month.before().before().title(TODAY), "Ekim 2026");
    }

    #[test]
    fn gunler_projeler_ve_toplam_birbirini_tutar() {
        let monday = date(2026, 12, 28);
        let stats = stats(&[
            (monday, project(1), 90),
            (monday, project(2), 100),
            (monday, Source::NoProject, 50),
            (TODAY, project(1), 95),
            (TODAY, Source::Deleted, 40),
        ]);
        let summary = Summary::new(&stats, Range::of(Unit::Week, TODAY), START, TODAY);
        // 240 saniye 4 dakika, 135 saniye 2 dakikadır.
        assert_eq!(minutes(summary.days[0].1), 4);
        assert_eq!(minutes(summary.days[2].1), 2);
        assert_eq!(minutes(summary.total), 6);
        let shared: u64 = summary
            .sources
            .iter()
            .map(|(_, spent)| minutes(*spent))
            .sum();
        assert_eq!(shared, 6);
        let last = summary.sources.last().unwrap();
        assert!(!matches!(last.0, Source::Project { .. }));
        assert_eq!(summary.active_days(), 2);
        assert_eq!(summary.longest().unwrap().0, monday);
    }

    #[test]
    fn suren_hafta_ayni_gunlerle_karsilastirilir() {
        let stats = stats(&[
            (date(2026, 12, 22), project(1), 600),
            // Geçen cuma, bu haftanın henüz gelmeyen gününe düşer.
            (date(2026, 12, 25), project(1), 6000),
            (date(2026, 12, 29), project(1), 900),
        ]);
        let week = Range::of(Unit::Week, TODAY);
        let change = Summary::new(&stats, week, START, TODAY).change.unwrap();
        assert!(change.is_partial);
        assert_eq!(minutes(change.earlier), 10);
        // Hafta bitince bütün günlere bakılır.
        let sunday = date(2027, 1, 3);
        let change = Summary::new(&stats, week, START, sunday).change.unwrap();
        assert!(!change.is_partial);
        assert_eq!(minutes(change.earlier), 110);
        // Kaydın ortasında başladığı hafta ölçü olmaz.
        let late = date(2026, 12, 22);
        assert_eq!(Summary::new(&stats, week, late, TODAY).change, None);
    }

    #[test]
    fn odaksiz_biten_is_tahmine_katilmaz() {
        let finished = |day, worked| Finished {
            title: String::new(),
            day,
            estimate: Duration::from_secs(1800),
            worked: Duration::from_secs(worked),
        };
        let stats = Stats {
            focused: Vec::new(),
            finished: vec![
                finished(TODAY, 2450),
                finished(TODAY, 59),
                finished(TODAY, 0),
                finished(START, 600),
            ],
        };
        let summary = Summary::new(&stats, Range::of(Unit::Week, TODAY), START, TODAY);
        assert_eq!((summary.finished.len(), summary.unfocused), (1, 2));
        let (estimate, worked) = summary.estimated();
        assert_eq!((minutes(estimate), minutes(worked)), (30, 40));
    }
}
