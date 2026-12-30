//! Deniz, dere, şömine ve yaz gecesi.

use std::f32::consts::TAU;

use super::{
    Clip,
    dsp::{Filter, Random, add, looped, seconds, spread, white},
};

const RATE: u32 = 32_000;
const SECS: usize = 90;

fn silence(secs: usize) -> [Vec<f32>; 2] {
    [(); 2].map(|()| vec![0.; secs * RATE as usize])
}

/// Kıyıya vurup çekilen dalgalar.
pub fn waves() -> Clip {
    /// Dalgalar aynı sırayla döndüğü fark edilmesin diye döngü uzundur.
    const SECS: usize = 120;
    const WAVES: usize = 13;
    let mut random = Random::new(41);
    let mut swells = silence(SECS);
    for wave in 0..WAVES {
        let gap = SECS as f32 / WAVES as f32;
        let start = (wave as f32 + random.between(0., 0.45)) * gap;
        let (rise, fall) = (random.between(2.2, 3.6), random.between(1.6, 2.6));
        let level = random.between(0.55, 1.);
        // Dalga kıyıya boydan boya aynı anda varmaz.
        let lag = random.between(-0.5, 0.5);
        for (line, lag) in swells.iter_mut().zip([lag.max(0.), (-lag).max(0.)]) {
            let shape = seconds(rise + fall * 5., RATE).map(|time| match time < rise {
                true => level * (time / rise).powi(3),
                false => level * (-(time - rise) / fall).exp(),
            });
            add(line, ((start + lag) * RATE as f32) as usize, shape);
        }
    }
    let mut seed = 42;
    let sides = swells.map(|swell| {
        seed += 1;
        let mut random = Random::new(seed);
        let mut body = white(swell.len(), &mut random);
        let mut foam = white(swell.len(), &mut random);
        let (mut deep, mut floor) = (Filter::low_pass(420., RATE), Filter::high_pass(50., RATE));
        looped(&mut body, |sample| floor.next(deep.next(sample)));
        let (mut thin, mut soft) = (
            Filter::high_pass(700., RATE),
            Filter::low_pass(4_200., RATE),
        );
        looped(&mut foam, |sample| soft.next(thin.next(sample)));
        let parts = swell.iter().zip(body.iter().zip(&foam));
        parts
            .map(|(swell, (body, foam))| {
                body * (0.5 + 1.3 * swell) + foam * (0.02 + 0.55 * swell.powf(1.6))
            })
            .collect()
    });
    Clip { rate: RATE, sides }
}

/// Taşların arasından akan su: binlerce küçük kabarcık.
pub fn stream() -> Clip {
    const BUBBLES: usize = 110;
    let mut random = Random::new(51);
    let mut sides = silence(SECS);
    let length = sides[0].len();
    for _ in 0..BUBBLES * SECS {
        let start = random.pick(length);
        // Küçük kabarcık ince öter ve çabuk söner.
        let pitch = 420. * (2.6 * random.unit().powf(1.3)).exp2();
        let decay = random.between(9., 22.) / pitch;
        let rise = random.between(0.2, 2.2) / decay * 0.12;
        let level = 0.22 * random.unit().powi(3) + 0.01;
        let side = random.between(0.1, 0.9);
        let bubble = seconds(decay * 6., RATE).map(|time| {
            let attack = (time / 0.0015).min(1.);
            let turns = pitch * time * (1. + rise * time);
            level * attack * (-time / decay).exp() * (TAU * turns).sin()
        });
        spread(&mut sides, start, side, bubble);
    }
    for (line, seed) in sides.iter_mut().zip([52, 53]) {
        let mut flow = white(length, &mut Random::new(seed));
        let (mut thin, mut soft) = (
            Filter::high_pass(350., RATE),
            Filter::low_pass(1_900., RATE),
        );
        looped(&mut flow, |sample| soft.next(thin.next(sample)));
        for (at, (sample, flow)) in line.iter_mut().zip(flow).enumerate() {
            let turn = TAU * at as f32 / length as f32;
            *sample += 0.13 * flow * (1. + 0.15 * (5. * turn).sin() + 0.1 * (13. * turn).sin());
        }
    }
    Clip { rate: RATE, sides }
}

