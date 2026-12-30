//! Odak karnesi: biten turun süresi hangi programlarda geçti?

use std::{
    cmp::Reverse,
    time::{Duration, SystemTime},
};

use crate::{
    activity::Detail,
    db::activity::{AppTime, Part},
};

/// Turun duraklatılmadan çalışılan bir parçası.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub started: SystemTime,
    pub ended: SystemTime,
}

/// Bir programın önde durduğu kesintisiz aralık.
#[derive(Clone, Debug)]
pub struct Visit {
    pub app_id: i64,
    pub name: String,
    pub detail: Detail,
    pub started: SystemTime,
    pub ended: SystemTime,
}

/// Süreler tam dakikadır ve toplamları odak süresini verir. Bir dakikayı
/// bulmayan program kendi süresiyle kalır.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub focused: Duration,
    /// Uzundan kısaya.
    pub apps: Vec<AppTime>,
    /// Seçilmeyen programlar, Algodit'in kendisi ve boşta geçen süre.
    pub rest: Duration,
}

impl Report {
    pub fn new(focused: Duration, runs: &[Run], visits: Vec<Visit>) -> Self {
        let mut apps: Vec<AppTime> = Vec::new();
        for visit in visits {
            let spent = runs.iter().map(|run| overlap(run, &visit)).sum();
            if spent > Duration::ZERO {
                add(&mut apps, visit, spent);
            }
        }
        for app in &mut apps {
            app.parts.sort_by_key(|part| Reverse(part.spent));
        }
        apps.sort_by(|a, b| b.spent.cmp(&a.spent).then_with(|| a.name.cmp(&b.name)));

        let tracked = apps.iter().map(|app| app.spent).sum();
        let mut rest = focused.saturating_sub(tracked);
        let times = apps.iter_mut().map(|app| &mut app.spent);
        round_together(focused, times.chain([&mut rest]).collect());
        for app in &mut apps {
            let parts = app.parts.iter_mut().map(|part| &mut part.spent);
            round_together(app.spent, parts.collect());
        }
        Self {
            focused,
            apps,
            rest,
        }
    }

    /// Seçilen programlarda geçen süre.
    pub fn tracked(&self) -> Duration {
        self.focused.saturating_sub(self.rest)
    }
}

fn overlap(run: &Run, visit: &Visit) -> Duration {
    let started = run.started.max(visit.started);
    let ended = run.ended.min(visit.ended);
    ended.duration_since(started).unwrap_or_default()
}

fn add(apps: &mut Vec<AppTime>, visit: Visit, spent: Duration) {
    let index = apps.iter().position(|app| app.app_id == visit.app_id);
    let index = index.unwrap_or_else(|| {
        apps.push(AppTime {
            app_id: visit.app_id,
            name: visit.name,
            spent: Duration::ZERO,
            parts: Vec::new(),
        });
        apps.len() - 1
    });
    let app = &mut apps[index];
    app.spent += spent;
    let Detail {
        project,
        language,
        site,
    } = visit.detail;
    let same = app
        .parts
        .iter_mut()
        .find(|part| part.project == project && part.language == language && part.site == site);
    match same {
        Some(part) => part.spent += spent,
        None => app.parts.push(Part {
            project,
            language,
            site,
            spent,
        }),
    }
}

