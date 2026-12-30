//! Kilise çalgıları: erkek korosu, org, çan, davul ve taş salonun yankısı.

use std::f32::consts::{LN_2, PI, TAU};

use super::{
    Clip,
    dsp::{Delay, Filter, Random, looped, pitch, seconds, spread},
};

const RATE: u32 = 22_050;

/// Ünlünün ağızdaki tınlamaları: titreşim, düzey ve genişlik. Değerler
/// Csound'un bas ses tablosundandır.
pub type Vowel = [(f32, f32, f32); 5];
pub const U: Vowel = [
    (350., 1., 40.),
    (600., 0.1, 80.),
    (2_400., 0.025, 100.),
    (2_675., 0.04, 120.),
    (2_950., 0.016, 120.),
];
pub const O: Vowel = [
    (400., 1., 40.),
    (750., 0.28, 80.),
    (2_400., 0.09, 100.),
    (2_600., 0.1, 120.),
    (2_900., 0.01, 120.),
];
pub const A: Vowel = [
    (600., 1., 60.),
    (1_040., 0.45, 70.),
    (2_250., 0.35, 110.),
    (2_450., 0.35, 120.),
    (2_750., 0.1, 130.),
];

/// İki ünlünün arası; `amount` 1 iken ikincisidir.
pub fn blend(from: &Vowel, to: &Vowel, amount: f32) -> Vowel {
    let mix = |from: f32, to: f32| from + (to - from) * amount;
    std::array::from_fn(|at| {
        let (from, to) = (from[at], to[at]);
        (mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2))
    })
}

/// Org borusunun üst sesleri.
pub type Stop = &'static [f32];
pub const FLUTE: Stop = &[1., 0.1, 0.22, 0.03, 0.07];
pub const PRINCIPAL: Stop = &[1., 0.6, 0.42, 0.26, 0.2, 0.13, 0.09, 0.06];

/// Notanın döngüdeki yeri ve biçimi, saniyeyle.
#[derive(Clone, Copy)]
pub struct Span {
    pub start: f32,
    pub length: f32,
    pub rise: f32,
    pub fall: f32,
}

impl Span {
    fn shape(self, time: f32) -> f32 {
        let rise = (time / self.rise).min(1.);
        let fall = ((self.length - time) / self.fall).clamp(0., 1.);
        (PI / 2. * rise.min(fall)).sin().powi(2)
    }
}

pub struct Church {
    sides: [Vec<f32>; 2],
    random: Random,
}

impl Church {
    pub fn new(secs: usize, seed: u64) -> Self {
        Self {
            sides: [(); 2].map(|()| vec![0.; secs * RATE as usize]),
            random: Random::new(seed),
        }
    }

    /// Koronun bir partisi. Her şarkıcının sesi, titremesi ve yeri ayrıdır.
    pub fn sing(&mut self, note: u8, vowel: &Vowel, span: Span, level: f32) {
        const SINGERS: usize = 5;
        for singer in 0..SINGERS {
            let random = &mut self.random;
            // Boğazın boyu tınlamaları kaydırır.
            let throat = random.between(0.95, 1.06);
            let hz = pitch(note) * cents(random.between(-8., 8.));
            let voice = Wave::new(hz, |_, hz| resonance(vowel, hz / throat));
            let (rate, depth) = (random.between(4.6, 5.7), random.between(6., 17.));
            let (drift, turn) = (random.between(0.07, 0.21), random.between(0., TAU));
            let late = random.between(0., 0.22);
            let side = 0.12 + 0.76 * (singer as f32 + random.unit()) / SINGERS as f32;
            let level = level / SINGERS as f32 * random.between(0.8, 1.2);
            let mut at = random.unit();
            let tone = seconds(span.length, RATE).map(|time| {
                // Titreme nota başladıktan sonra yerleşir.
                let sway = depth * (time / 1.2).min(1.) * (TAU * rate * time + turn).sin()
                    + 5. * (TAU * drift * time + turn).sin();
                // Küçük kaymada `cents` ile aynıdır, üssünü almak yavaştır.
                at = (at + hz * (1. + sway * LN_2 / 1_200.) / RATE as f32).fract();
                level * span.shape(time) * voice.at(at)
            });
            spread(&mut self.sides, place(span.start + late), side, tone);
        }
    }

    /// Org tuşu: hafif kaymış iki boru, iki yanda.
    pub fn pipe(&mut self, note: u8, stop: Stop, span: Span, level: f32) {
        // Alçak seste iki eş birbirini susturur, bas tek borudur.
        let pair: &[(f32, f32)] = if note < 45 {
            &[(0., 0.5)]
        } else {
            &[(-1.6, 0.25), (1.8, 0.75)]
        };
        for &(detune, side) in pair {
            let hz = pitch(note) * cents(detune);
            let pipe = Wave::new(hz, |harmonic, _| {
                stop.get(harmonic - 1).copied().unwrap_or(0.)
            });
            let level = level / (pair.len() as f32).sqrt();
            let mut at = self.random.unit();
            let tone = seconds(span.length, RATE).map(|time| {
                at = (at + hz / RATE as f32).fract();
                level * span.shape(time) * pipe.at(at)
            });
            spread(&mut self.sides, place(span.start), side, tone);
        }
    }

