//! Odak sayacı: saf bir durum makinesi. Ekranı, veritabanını ve saati bilmez.
//!
//! ```text
//! Odak ⇄ Duraklatıldı
//!   ├─ tur doldu, iş sürüyor ───────────────→ Mola
//!   └─ süre doldu / "Bitir" → "İş bitti mi?" → Mola
//! Mola → (bitti ya da atlandı) → Hazır → Odak
//! ```
//!
//! Odak süresi çağıranın ölçtüğü geçen süreyle ilerler; uyku sayılmaz.
//! Mola ise gerçek saatle biter, çünkü bilgisayar kapalıyken de dinlenilir.

use std::time::{Duration, SystemTime};

const MINUTE: Duration = Duration::from_secs(60);

/// Çalışma ve mola aralığı: 25-5, 45-15 gibi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rhythm {
    pub work: Duration,
    pub rest: Duration,
}

impl Rhythm {
    /// Süresi de ritmi de olmayan işler bununla çalışır.
    pub const DEFAULT: Self = Self {
        work: Duration::from_secs(25 * 60),
        rest: Duration::from_secs(5 * 60),
    };
}

/// Bir işin kalan süresi ve ritmi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// Kalan çalışma süresi. `None` ise iş süresizdir.
    remaining: Option<Duration>,
    /// `None` ise iş kesintisizdir.
    rhythm: Option<Rhythm>,
    /// Kesintisiz işte molanın çalışılan süreye oranı.
    rest_ratio: f64,
}

impl Plan {
    pub fn new(remaining: Option<Duration>, rhythm: Option<Rhythm>, rest_ratio: f64) -> Self {
        let rhythm = match (remaining, rhythm) {
            (None, None) => Some(Rhythm::DEFAULT),
            _ => rhythm,
        };
        Self {
            remaining,
            rhythm,
            rest_ratio,
        }
    }

    pub fn is_open_ended(&self) -> bool {
        self.remaining.is_none()
    }

    fn next_round(&self) -> Duration {
        match (self.rhythm, self.remaining) {
            (Some(rhythm), Some(left)) => rhythm.work.min(left),
            (Some(rhythm), None) => rhythm.work,
            (None, Some(left)) => left,
            (None, None) => Rhythm::DEFAULT.work,
        }
    }

    fn rest_after(&self, worked: Duration) -> Duration {
        match self.rhythm {
            Some(rhythm) => rhythm.rest,
            None => Duration::from_secs((worked.as_secs_f64() * self.rest_ratio).round() as u64),
        }
    }

    /// Kalan işin tur tur dökümü. Süresiz işte yalnızca sıradaki turdur.
    fn segments(&self) -> Vec<Segment> {
        let (Some(rhythm), Some(mut left)) = (self.rhythm, self.remaining) else {
            return vec![Segment::ahead(self.next_round(), false)];
        };
        let mut segments = Vec::new();
        while !left.is_zero() {
            let work = rhythm.work.min(left);
            left -= work;
            segments.push(Segment::ahead(work, false));
            if !left.is_zero() {
                segments.push(Segment::ahead(rhythm.rest, true));
            }
        }
        segments
    }
}

/// İşin bir parçası: bir odak turu ya da bir mola.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub length: Duration,
    /// Bunun ne kadarı geçti.
    pub passed: Duration,
    pub is_break: bool,
}

impl Segment {
    fn ahead(length: Duration, is_break: bool) -> Self {
        Self {
            length,
            passed: Duration::ZERO,
            is_break,
        }
    }

