//! Lofi: yumuşak elektrikli piyano, bas, ağır davul ve plak çıtırtısı. İki
//! parça aynı çalgılarla çalınır.

use std::f32::consts::TAU;

use super::{
    Clip,
    dsp::{Filter, Random, Reverb, add, looped, pitch},
};

const RATE: u32 = 22_050;
const BEATS: usize = 4;
/// İkinci sekizliğin vuruş içindeki yeri; 0,5 düz çalar.
const SWING: f32 = 0.58;

/// Bas notası ve akor, MIDI numarasıyla.
type Chord = (u8, [u8; 4]);

const F_MAJ9: Chord = (41, [57, 60, 64, 67]);
const E_MIN7: Chord = (40, [55, 59, 62, 64]);
const D_MIN9: Chord = (38, [53, 57, 60, 64]);
const C_MAJ9: Chord = (36, [52, 55, 59, 62]);
const A_MIN9: Chord = (33, [55, 59, 60, 64]);
const G_SUS: Chord = (43, [53, 57, 60, 64]);

const VERSE: [Chord; 4] = [F_MAJ9, E_MIN7, D_MIN9, C_MAJ9];
const BRIDGE: [Chord; 4] = [A_MIN9, E_MIN7, F_MAJ9, G_SUS];

/// Do majör beş ses; ezgi bunların dışına çıkmaz.
const SCALE: [u8; 9] = [67, 69, 72, 74, 76, 79, 81, 84, 86];

/// Sekiz ölçülük bölüm.
#[derive(Clone, Copy)]
struct Section {
    chords: [Chord; 4],
    has_drums: bool,
    has_melody: bool,
}

const fn section(chords: [Chord; 4], has_drums: bool, has_melody: bool) -> Section {
    Section {
        chords,
        has_drums,
        has_melody,
    }
}

/// Bir parçayı ötekinden ayıran her şey.
pub struct Style {
    seed: u64,
    beats_per_minute: f32,
    /// Yarım ses olarak kaydırma.
    shift: i8,
    /// Bandın geçirdiği en ince ses.
    cutoff: f32,
    /// Trampet ölçüde iki yerine bir kez vurur.
    is_heavy: bool,
    sections: [Section; 8],
}

pub const LOFI: Style = Style {
    seed: 31,
    beats_per_minute: 72.,
    shift: 0,
    cutoff: 4_800.,
    is_heavy: false,
    sections: SECTIONS,
};

/// Daha yavaş, daha koyu.
pub const SLOW: Style = Style {
    seed: 37,
    beats_per_minute: 62.,
    shift: -3,
    cutoff: 3_400.,
    is_heavy: true,
    sections: SLOW_SECTIONS,
};

const SECTIONS: [Section; 8] = [
    section(VERSE, true, false),
    section(VERSE, true, true),
    section(BRIDGE, true, false),
    section(VERSE, true, true),
    section(VERSE, false, false),
    section(BRIDGE, true, true),
    section(VERSE, true, true),
    section(BRIDGE, false, true),
];
const BARS: usize = 8;

const SLOW_VERSE: [Chord; 4] = [D_MIN9, G_SUS, C_MAJ9, A_MIN9];
const SLOW_BRIDGE: [Chord; 4] = [F_MAJ9, E_MIN7, A_MIN9, A_MIN9];
const SLOW_SECTIONS: [Section; 8] = [
    section(SLOW_VERSE, false, false),
    section(SLOW_VERSE, true, true),
    section(SLOW_VERSE, true, false),
    section(SLOW_BRIDGE, true, true),
    section(SLOW_BRIDGE, false, true),
    section(SLOW_VERSE, true, false),
    section(SLOW_VERSE, true, true),
    section(SLOW_BRIDGE, true, false),
];

struct Song {
    style: Style,
    keys: [Vec<f32>; 2],
    bass: Vec<f32>,
    drums: Vec<f32>,
    random: Random,
}

pub fn render(style: Style) -> Clip {
    let bars = style.sections.len() * BARS;
    let length = style.place(bars as f32 * BEATS as f32);
    let line = || vec![0.; length];
    let mut song = Song {
        keys: [line(), line()],
        bass: line(),
        drums: line(),
        random: Random::new(style.seed),
        style,
    };
    for index in 0..song.style.sections.len() {
        song.play(index);
    }
    song.mix(length)
}

impl Style {
    /// Vuruşun döngüdeki yeri.
    fn place(&self, beat: f32) -> usize {
        (beat * 60. / self.beats_per_minute * RATE as f32) as usize
    }

    fn pitch(&self, note: u8) -> f32 {
        pitch(note.saturating_add_signed(self.shift))
    }
}

fn seconds(count: f32) -> impl Iterator<Item = f32> {
    super::dsp::seconds(count, RATE)
}