    /// Döküm çan: üst sesleri tam kat değildir, incesi önce söner.
    pub fn bell(&mut self, note: u8, start: f32, level: f32) {
        const PARTIALS: [(f32, f32, f32); 8] = [
            (0.5, 0.5, 7.),
            (1., 0.8, 5.),
            (1.2, 0.7, 3.6),
            (1.5, 0.3, 2.6),
            (2., 1., 2.8),
            (2.51, 0.3, 1.3),
            (3.01, 0.35, 1.),
            (4.1, 0.2, 0.6),
        ];
        const SECS: f32 = 16.;
        let hz = pitch(note);
        let tone = seconds(SECS, RATE).map(|time| {
            let strike = (time / 0.004).min(1.) * ((SECS - time) / 2.).min(1.);
            let ring = PARTIALS.iter().map(|&(ratio, level, decay)| {
                level * (-time / decay).exp() * (TAU * hz * ratio * time).sin()
            });
            level * strike * ring.sum::<f32>()
        });
        spread(&mut self.sides, place(start), 0.42, tone);
    }

    /// Temiz, tek tınılı ses.
    pub fn glass(&mut self, note: u8, start: f32, level: f32) {
        const SECS: f32 = 6.;
        let step = TAU * pitch(note);
        let side = self.random.between(0.3, 0.7);
        let tone = seconds(SECS, RATE).map(|time| {
            let attack = (time / 0.05).min(1.) * ((SECS - time) / 0.5).min(1.);
            level * attack * (-time / 1.8).exp() * (step * time).sin()
        });
        spread(&mut self.sides, place(start), side, tone);
    }

    /// Büyük deri davul. Üst sesi küçük hoparlörde de duyulur.
    pub fn drum(&mut self, start: f32, level: f32) {
        let mut skin = Filter::low_pass(700., RATE);
        let random = &mut self.random;
        let tone = seconds(1.2, RATE).map(|time| {
            let turns = 58. * time + 42. * 0.05 * (1. - (-time / 0.05).exp());
            let body = (TAU * turns).sin() + 0.45 * (2. * TAU * turns).sin();
            let slap = 0.9 * skin.next(random.noise()) * (-time / 0.03).exp();
            level * (time / 0.003).min(1.) * ((-time / 0.26).exp() * body + slap)
        });
        spread(&mut self.sides, place(start), 0.5, tone);
    }

    /// Salona yerleştirir. `flutter` orta bandın kısılma derinliğidir, 0 kapalıdır.
    pub fn finish(mut self, wet: f32, cutoff: f32, flutter: f32) -> Clip {
        let echo = Hall::new().fill(&self.sides);
        for (line, echo) in self.sides.iter_mut().zip(echo) {
            for (sample, echo) in line.iter_mut().zip(echo) {
                *sample = (1. - wet) * *sample + wet * echo;
            }
            let (mut dark, mut rumble) =
                (Filter::low_pass(cutoff, RATE), Filter::high_pass(38., RATE));
            looped(line, |sample| rumble.next(dark.next(sample)));
            // Yankıdan sonra gelir; önce gelse salon onu düzleştirirdi.
            if flutter > 0. {
                modulate(line, flutter);
            }
        }
        Clip {
            rate: RATE,
            sides: self.sides,
        }
    }
}

/// 200-1000 Hz arasını saniyede 16 kez kısıp açar. Odağı sınayan çalışmanın
/// hızı ve bandı budur (Woods ve ark., arXiv 1907.06909).
fn modulate(line: &mut [f32], depth: f32) {
    const PER_SEC: f64 = 16.;
    let mut band = line.to_vec();
    // İki yönde süzülür: faz kaymaz, bant sesten olduğu gibi çıkar.
    for _ in 0..2 {
        let (mut floor, mut top) = (
            Filter::high_pass(200., RATE),
            Filter::low_pass(1_000., RATE),
        );
        looped(&mut band, |sample| top.next(floor.next(sample)));
        band.reverse();
    }
    let length = line.len() as f64;
    // Döngüde tam sayıda döner; tepesi vuruşun üstündedir.
    let cycles = (length / f64::from(RATE) * PER_SEC).round();
    for (at, (sample, band)) in line.iter_mut().zip(band).enumerate() {
        let turn = std::f64::consts::TAU * cycles * at as f64 / length;
        *sample -= depth * (0.5 - 0.5 * turn.cos() as f32) * band;
    }
}

fn place(secs: f32) -> usize {
    (secs * RATE as f32) as usize
}

fn cents(cents: f32) -> f32 {
    (cents / 1_200.).exp2()
}

