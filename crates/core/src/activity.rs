//! Aktivite takibi: ara ara bakılan öndeki programdan kesintisiz aralıklar çıkarır.

use std::time::Duration;

use jiff::ZonedDateTime;

/// Bu kadar süre tuşa ya da fareye dokunulmazsa başında kimse yok sayılır.
pub const IDLE_AFTER: Duration = Duration::from_secs(5 * 60);
/// İki bakış arası bundan uzunsa arada bilgisayar uyumuştur.
const LONGEST_GAP: Duration = Duration::from_secs(30);

/// Programda ne yapıldığı. Okunamayan alan boştur.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Detail {
    pub project: Option<String>,
    pub language: Option<String>,
    pub site: Option<String>,
}

/// Tek programda ve tek ayrıntıda geçen kesintisiz süre. Gece yarısını aşmaz.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub app: i64,
    pub detail: Detail,
    pub started: ZonedDateTime,
    pub ended: ZonedDateTime,
}

impl Span {
    /// Aynı aralığın eski ve yeni hâli mi?
    pub fn is_same(&self, other: &Self) -> bool {
        self.app == other.app && self.started == other.started
    }
}

#[derive(Default)]
pub struct Tracker {
    span: Option<Span>,
    looked: Option<ZonedDateTime>,
}

impl Tracker {
    /// Süren aralık.
    pub fn current(&self) -> Option<&Span> {
        self.span.as_ref()
    }

    /// Süren aralık bu programınsa bırakılır; sonraki bakışta yenisi başlar.
    pub fn forget(&mut self, app: i64) {
        self.span.take_if(|span| span.app == app);
    }