    fn over(length: Duration, is_break: bool) -> Self {
        Self {
            length,
            passed: length,
            is_break,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Focus,
    Paused,
    /// "İş bitti mi?" sorusu bekleniyor.
    AskDone,
    Break {
        planned: Duration,
        ends_at: SystemTime,
    },
    /// Mola bitti, kullanıcının devam etmesi bekleniyor.
    Ready,
    /// İş kapandı, sayaç boşta.
    Idle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Tur bitti, iş sürüyor; mola başladı.
    RoundOver,
    /// İşin süresi doldu; "bitti mi?" sorulacak.
    TimeUp,
    BreakOver,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Focus {
    plan: Plan,
    phase: Phase,
    planned: Duration,
    elapsed: Duration,
    task_done: bool,
    /// Bu çalışmada geride kalan turlar ve molalar.
    history: Vec<Segment>,
}

impl Focus {
    pub fn start(plan: Plan) -> Self {
        let planned = plan.next_round();
        Self {
            plan,
            phase: if planned.is_zero() {
                Phase::AskDone
            } else {
                Phase::Focus
            },
            planned,
            elapsed: Duration::ZERO,
            task_done: false,
            history: Vec::new(),
        }
    }

    /// Program kapanınca yarıda kalan oturum: duraklatılmış olarak geri gelir.
    pub fn restore(plan: Plan, planned: Duration, elapsed: Duration) -> Self {
        Self {
            plan,
            phase: Phase::Paused,
            planned,
            elapsed: elapsed.min(planned),
            task_done: false,
            history: Vec::new(),
        }
    }

    /// Program kapanınca yarıda kalan mola.
    pub fn restore_break(
        plan: Plan,
        planned: Duration,
        ends_at: SystemTime,
        task_done: bool,
    ) -> Self {
        Self {
            phase: Phase::Break { planned, ends_at },
            task_done,
            ..Self::start(plan)
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// Bu turda çalışılan süre.
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Bu turun planlanan süresi.
    pub fn planned(&self) -> Duration {
        self.planned
    }

    pub fn task_done(&self) -> bool {
        self.task_done
    }

    /// Ekranda geri sayan süre.
    pub fn time_left(&self, now: SystemTime) -> Duration {
        match self.phase {
            Phase::Focus | Phase::Paused | Phase::Ready => self.planned - self.elapsed,
            Phase::Break { ends_at, .. } => ends_at.duration_since(now).unwrap_or_default(),
            Phase::AskDone | Phase::Idle => Duration::ZERO,
        }
    }

    /// İşin baştan sona dökümü: geçen, süren ve sıradaki parçalar.
    pub fn track(&self, now: SystemTime) -> Vec<Segment> {
        let mut track = self.history.clone();
        match self.phase {
            Phase::Focus | Phase::Paused | Phase::Ready => {
                let mut ahead = self.plan.segments();
                if let Some(current) = ahead.first_mut() {
                    current.length = self.planned;
                    current.passed = self.elapsed;
                }
                track.append(&mut ahead);
            }
            Phase::Break { planned, .. } => {
                track.push(Segment {
                    length: planned,
                    passed: planned.saturating_sub(self.time_left(now)),
                    is_break: true,
                });
                if !self.task_done {
                    track.append(&mut self.plan.segments());
                }
            }
            Phase::AskDone => track.append(&mut self.plan.segments()),
            Phase::Idle => {}
        }
        track.retain(|segment| !segment.length.is_zero());
        track
    }

    /// Zamanı ilerletir. `worked`, son çağrıdan beri uyanık geçen süredir.
    pub fn tick(&mut self, worked: Duration, now: SystemTime) -> Option<Event> {
        match self.phase {
            Phase::Focus => {
                self.elapsed = (self.elapsed + worked).min(self.planned);
                (self.elapsed == self.planned).then(|| self.finish_round(now))
            }
            Phase::Break { ends_at, .. } if now >= ends_at => {
                self.after_break();
                Some(Event::BreakOver)
            }
            _ => None,
        }
    }

    pub fn pause(&mut self) {
        if self.phase == Phase::Focus {
            self.phase = Phase::Paused;
        }
    }

    pub fn resume(&mut self) {
        if matches!(self.phase, Phase::Paused | Phase::Ready) {
            self.phase = Phase::Focus;
        }
    }

    /// "Bitir": tur erken kapanır ve işin bitip bitmediği sorulur.
    pub fn stop(&mut self) {
        if matches!(self.phase, Phase::Focus | Phase::Paused) {
            self.consume_round();
            self.phase = Phase::AskDone;
        }
    }

    /// "Evet, bitti": iş kapanır, mola başlar.
    pub fn confirm_done(&mut self, now: SystemTime) {
        if self.phase == Phase::AskDone {
            self.task_done = true;
            self.start_break(now);
        }
    }

    /// Moladayken ya da devam etmeden önce işin listeden işaretlenmesi.
    pub fn mark_done(&mut self, done: bool) {
        match self.phase {
            Phase::Break { .. } => self.task_done = done,
            Phase::Ready if done => {
                self.task_done = true;
                self.phase = Phase::Idle;
            }
            _ => {}
        }
    }

    /// "Hayır": `extra` işin süresine eklenir, moladan sonra devam edilir.
    /// Kalan süre de ek süre de yoksa bir şey değişmez ve `false` döner.
    pub fn not_done(&mut self, extra: Duration, now: SystemTime) -> bool {
        if self.phase != Phase::AskDone {
            return false;
        }
        let remaining = self.plan.remaining.map(|left| left + extra);
        if remaining.is_some_and(|left| left.is_zero()) {
            return false;
        }
        self.plan.remaining = remaining;
        self.start_break(now);
        true
    }

    pub fn skip_break(&mut self) {
        if matches!(self.phase, Phase::Break { .. }) {
            self.after_break();
        }
    }

    /// Molayı uzatır ya da kısaltır; mola en az bir dakika kalır.
    pub fn change_break(&mut self, minutes: i64, now: SystemTime) {
        let Phase::Break { planned, ends_at } = self.phase else {
            return;
        };
        let left = ends_at.duration_since(now).unwrap_or_default();
        let change = MINUTE * minutes.unsigned_abs() as u32;
        let new_left = if minutes >= 0 {
            left + change
        } else {
            left.saturating_sub(change).max(MINUTE.min(left))
        };
        self.phase = Phase::Break {
            planned: (planned + new_left).saturating_sub(left),
            ends_at: now + new_left,
        };
    }

    fn finish_round(&mut self, now: SystemTime) -> Event {
        self.consume_round();
        if self.plan.remaining.is_some_and(|left| left.is_zero()) {
            self.phase = Phase::AskDone;
            Event::TimeUp
        } else {
            self.start_break(now);
            Event::RoundOver
        }
    }

    fn consume_round(&mut self) {
        let elapsed = self.elapsed;
        self.history.push(Segment::over(elapsed, false));
        self.plan.remaining = self.plan.remaining.map(|left| left.saturating_sub(elapsed));
    }

    fn start_break(&mut self, now: SystemTime) {
        let planned = self.plan.rest_after(self.elapsed);
        if self.elapsed.is_zero() || planned < Duration::from_secs(1) {
            // Çalışılmadıysa ya da oran sıfırsa dinlenecek bir şey yok.
            return self.after_break();
        }
        self.phase = Phase::Break {
            planned,
            ends_at: now + planned,
        };
    }

    fn after_break(&mut self) {
        if let Phase::Break { planned, .. } = self.phase {
            self.history.push(Segment::over(planned, true));
        }
        if self.task_done {
            self.phase = Phase::Idle;
        } else {
            self.planned = self.plan.next_round();
            self.elapsed = Duration::ZERO;
            self.phase = Phase::Ready;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: SystemTime = SystemTime::UNIX_EPOCH;

    fn min(minutes: u64) -> Duration {
        MINUTE * minutes as u32
    }

    fn at(minutes: u64) -> SystemTime {
        NOW + min(minutes)
    }

    fn whole(minutes: u64) -> Plan {
        Plan::new(Some(min(minutes)), None, 0.25)
    }

    fn pomodoro(minutes: Option<u64>) -> Plan {
        Plan::new(minutes.map(min), Some(Rhythm::DEFAULT), 0.25)
    }

    fn break_len(focus: &Focus) -> Duration {
        match focus.phase() {
            Phase::Break { planned, .. } => planned,
            other => panic!("mola bekleniyordu: {other:?}"),
        }
    }

    #[test]
    fn yuz_dakikaya_yirmi_bes_dakika_mola() {
        let mut focus = Focus::start(whole(100));
        assert_eq!(focus.tick(min(99), NOW), None);
        assert_eq!(focus.tick(min(1), NOW), Some(Event::TimeUp));
        focus.confirm_done(NOW);
        assert_eq!(break_len(&focus), min(25));
        assert!(focus.task_done());
    }

    #[test]
    fn altmis_dakika_turlara_bolunur() {
        let lengths = |focus: &Focus| -> Vec<u64> {
            let track = focus.track(NOW);
            track.iter().map(|s| s.length.as_secs() / 60).collect()
        };
        let mut focus = Focus::start(pomodoro(Some(60)));
        assert_eq!(lengths(&focus), [25, 5, 25, 5, 10]);
        for expected in [25, 25] {
            assert_eq!(focus.planned(), min(expected));
            assert_eq!(focus.tick(min(expected), NOW), Some(Event::RoundOver));
            focus.skip_break();
            focus.resume();
            assert_eq!(lengths(&focus), [25, 5, 25, 5, 10], "döküm değişmez");
        }
        assert_eq!(focus.planned(), min(10));
        assert_eq!(focus.tick(min(10), NOW), Some(Event::TimeUp));
    }

    #[test]
    fn suresiz_is_tur_tur_gider() {
        let mut focus = Focus::start(pomodoro(None));
        for _ in 0..5 {
            assert_eq!(focus.tick(min(25), NOW), Some(Event::RoundOver));
            focus.skip_break();
            focus.resume();
        }
        focus.tick(min(3), NOW);
        focus.stop();
        focus.confirm_done(NOW);
        assert_eq!(break_len(&focus), min(5));
    }

    #[test]
    fn bitmeyen_ise_ek_sure_eklenir() {
        let mut focus = Focus::start(whole(40));
        focus.tick(min(40), NOW);
        assert!(!focus.not_done(Duration::ZERO, NOW), "ek süre zorunlu");
        assert!(focus.not_done(min(20), NOW));
        assert_eq!(break_len(&focus), min(10));
        assert_eq!(focus.tick(Duration::ZERO, at(10)), Some(Event::BreakOver));
        assert_eq!(focus.phase(), Phase::Ready);
        focus.resume();
        assert_eq!(focus.time_left(at(10)), min(20));
    }

    #[test]
    fn erken_bitirilen_turun_kalani_saklanir() {
        let mut focus = Focus::start(whole(40));
        focus.tick(min(10), NOW);
        focus.stop();
        assert!(focus.not_done(Duration::ZERO, NOW));
        focus.skip_break();
        assert_eq!(focus.planned(), min(30));
    }

    #[test]
    fn calisma_yoksa_mola_da_yok() {
        // Süresi dolmuş ama kapanmamış iş, doğrudan soruyla açılır.
        let mut focus = Focus::start(whole(0));
        assert_eq!(focus.phase(), Phase::AskDone);
        assert!(focus.not_done(min(15), NOW));
        assert_eq!(focus.phase(), Phase::Ready);
        assert_eq!(focus.planned(), min(15));
    }

    #[test]
    fn duraklatinca_sure_ilerlemez() {
        let mut focus = Focus::start(whole(40));
        focus.tick(min(5), NOW);
        focus.pause();
        assert_eq!(focus.tick(min(30), NOW), None);
        assert_eq!(focus.elapsed(), min(5));
        focus.resume();
        focus.tick(min(1), NOW);
        assert_eq!(focus.elapsed(), min(6));
    }

    #[test]
    fn mola_uykuda_da_biter() {
        let mut focus = Focus::start(pomodoro(Some(60)));
        focus.tick(min(25), NOW);
        // Kapak kapalı: uyanık geçen süre sıfır, gerçek saat ilerlemiş.
        assert_eq!(focus.tick(Duration::ZERO, at(6)), Some(Event::BreakOver));
    }

    #[test]
    fn molada_isaretlenen_is_molayla_kapanir() {
        let mut focus = Focus::start(pomodoro(Some(60)));
        focus.tick(min(25), NOW);
        focus.mark_done(true);
        assert_eq!(focus.tick(Duration::ZERO, at(5)), Some(Event::BreakOver));
        assert_eq!(focus.phase(), Phase::Idle);
    }

    #[test]
    fn mola_suresi_degistirilir() {
        let mut focus = Focus::start(pomodoro(Some(60)));
        focus.tick(min(25), NOW);
        focus.change_break(5, at(1));
        assert_eq!(break_len(&focus), min(10));
        assert_eq!(focus.time_left(at(1)), min(9));
        focus.change_break(-30, at(1));
        assert_eq!(focus.time_left(at(1)), min(1));
    }

    #[test]
    fn kapanan_program_duraklatilmis_doner() {
        let mut focus = Focus::restore(whole(40), min(40), min(12));
        assert_eq!(focus.phase(), Phase::Paused);
        assert_eq!(focus.time_left(NOW), min(28));
        focus.resume();
        assert_eq!(focus.tick(min(28), NOW), Some(Event::TimeUp));
    }
}