impl Song {
    fn play(&mut self, index: usize) {
        let Section {
            chords,
            has_drums,
            has_melody,
        } = self.style.sections[index];
        let first_bar = index * BARS;
        let motif = has_melody.then(|| self.motif());
        for bar in 0..BARS {
            let start = ((first_bar + bar) * BEATS) as f32;
            let chord = chords[bar % 4];
            self.chord(chord.1, start);
            self.bass_line(chord.0, start);
            if has_drums {
                self.beat(start, bar);
            }
            // Ezgi iki ölçü konuşur, iki ölçü susar.
            if let Some(motif) = &motif
                && bar % 4 < 2
            {
                self.melody(motif, start, bar);
            }
        }
    }

    fn chord(&mut self, notes: [u8; 4], start: f32) {
        self.strum(notes, start, 0.30, 2.6);
        // İkinci dokunuşun yeri ölçüden ölçüye değişir.
        let again = [1. + SWING, 2., 2. + SWING][self.random.pick(3)];
        self.strum(notes, start + again, 0.17, 1.6);
    }

    fn strum(&mut self, notes: [u8; 4], beat: f32, level: f32, length: f32) {
        for (index, note) in notes.into_iter().enumerate() {
            let late = 0.018 * index as f32 + self.random.between(0., 0.012);
            let level = level * self.random.between(0.8, 1.);
            let side = 0.35 + 0.1 * index as f32;
            self.key(note, beat + late, level, length, side);
        }
    }

    /// Elektrikli piyanonun tek tuşu. `side` 0 iken sol, 1 iken sağdadır.
    fn key(&mut self, note: u8, beat: f32, level: f32, length: f32, side: f32) {
        let step = TAU * self.style.pitch(note);
        // İnce sesler daha çabuk söner.
        let fade = 1.5 * (60. / f32::from(note)).powi(2);
        let samples: Vec<f32> = seconds(length + 0.4)
            .map(|time| {
                let attack = (time / 0.006).min(1.);
                let release = ((length + 0.4 - time) / 0.4).clamp(0., 1.);
                let bright = 0.9 * level.sqrt() * (-time / 0.5).exp();
                let body = (step * time + bright * (step * time).sin()).sin();
                let tine = 0.05 * (-time / 0.09).exp() * (step * 5.99 * time).sin();
                level * attack * release * (-time / fade).exp() * (body + tine)
            })
            .collect();
        let start = self.style.place(beat);
        let gains = [(1. - side).sqrt(), side.sqrt()];
        for (line, gain) in self.keys.iter_mut().zip(gains) {
            add(line, start, samples.iter().map(|sample| sample * gain));
        }
    }

    fn bass_line(&mut self, root: u8, start: f32) {
        self.bass_note(root, start, 1.7);
        // Beşlisi ya da sekizlisi, bir sonraki ölçüye bağlar.
        let next = root + if self.random.chance(0.5) { 7 } else { 12 };
        self.bass_note(root, start + 2. + SWING, 0.6);
        if self.random.chance(0.4) {
            self.bass_note(next, start + 3. + SWING, 0.3);
        }
    }

    fn bass_note(&mut self, note: u8, beat: f32, length: f32) {
        let step = TAU * self.style.pitch(note);
        let samples = seconds(length + 0.1).map(|time| {
            let attack = (time / 0.012).min(1.);
            let release = ((length + 0.1 - time) / 0.1).clamp(0., 1.);
            // Küçük hoparlörde de duyulsun diye bir üst sekizlisi eklenir.
            let wave = (step * time).sin() + 0.35 * (2. * step * time).sin();
            0.17 * attack * release * (-time / 1.1).exp() * wave
        });
        add(&mut self.bass, self.style.place(beat), samples);
    }

    fn beat(&mut self, start: f32, bar: usize) {
        self.kick(start, 0.75);
        let second = if bar % 2 == 0 { 2. + SWING } else { 1. + SWING };
        self.kick(start + second, 0.5);
        let beats: &[f32] = if self.style.is_heavy {
            &[2.]
        } else {
            &[1., 3.]
        };
        for beat in beats {
            // Geride kalan trampet ağırlık verir.
            self.snare(start + beat + 0.025, 0.30);
        }
        for half in 0..BEATS * 2 {
            let (beat, is_off) = ((half / 2) as f32, half % 2 == 1);
            if is_off && self.random.chance(0.12) {
                continue;
            }
            let level = if is_off { 0.05 } else { 0.085 };
            let level = level * self.random.between(0.7, 1.);
            let late = self.random.between(0., 0.015);
            self.hat(start + beat + if is_off { SWING } else { 0. } + late, level);
        }
    }

    fn kick(&mut self, beat: f32, level: f32) {
        let samples = seconds(0.35).map(|time| {
            // Perdesi 120 Hz'den 48 Hz'e düşer.
            let turns = 48. * time + 72. * 0.035 * (1. - (-time / 0.035).exp());
            let attack = (time / 0.002).min(1.);
            level * attack * (-time / 0.12).exp() * (TAU * turns).sin()
        });
        add(&mut self.drums, self.style.place(beat), samples);
    }

