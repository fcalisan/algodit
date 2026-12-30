//! Yağmur ve kahverengi gürültü.

use std::f32::consts::TAU;

use super::{
    Clip,
    dsp::{Filter, Random, add, looped, white},
};

const SECS: u32 = 90;

/// Derin, tekdüze uğultu.
pub fn brown() -> Clip {
    const RATE: u32 = 22_050;
    let length = (SECS * RATE) as usize;
    let sides = [11, 12].map(|seed| {
        let mut random = Random::new(seed);
        let mut line = white(length, &mut random);
        let mut sum = 0.;
        // Sızıntılı toplama: her sekizlide 6 dB azalan gürültü.
        looped(&mut line, |white| {
            sum = 0.995 * sum + 0.05 * white;
            sum
        });
        // Hoparlörün çalamadığı en alt sesler yalnızca tepe yapar.
        let mut rumble = Filter::high_pass(35., RATE);
        let mut soft = Filter::low_pass(900., RATE);
        looped(&mut line, |sample| soft.next(rumble.next(sample)));
        line
    });
    Clip { rate: RATE, sides }
}

/// Cama vuran damlalarla sürekli yağmur.
pub fn rain() -> Clip {
    const RATE: u32 = 44_100;
    /// Saniyedeki ince ve iri damla sayısı.
    const FINE: u32 = 140;
    const LARGE: u32 = 5;
    let length = (SECS * RATE) as usize;
    let mut sides = [21, 22].map(|seed| {
        let mut random = Random::new(seed);
        let mut line = white(length, &mut random);
        let mut floor = Filter::high_pass(500., RATE);
        let mut air = Filter::low_pass(6_500., RATE);
        let mut soft = Filter::low_pass(9_000., RATE);
        looped(&mut line, |white| {
            soft.next(air.next(floor.next(white))) * 0.13
        });
        // Uzaktaki yağmurun alçak uğultusu.
        let mut low = white(length, &mut random);
        let (mut deep, mut cut) = (Filter::low_pass(320., RATE), Filter::high_pass(60., RATE));
        looped(&mut low, |white| cut.next(deep.next(white)) * 0.5);
        // Şiddeti döngü boyunca ağır ağır değişir.
        for (at, (sample, low)) in line.iter_mut().zip(low).enumerate() {
            let turn = TAU * at as f32 / length as f32;
            let swell = 1. + 0.10 * (3. * turn).sin() + 0.06 * (7. * turn + 1.).sin();
            *sample = (*sample + low) * swell;
        }
        line
    });

    let mut random = Random::new(23);
    for drop in 0..(FINE + LARGE) * SECS {
        let is_large = drop < LARGE * SECS;
        let start = random.pick(length);
        let (pitch, decay, level) = match is_large {
            true => (
                random.between(550., 1_300.),
                random.between(0.008, 0.02),
                random.between(0.05, 0.22),
            ),
            // Çoğu uzakta ve sessizdir.
            false => (
                random.between(1_800., 5_500.),
                random.between(0.001, 0.004),
                0.34 * random.unit().powi(3) + 0.015,
            ),
        };
        let side = random.unit();
        for (line, level) in sides
            .iter_mut()
            .zip([level * (1. - side).sqrt(), level * side.sqrt()])
        {
            let count = (decay * 7. * RATE as f32) as usize;
            add(
                line,
                start,
                (0..count).map(|at| {
                    let time = at as f32 / RATE as f32;
                    let attack = (time / 0.0006).min(1.);
                    level * attack * (-time / decay).exp() * (TAU * pitch * time).sin()
                }),
            );
        }
    }
    Clip { rate: RATE, sides }
}