    /// `front` öndeki program ile ayrıntısıdır, takip edilmiyorsa boştur.
    /// `idle` son dokunuştan beri geçen süredir. Biten aralıkları döner.
    pub fn look(
        &mut self,
        now: &ZonedDateTime,
        front: Option<(i64, Detail)>,
        idle: Duration,
    ) -> Vec<Span> {
        let looked = self.looked.replace(now.clone());
        let is_away = idle >= IDLE_AFTER;
        let mut over = Vec::new();
        if let Some(mut span) = self.span.take() {
            // Saat geri alındıysa da aralık son bakışta biter.
            let gap = looked.and_then(|looked| Duration::try_from(looked.duration_until(now)).ok());
            if gap.is_none_or(|gap| gap > LONGEST_GAP) {
                over.push(span);
            } else if is_away {
                let touched = now.checked_sub(idle).unwrap_or_else(|_| now.clone());
                span.ended = touched.max(span.started.clone());
                over.push(span);
            } else {
                if let Ok(midnight) = now.start_of_day()
                    && span.started < midnight
                {
                    let next = Span {
                        app: span.app,
                        detail: span.detail.clone(),
                        started: midnight.clone(),
                        ended: midnight.clone(),
                    };
                    span.ended = midnight;
                    over.push(std::mem::replace(&mut span, next));
                }
                span.ended = now.clone();
                let is_same = front
                    .as_ref()
                    .is_some_and(|(app, detail)| *app == span.app && *detail == span.detail);
                if is_same {
                    self.span = Some(span);
                } else {
                    over.push(span);
                }
            }
        }
        if self.span.is_none() && !is_away {
            self.span = front.map(|(app, detail)| Span {
                app,
                detail,
                started: now.clone(),
                ended: now.clone(),
            });
        }
        over
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::{ToSpan as _, civil::date, tz::TimeZone};

    const EDITOR: Option<i64> = Some(1);
    const BROWSER: Option<i64> = Some(2);
    const BUSY: Duration = Duration::ZERO;

    /// Saat 10:00'dan başlayan deneme; `after` saniye olarak ilerler.
    struct Day {
        start: ZonedDateTime,
        tracker: Tracker,
        over: Vec<Span>,
    }

    impl Day {
        fn at(hour: i8, minute: i8) -> Self {
            let start = date(2026, 12, 28).at(hour, minute, 0, 0);
            Self {
                start: start.to_zoned_datetime(TimeZone::UTC).unwrap(),
                tracker: Tracker::default(),
                over: Vec::new(),
            }
        }

        fn look(&mut self, after: i64, app: Option<i64>, idle: Duration) {
            let front = app.map(|app| (app, Detail::default()));
            let now = &self.start + after.seconds();
            self.over.extend(self.tracker.look(&now, front, idle));
        }

        /// 5 saniyede bir bakar; `until` de bakılır.
        fn work(&mut self, from: i64, until: i64, app: Option<i64>) {
            for after in (from..=until).step_by(5) {
                self.look(after, app, BUSY);
            }
        }

        /// Biten ve süren aralıklar: program ile başlangıç ve bitiş saniyesi.
        fn spans(&self) -> Vec<(i64, i64, i64)> {
            let after = |time: &ZonedDateTime| self.start.duration_until(time).as_secs();
            let all = self.over.iter().chain(self.tracker.current());
            all.map(|span| (span.app, after(&span.started), after(&span.ended)))
                .collect()
        }
    }

    #[test]
    fn program_degisince_yeni_aralik_baslar() {
        let mut day = Day::at(10, 0);
        day.work(0, 60, EDITOR);
        day.work(65, 120, BROWSER);
        // Takip edilmeyen programda geçen süre sayılmaz.
        day.work(125, 200, None);
        day.work(205, 210, EDITOR);
        assert_eq!(day.spans(), [(1, 0, 65), (2, 65, 125), (1, 205, 210)]);
    }

    #[test]
    fn ayrinti_degisince_yeni_aralik_baslar() {
        let mut day = Day::at(10, 0);
        for (after, language) in [(0, "Rust"), (5, "Rust"), (10, "SQL"), (15, "SQL")] {
            let detail = Detail {
                language: Some(language.into()),
                ..Detail::default()
            };
            let now = &day.start + after.seconds();
            let over = day.tracker.look(&now, Some((1, detail)), BUSY);
            day.over.extend(over);
        }
        assert_eq!(day.spans(), [(1, 0, 10), (1, 10, 15)]);
        let current = day.tracker.current().unwrap();
        assert_eq!(current.detail.language.as_deref(), Some("SQL"));
    }

    #[test]
    fn kisa_gidip_gelme_sureyi_bozmaz() {
        let mut day = Day::at(10, 0);
        day.work(0, 30, EDITOR);
        day.look(35, BROWSER, BUSY);
        day.work(40, 60, EDITOR);
        assert_eq!(day.spans(), [(1, 0, 35), (2, 35, 40), (1, 40, 60)]);
    }

    #[test]
    fn bosta_gecen_sure_sayilmaz() {
        let mut day = Day::at(10, 0);
        day.work(0, 60, EDITOR);
        for after in (65..=600).step_by(5) {
            day.look(after, EDITOR, Duration::from_secs(after as u64 - 60));
        }
        // Son dokunuş 60. saniyedeydi.
        assert_eq!(day.spans(), [(1, 0, 60)]);
        day.work(605, 610, EDITOR);
        assert_eq!(day.spans(), [(1, 0, 60), (1, 605, 610)]);
    }

    #[test]
    fn uyku_sayilmaz() {
        let mut day = Day::at(10, 0);
        day.work(0, 60, EDITOR);
        day.work(3600, 3620, EDITOR);
        assert_eq!(day.spans(), [(1, 0, 60), (1, 3600, 3620)]);
        // Geri alınan saat eksi süre yazdırmaz.
        day.look(1800, EDITOR, BUSY);
        day.look(1805, EDITOR, BUSY);
        assert_eq!(day.spans()[2..], [(1, 1800, 1805)]);
    }

    #[test]
    fn silinen_programin_araligi_bastan_baslar() {
        let mut day = Day::at(10, 0);
        day.work(0, 60, EDITOR);
        day.tracker.forget(2);
        assert_eq!(day.spans(), [(1, 0, 60)]);
        day.tracker.forget(1);
        day.work(65, 75, EDITOR);
        assert_eq!(day.spans(), [(1, 65, 75)]);
    }

    #[test]
    fn gece_yarisinda_bolunur() {
        let mut day = Day::at(23, 59);
        day.work(3, 88, EDITOR);
        assert_eq!(day.spans(), [(1, 3, 60), (1, 60, 88)]);
        let [before, after] = [day.over[0].clone(), day.tracker.current().unwrap().clone()];
        assert_eq!(before.started.date(), date(2026, 12, 28));
        assert_eq!(after.started.date(), date(2026, 12, 29));

        let mut day = Day::at(23, 59);
        day.work(40, 55, EDITOR);
        day.look(62, BROWSER, BUSY);
        assert_eq!(day.spans(), [(1, 40, 60), (1, 60, 62), (2, 62, 62)]);
    }
}