/// Ünlünün o titreşimi ne kadar geçirdiği.
fn resonance(vowel: &Vowel, hz: f32) -> f32 {
    let parts = vowel.iter().map(|&(center, level, width)| {
        let far = ((hz - center) / (0.9 * width)).powi(2);
        // Tınlamanın altı üstünden daha yavaş söner.
        level
            / if hz < center {
                (1. + far).sqrt()
            } else {
                1. + far
            }
    });
    parts.sum()
}

/// Bir sesin tek dalgası.
struct Wave(Vec<f32>);

impl Wave {
    const SIZE: usize = 1_024;

    /// `level` üst sesin sırasını ve titreşimini alır.
    fn new(hz: f32, level: impl Fn(usize, f32) -> f32) -> Self {
        let mut table = vec![0f32; Self::SIZE + 1];
        let count = (5_000. / hz) as usize;
        for harmonic in 1..=count {
            let level = level(harmonic, hz * harmonic as f32);
            if level < 0.000_5 {
                continue;
            }
            // Dağıtılmış fazlar tepeyi alçaltır.
            let phase = PI * (harmonic * harmonic) as f32 / count as f32;
            for (at, sample) in table.iter_mut().enumerate() {
                let turn = TAU * (harmonic * at % Self::SIZE) as f32 / Self::SIZE as f32;
                *sample += level * (turn + phase).sin();
            }
        }
        let power = table.iter().map(|sample| sample * sample).sum::<f32>();
        let scale = (Self::SIZE as f32 / power).sqrt();
        Self(table.iter().map(|sample| sample * scale).collect())
    }

    /// `turn` 0 ile 1 arasıdır.
    fn at(&self, turn: f32) -> f32 {
        let place = turn * Self::SIZE as f32;
        let (whole, part) = (place as usize % Self::SIZE, place.fract());
        self.0[whole] * (1. - part) + self.0[whole + 1] * part
    }
}

/// Taş salon: birbirini besleyen 16 gecikme. Alçak sesler uzun, ince sesler
/// kısa yankılanır.
struct Hall {
    blur: [Vec<Delay>; 2],
    lines: Vec<Delay>,
    /// Her gecikmenin kaybı ve inceyi yutan süzgecinin katsayısı.
    losses: Vec<(f32, f32)>,
    held: Vec<f32>,
}

impl Hall {
    const LINES: usize = 16;
    const DELAYS: [f32; Self::LINES] = [
        53.1, 59.9, 61.7, 67.3, 71.9, 73.3, 79.7, 83.9, 89.3, 97.1, 101.9, 103.7, 107.3, 113.9,
        127.1, 131.3,
    ];
    /// Yankının 60 dB sönme süresi: en alçak ve en ince ses.
    const LOW: f32 = 6.5;
    const HIGH: f32 = 0.9;

    fn new() -> Self {
        let delay = |ms: f32| Delay::new((ms * RATE as f32 / 1_000.) as usize);
        let losses = Self::DELAYS.map(|ms| {
            let fade = |secs: f32| 10f32.powf(-3. * ms / 1_000. / secs);
            let ratio = fade(Self::HIGH) / fade(Self::LOW);
            (fade(Self::LOW), (1. - ratio) / (1. + ratio))
        });
        Self {
            blur: [[23.1, 13.7, 7.9, 4.3], [24.7, 12.9, 8.3, 4.1]]
                .map(|side| side.map(delay).into()),
            lines: Self::DELAYS.map(delay).into(),
            losses: losses.into(),
            held: vec![0.; Self::LINES],
        }
    }

    /// Sesin yankısı. Döngünün sonuyla ısınır, başı sonun izleriyle başlar.
    fn fill(mut self, sides: &[Vec<f32>; 2]) -> [Vec<f32>; 2] {
        const WARM: usize = 15 * RATE as usize;
        let length = sides[0].len();
        for at in length.saturating_sub(WARM)..length {
            self.next([sides[0][at], sides[1][at]]);
        }
        let mut echo = [(); 2].map(|()| Vec::with_capacity(length));
        for at in 0..length {
            let next = self.next([sides[0][at], sides[1][at]]);
            echo[0].push(next[0]);
            echo[1].push(next[1]);
        }
        echo
    }

    fn next(&mut self, input: [f32; 2]) -> [f32; 2] {
        let mut input = input;
        for (sample, blur) in input.iter_mut().zip(&mut self.blur) {
            for delay in blur {
                *sample = delay.all_pass(*sample, 0.6);
            }
        }
        let mut output = [0.; 2];
        for (index, (held, line)) in self.held.iter_mut().zip(&self.lines).enumerate() {
            let (gain, soft) = self.losses[index];
            *held = (1. - soft) * gain * line.oldest() + soft * *held;
            let sign = if index % 4 < 2 { 0.35 } else { -0.35 };
            output[index % 2] += sign * *held;
        }
        // Her gecikme ötekilerin hepsini besler, toplam güç değişmez.
        let shared = 2. / Self::LINES as f32 * self.held.iter().sum::<f32>();
        for (index, (held, line)) in self.held.iter().zip(&mut self.lines).enumerate() {
            line.store(0.35 * input[index % 2] + held - shared);
        }
        output
    }
}