/// Süreleri tam dakikaya çevirir. Hepsi aşağı yuvarlansaydı toplam eksik
/// kalırdı; açık, kesilen parçası en büyük olanlara birer dakika verilerek kapanır.
pub(crate) fn round_together(whole: Duration, mut times: Vec<&mut Duration>) {
    let minutes = |time: &Duration| time.as_secs() / 60;
    let floor: u64 = times.iter().map(|time| minutes(time)).sum();
    let missing = minutes(&whole).saturating_sub(floor) as usize;
    times.sort_by_key(|time| Reverse(**time - Duration::from_secs(minutes(time) * 60)));
    for (index, time) in times.into_iter().enumerate() {
        let rounded = minutes(time) + u64::from(index < missing);
        if rounded > 0 {
            *time = Duration::from_secs(rounded * 60);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDITOR: i64 = 1;
    const BROWSER: i64 = 2;

    fn at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
    }

    fn run(started: u64, ended: u64) -> Run {
        Run {
            started: at(started),
            ended: at(ended),
        }
    }

    fn visit(app_id: i64, started: u64, ended: u64) -> Visit {
        Visit {
            app_id,
            name: format!("Program {app_id}"),
            detail: Detail::default(),
            started: at(started),
            ended: at(ended),
        }
    }

    /// Programların ve kalanın saniyeleri.
    fn secs(focused: u64, runs: &[Run], visits: Vec<Visit>) -> (Vec<(i64, u64)>, u64) {
        let report = Report::new(Duration::from_secs(focused), runs, visits);
        let apps = report.apps.iter();
        let apps = apps.map(|app| (app.app_id, app.spent.as_secs())).collect();
        (apps, report.rest.as_secs())
    }

    #[test]
    fn duraklatilan_sure_karneye_girmez() {
        // 10 dakika çalışıldı, 10 dakika duraklatıldı, 5 dakika daha çalışıldı.
        let runs = [run(0, 600), run(1200, 1500)];
        let visits = vec![
            visit(EDITOR, 0, 660),
            visit(BROWSER, 660, 1260),
            visit(EDITOR, 1260, 1500),
        ];
        // Tarayıcının 10 dakikasının yalnızca son dakikası turun içindedir.
        assert_eq!(secs(900, &runs, visits), (vec![(1, 840), (2, 60)], 0));
    }

    #[test]
    fn turun_disi_kesilir() {
        let visits = vec![visit(EDITOR, 0, 5000)];
        assert_eq!(secs(1500, &[run(1000, 2500)], visits), (vec![(1, 1500)], 0));
        let visits = vec![visit(EDITOR, 0, 1000), visit(BROWSER, 2500, 3000)];
        assert_eq!(secs(1500, &[run(1000, 2500)], visits), (vec![], 1500));
    }

    #[test]
    fn gece_yarisinda_bolunen_aralik_tek_satirdir() {
        let visits = vec![visit(EDITOR, 0, 600), visit(EDITOR, 600, 1200)];
        let report = Report::new(Duration::from_secs(1500), &[run(0, 1500)], visits);
        assert_eq!(report.apps.len(), 1);
        assert_eq!(report.apps[0].parts.len(), 1);
        assert_eq!(report.apps[0].spent, Duration::from_secs(1200));
        assert_eq!(report.tracked(), Duration::from_secs(1200));
    }

    #[test]
    fn dakikalarin_toplami_odak_suresidir() {
        // 16:40, 5:40 ve kalan 2:40: aşağı yuvarlansa 23 dakika görünürdü.
        let visits = vec![visit(EDITOR, 0, 1000), visit(BROWSER, 1000, 1340)];
        let (apps, rest) = secs(1500, &[run(0, 1500)], visits);
        assert_eq!((apps, rest), (vec![(1, 17 * 60), (2, 6 * 60)], 2 * 60));
        // Bir dakikayı bulmayan program kaybolmaz.
        let visits = vec![visit(EDITOR, 0, 1480), visit(BROWSER, 1480, 1500)];
        let (apps, rest) = secs(1500, &[run(0, 1500)], visits);
        assert_eq!((apps, rest), (vec![(1, 1500), (2, 20)], 0));
    }

    #[test]
    fn saat_farki_kalani_eksiye_dusurmez() {
        // Sayaç duvar saatinden birkaç saniye geri kalabilir.
        let visits = vec![visit(EDITOR, 0, 1504)];
        assert_eq!(secs(1500, &[run(0, 1504)], visits), (vec![(1, 1500)], 0));
    }

    #[test]
    fn ayrintilar_uzundan_kisaya_toplanir() {
        let site = |name: &str, started, ended| Visit {
            detail: Detail {
                site: Some(name.into()),
                ..Detail::default()
            },
            ..visit(BROWSER, started, ended)
        };
        let visits = vec![
            site("a.com", 0, 100),
            site("b.com", 100, 250),
            site("a.com", 250, 350),
        ];
        let report = Report::new(Duration::from_secs(600), &[run(0, 600)], visits);
        let parts: Vec<_> = report.apps[0]
            .parts
            .iter()
            .map(|part| (part.site.as_deref().unwrap(), part.spent.as_secs()))
            .collect();
        // 3:20 ile 2:30, toplam 5:50; kalan 4:10 aşağı yuvarlanınca program 6 dakikadır.
        assert_eq!(parts, [("a.com", 180), ("b.com", 180)]);
        assert_eq!(report.apps[0].spent, Duration::from_secs(360));
    }
}