/// Odun ateşi: alçak uğultu, çıtırtı, arada bir patlayan köz.
pub fn fire() -> Clip {
    let mut random = Random::new(61);
    let mut sides = silence(SECS);
    let length = sides[0].len();
    for (line, seed) in sides.iter_mut().zip([62, 63]) {
        let mut source = Random::new(seed);
        let mut roar = white(length, &mut source);
        let (mut deep, mut floor) = (Filter::low_pass(170., RATE), Filter::high_pass(45., RATE));
        looped(&mut roar, |sample| floor.next(deep.next(sample)));
        // Alevin dalgalanması da bir gürültüdür, yalnızca çok ağır.
        let mut flicker = white(length, &mut source);
        let mut slow = Filter::low_pass(1.6, RATE);
        looped(&mut flicker, |sample| slow.next(sample));
        let peak = flicker
            .iter()
            .fold(0f32, |peak, sample| peak.max(sample.abs()));
        let mut hiss = white(length, &mut source);
        let (mut thin, mut soft) = (
            Filter::high_pass(1_200., RATE),
            Filter::low_pass(5_000., RATE),
        );
        looped(&mut hiss, |sample| soft.next(thin.next(sample)));
        for (sample, ((roar, hiss), flicker)) in
            line.iter_mut().zip(roar.iter().zip(&hiss).zip(&flicker))
        {
            *sample += (1.5 * roar + 0.012 * hiss) * (1. + 0.55 * flicker / peak);
        }
    }
    // Çıtırtılar tek tek değil, kümeyle gelir.
    for _ in 0..SECS * 3 {
        let start = random.pick(length);
        let count = 1 + random.pick(7);
        let side = random.between(0.25, 0.75);
        for _ in 0..count {
            let late = (random.between(0., 0.28) * RATE as f32) as usize;
            crack(&mut sides, start + late, side, &mut random);
        }
    }
    Clip { rate: RATE, sides }
}

fn crack(sides: &mut [Vec<f32>; 2], start: usize, side: f32, random: &mut Random) {
    let is_pop = random.chance(0.05);
    let (pitch, decay, level) = match is_pop {
        true => (
            random.between(350., 800.),
            0.012,
            random.between(0.15, 0.32),
        ),
        false => (
            random.between(1_300., 4_200.),
            random.between(0.0008, 0.004),
            0.42 * random.unit().powi(3) + 0.015,
        ),
    };
    let samples: Vec<f32> = seconds(decay * 7., RATE)
        .map(|time| {
            let attack = (time / 0.0003).min(1.);
            let tone = 0.6 * (TAU * pitch * time).sin() + 0.4 * random.noise();
            level * attack * (-time / decay).exp() * tone
        })
        .collect();
    spread(sides, start, side, samples.into_iter());
}

/// Uzaktaki cırcır böcekleri ve yaprakların arasında hafif rüzgâr.
pub fn night() -> Clip {
    const CRICKETS: usize = 7;
    let mut random = Random::new(71);
    let mut sides = silence(SECS);
    let length = sides[0].len();
    for cricket in 0..CRICKETS {
        let pitch = random.between(3_300., 4_500.);
        let pulses = 3 + random.pick(2);
        let gap = random.between(0.75, 1.5);
        let level = 0.09 / (1. + 0.55 * cricket as f32);
        let side = random.between(0.08, 0.92);
        let count = (SECS as f32 / gap) as usize;
        for chirp in 0..count {
            // Böcek arada bir susar.
            if random.chance(0.12) {
                continue;
            }
            let start = (chirp as f32 + random.between(0., 0.12)) / count as f32;
            for pulse in 0..pulses {
                let late = (pulse as f32 * 0.034 * RATE as f32) as usize;
                let level = level * (0.6 + 0.4 * pulse as f32 / pulses as f32);
                let tone = seconds(0.022, RATE).map(|time| {
                    let shape = (TAU / 2. * time / 0.022).sin().powi(2);
                    level * shape * (TAU * pitch * time).sin()
                });
                spread(
                    &mut sides,
                    (start * length as f32) as usize + late,
                    side,
                    tone,
                );
            }
        }
    }
    for (line, seed) in sides.iter_mut().zip([72, 73]) {
        let mut wind = white(length, &mut Random::new(seed));
        let (mut soft, mut floor) = (Filter::low_pass(650., RATE), Filter::high_pass(120., RATE));
        looped(&mut wind, |sample| floor.next(soft.next(sample)));
        for (at, (sample, wind)) in line.iter_mut().zip(wind).enumerate() {
            let turn = TAU * at as f32 / length as f32;
            let gust = 1. + 0.35 * (2. * turn).sin() + 0.2 * (5. * turn + 2.).sin();
            *sample += 0.28 * wind * gust;
        }
    }
    Clip { rate: RATE, sides }
}
