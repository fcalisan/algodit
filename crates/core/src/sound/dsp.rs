//! Ses üretiminin ortak parçaları: rastgele sayı, süzgeç, yankı.

use std::f32::consts::TAU;

/// Tohumu sabit rastgele sayı (SplitMix64); ses her seferinde aynı çıkar.
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// 0 ile 1 arası.
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut bits = self.0;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((bits ^ (bits >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    /// -1 ile 1 arası.
    pub fn noise(&mut self) -> f32 {
        self.between(-1., 1.)
    }

    pub fn chance(&mut self, odds: f32) -> bool {
        self.unit() < odds
    }

    pub fn pick(&mut self, count: usize) -> usize {
        ((self.unit() * count as f32) as usize).min(count - 1)
    }
}

/// İkinci dereceden süzgeç.
#[derive(Clone)]
pub struct Filter {
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

impl Filter {
    pub fn low_pass(cutoff: f32, rate: u32) -> Self {
        let (cos, alpha) = Self::angle(cutoff, rate);
        let side = (1. - cos) / 2.;
        Self::new([side, 1. - cos, side], cos, alpha)
    }

    pub fn high_pass(cutoff: f32, rate: u32) -> Self {
        let (cos, alpha) = Self::angle(cutoff, rate);
        let side = (1. + cos) / 2.;
        Self::new([side, -1. - cos, side], cos, alpha)
    }

    fn angle(cutoff: f32, rate: u32) -> (f32, f32) {
        let (sin, cos) = (TAU * cutoff / rate as f32).sin_cos();
        // Tepesi olmayan, düz süzgeç (Q = 1/√2).
        (cos, sin / std::f32::consts::SQRT_2)
    }

    fn new(b: [f32; 3], cos: f32, alpha: f32) -> Self {
        let scale = 1. + alpha;
        Self {
            b: b.map(|b| b / scale),
            a: [-2. * cos / scale, (1. - alpha) / scale],
            x: [0.; 2],
            y: [0.; 2],
        }
    }

    pub fn next(&mut self, input: f32) -> f32 {
        let output = self.b[0] * input + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [input, self.x[0]];
        self.y = [output, self.y[0]];
        output
    }
}

/// Küçük bir odanın yankısı.
pub struct Reverb {
    combs: Vec<Delay>,
    spread: Vec<Delay>,
    tail: f32,
}

impl Reverb {
    /// `shift` iki kanalı birbirinden ayırır, `tail` 1'e yaklaştıkça yankı uzar.
    pub fn new(rate: u32, shift: f32, tail: f32) -> Self {
        let delay = |ms: f32| Delay::new(((ms + shift) * rate as f32 / 1000.) as usize);
        Self {
            combs: [29.7, 37.1, 41.1, 43.7].map(delay).into(),
            spread: [5., 1.7].map(delay).into(),
            tail,
        }
    }

    pub fn next(&mut self, input: f32) -> f32 {
        let tail = self.tail;
        let combs = self.combs.iter_mut();
        let mut wet = combs.map(|comb| comb.feed_back(input, tail)).sum::<f32>() / 4.;
        for delay in &mut self.spread {
            wet = delay.all_pass(wet, 0.7);
        }
        wet
    }
}

pub struct Delay {
    line: Vec<f32>,
    at: usize,
}

impl Delay {
    pub fn new(length: usize) -> Self {
        Self {
            line: vec![0.; length.max(1)],
            at: 0,
        }
    }

    /// Sıradaki çıkış: en eski örnek.
    pub fn oldest(&self) -> f32 {
        self.line[self.at]
    }

    fn feed_back(&mut self, input: f32, amount: f32) -> f32 {
        let output = self.line[self.at];
        self.store(input + output * amount);
        output
    }

    pub fn all_pass(&mut self, input: f32, amount: f32) -> f32 {
        let delayed = self.line[self.at];
        let output = delayed - amount * input;
        self.store(input + amount * output);
        output
    }

    pub fn store(&mut self, value: f32) {
        self.line[self.at] = value;
        self.at = (self.at + 1) % self.line.len();
    }
}

/// Döngüyü iki kez geçirir, ikincisini alır: süzgeç ve yankı başa sonun
/// izleriyle başlar, ek yeri duyulmaz.
pub fn looped(line: &mut [f32], mut step: impl FnMut(f32) -> f32) {
    for sample in line.iter() {
        step(*sample);
    }
    for sample in line.iter_mut() {
        *sample = step(*sample);
    }
}

/// Sesi döngüye ekler; sondan taşan başa yazılır.
pub fn add(line: &mut [f32], start: usize, samples: impl Iterator<Item = f32>) {
    let length = line.len();
    for (offset, sample) in samples.enumerate() {
        line[(start + offset) % length] += sample;
    }
}

/// Sesi iki kanala paylaştırır: `side` 0 iken sol, 1 iken sağdadır.
pub fn spread(
    sides: &mut [Vec<f32>; 2],
    start: usize,
    side: f32,
    samples: impl Iterator<Item = f32>,
) {
    let length = sides[0].len();
    let (left, right) = ((1. - side).sqrt(), side.sqrt());
    for (offset, sample) in samples.enumerate() {
        let at = (start + offset) % length;
        sides[0][at] += sample * left;
        sides[1][at] += sample * right;
    }
}

/// Beyaz gürültü. Her örneği öncekinden bağımsızdır, bu yüzden ek yeri yoktur.
pub fn white(length: usize, random: &mut Random) -> Vec<f32> {
    (0..length).map(|_| random.noise()).collect()
}

/// Verilen sürenin her örneğinin zamanı.
pub fn seconds(count: f32, rate: u32) -> impl Iterator<Item = f32> {
    (0..(count * rate as f32) as usize).map(move |at| at as f32 / rate as f32)
}

/// MIDI notasının saniyedeki titreşimi.
pub fn pitch(note: u8) -> f32 {
    440. * ((f32::from(note) - 69.) / 12.).exp2()
}