    fn snare(&mut self, beat: f32, level: f32) {
        let mut noise = Filter::low_pass(3_200., RATE);
        let mut body = Filter::high_pass(350., RATE);
        let random = &mut self.random;
        let samples = seconds(0.25).map(|time| {
            let attack = (time / 0.002).min(1.);
            let hiss = body.next(noise.next(random.noise())) * (-time / 0.07).exp();
            let skin = 0.5 * (TAU * 185. * time).sin() * (-time / 0.045).exp();
            level * attack * (hiss + skin)
        });
        add(&mut self.drums, self.style.place(beat), samples);
    }

    fn hat(&mut self, beat: f32, level: f32) {
        let mut thin = Filter::high_pass(5_000., RATE);
        let random = &mut self.random;
        let samples =
            seconds(0.08).map(|time| level * thin.next(random.noise()) * (-time / 0.018).exp());
        add(&mut self.drums, self.style.place(beat), samples);
    }

    /// İki ölçülük kısa ezgi: vuruş ve dizideki yer. Komşu seslerle ilerler.
    fn motif(&mut self) -> Vec<(f32, usize)> {
        let mut at = 2 + self.random.pick(4);
        let mut motif = Vec::new();
        for beat in 0..BEATS * 2 {
            // Son vuruşlar boştur, ezgi nefes alır.
            if beat >= 6 || !self.random.chance(0.6) {
                continue;
            }
            let half = if self.random.chance(0.4) { SWING } else { 0. };
            motif.push((beat as f32 + half, at));
            let step = [-2, -1, -1, 1, 1, 2][self.random.pick(6)];
            at = at.saturating_add_signed(step).min(SCALE.len() - 1);
        }
        motif
    }

    fn melody(&mut self, motif: &[(f32, usize)], start: f32, bar: usize) {
        let from = (bar % 2 * BEATS) as f32;
        let is_repeat = bar >= 4;
        for &(beat, at) in motif {
            let beat = beat - from;
            if !(0. ..BEATS as f32).contains(&beat) {
                continue;
            }
            // Yinelenirken arada bir ses değişir.
            let at = match is_repeat && self.random.chance(0.3) {
                true => at.saturating_sub(1),
                false => at,
            };
            let level = self.random.between(0.13, 0.18);
            let late = self.random.between(0., 0.03);
            self.key(SCALE[at], start + beat + late, level, 1.3, 0.62);
        }
    }

    fn mix(mut self, length: usize) -> Clip {
        let bars = (self.style.sections.len() * BARS) as f32;
        let mut sides = [0, 1].map(|side| {
            let mut line = std::mem::take(&mut self.keys[side]);
            // Tuşların sesi iki kulak arasında ağır ağır gezinir.
            for (at, sample) in line.iter_mut().enumerate() {
                let turn = TAU * bars * at as f32 / length as f32;
                let sway = if side == 0 { turn.sin() } else { -turn.sin() };
                *sample *= 1. + 0.12 * sway;
            }
            let mut dark = Filter::low_pass(2_600., RATE);
            looped(&mut line, |sample| dark.next(sample));
            let mut room = Reverb::new(RATE, side as f32 * 0.9, 0.74);
            looped(&mut line, |sample| sample + 0.28 * room.next(sample));
            for (sample, (bass, drum)) in line.iter_mut().zip(self.bass.iter().zip(&self.drums)) {
                *sample += bass + drum;
            }
            line
        });
        self.crackle(&mut sides);
        for line in &mut sides {
            let mut tape = Filter::low_pass(self.style.cutoff, RATE);
            let mut rumble = Filter::high_pass(32., RATE);
            // Bant sıkıştırması tepeleri yuvarlar.
            looped(line, |sample| (0.7 * rumble.next(tape.next(sample))).tanh());
            *line = wobble(line);
        }
        Clip { rate: RATE, sides }
    }

    /// Plağın çıtırtısı ve hışırtısı.
    fn crackle(&mut self, sides: &mut [Vec<f32>; 2]) {
        let length = sides[0].len();
        let secs = length / RATE as usize;
        for _ in 0..secs * 9 {
            let (start, side) = (self.random.pick(length), self.random.pick(2));
            let level = 0.10 * self.random.unit().powi(4) + 0.008;
            let click = seconds(0.002).map(|time| level * (-time / 0.0004).exp());
            add(&mut sides[side], start, click);
        }
        for line in sides {
            for sample in line {
                *sample += 0.0035 * self.random.noise();
            }
        }
    }
}

/// Eski kasetin perde titremesi. Döngüde tam sayıda döner, başı sonuna uyar.
fn wobble(line: &[f32]) -> Vec<f32> {
    let length = line.len();
    let secs = length as f32 / RATE as f32;
    let (slow, fast) = ((0.45 * secs).round(), (5.5 * secs).round());
    (0..length)
        .map(|at| {
            let turn = TAU as f64 * at as f64 / length as f64;
            let slow = (turn * f64::from(slow)).sin() * 0.0009;
            let fast = (turn * f64::from(fast)).sin() * 0.00003;
            let back = (0.002 + slow + fast) * f64::from(RATE);
            let from = at as f64 + length as f64 - back;
            let (whole, part) = (from as usize, from.fract() as f32);
            line[whole % length] * (1. - part) + line[(whole + 1) % length] * part
        })
        .collect()
}
