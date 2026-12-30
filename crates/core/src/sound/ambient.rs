//! Ambient: ağır ağır birbirine karışan akorlar ve seyrek çanlar.

use std::f32::consts::TAU;

use super::{
    Clip,
    dsp::{Filter, Random, Reverb, looped, pitch, seconds, spread},
};

const RATE: u32 = 22_050;
/// Bir akorun süresi; öncekiyle ve sonrakiyle üst üste biner.
const HOLD: f32 = 12.;
const BLEND: f32 = 5.;

const CHORDS: [[u8; 5]; 16] = [
    [36, 55, 59, 62, 64],
    [33, 55, 60, 62, 64],
    [41, 52, 57, 60, 67],
    [43, 53, 57, 60, 62],
    [36, 52, 59, 62, 67],
    [40, 55, 59, 62, 66],
    [33, 52, 57, 60, 64],
    [38, 53, 57, 60, 64],
    [41, 57, 60, 64, 67],
    [36, 55, 59, 64, 67],
    [38, 53, 57, 64, 65],
    [43, 55, 57, 60, 62],
    [33, 55, 59, 60, 64],
    [41, 53, 57, 60, 64],
    [36, 55, 60, 62, 64],
    [43, 53, 57, 59, 62],
];
const BELLS: [u8; 6] = [72, 74, 76, 79, 81, 84];

pub fn render() -> Clip {
    let mut random = Random::new(81);
    let length = (CHORDS.len() as f32 * HOLD * RATE as f32) as usize;
    let mut sides = [vec![0.; length], vec![0.; length]];
    for (index, chord) in CHORDS.iter().enumerate() {
        let start = index as f32 * HOLD;
        for (voice, note) in chord.iter().enumerate() {
            let level = if voice == 0 { 0.12 } else { 0.075 };
            // Hafif kaymış iki ses birlikte dalgalanır.
            for (detune, side) in [(-0.0016, 0.2), (0.0017, 0.8)] {
                // Bas ortadadır ve kaymaz: alçak seste iki eş birbirini susturur.
                let (detune, side) = if voice == 0 {
                    (0., 0.5)
                } else {
                    (detune, side)
                };
                let step = TAU * pitch(*note) * (1. + detune * random.between(0.7, 1.2));
                let sway = random.between(0.05, 0.13);
                let tone = seconds(HOLD + BLEND, RATE).map(|time| {
                    let rise = (time / BLEND).min(1.);
                    let fall = ((HOLD + BLEND - time) / BLEND).min(1.);
                    let shape = (TAU / 4. * rise.min(fall)).sin();
                    let breath = 1. + 0.2 * (TAU * sway * time).sin();
                    let wave = (step * time).sin()
                        + 0.28 * (2. * step * time).sin()
                        + 0.10 * (3. * step * time).sin();
                    level * shape * breath * wave
                });
                spread(&mut sides, place(start), side, tone);
            }
        }
        // Çan her akorda çalmaz.
        for _ in 0..random.pick(3) {
            let note = BELLS[random.pick(BELLS.len())];
            let step = TAU * pitch(note);
            let level = random.between(0.025, 0.05);
            let at = start + random.between(2., HOLD);
            let side = random.between(0.2, 0.8);
            let tone = seconds(5., RATE).map(|time| {
                let attack = (time / 0.02).min(1.);
                let ring = (-time / 1.3).exp() * ((5. - time) / 0.5).min(1.);
                level * attack * ring * ((step * time).sin() + 0.2 * (step * 2.01 * time).sin())
            });
            spread(&mut sides, place(at), side, tone);
        }
    }
    for (line, shift) in sides.iter_mut().zip([0., 1.3]) {
        let mut dark = Filter::low_pass(1_700., RATE);
        let mut room = Reverb::new(RATE, shift, 0.9);
        looped(line, |sample| {
            let sample = dark.next(sample);
            0.7 * sample + 0.55 * room.next(sample)
        });
    }
    Clip { rate: RATE, sides }
}

fn place(secs: f32) -> usize {
    (secs * RATE as f32) as usize
}
