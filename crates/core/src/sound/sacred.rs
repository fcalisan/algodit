//! Karanlık, kilise havasında dört parça. Hızları ve süreleri çalışmalardan
//! alınmıştır; parçanın ne için yazıldığı niyettir, ölçülmüş etki değildir.

use super::{
    Clip,
    church::{A, Church, FLUTE, O, PRINCIPAL, Span, U, blend},
};

/// Sakinlik için. Koro nefes gibi 10 saniyede bir kabarıp çekilir; kalp ve
/// tansiyon ritmi bu hıza uyar (Bernardi ve ark., Circulation 2009). Kabarma
/// yumuşaktır, çünkü sert yükseliş aynı çalışmada tansiyonu artırdı.
pub fn cathedral() -> Clip {
    const BREATH: f32 = 10.;
    /// Re, eski kilise dizisinde. En alttaki sesi org da çalar.
    const CHORDS: [[u8; 4]; 18] = [
        [38, 45, 53, 57],
        [38, 45, 52, 57],
        [34, 46, 53, 57],
        [36, 43, 52, 55],
        [43, 50, 55, 58],
        [33, 45, 50, 53],
        [33, 45, 52, 60],
        [38, 50, 53, 57],
        [41, 48, 53, 57],
        [40, 48, 55, 60],
        [43, 50, 57, 58],
        [33, 45, 50, 52],
        [33, 45, 52, 57],
        [34, 41, 53, 62],
        [34, 43, 50, 58],
        [38, 45, 50, 53],
        [39, 46, 51, 55],
        [38, 45, 50, 57],
    ];
    let mut church = Church::new(CHORDS.len() * BREATH as usize, 91);
    for (index, chord) in CHORDS.iter().enumerate() {
        let start = index as f32 * BREATH;
        let breath = Span {
            start,
            length: 14.,
            rise: 4.5,
            fall: 9.,
        };
        let vowel = if index % 3 == 2 { &O } else { &U };
        for (voice, note) in chord.iter().enumerate() {
            church.sing(*note, vowel, breath, [0.2, 0.17, 0.15, 0.13][voice]);
        }
        let held = Span {
            rise: 2.,
            fall: 3.,
            ..breath
        };
        church.pipe(chord[0], PRINCIPAL, held, 0.1);
        if index % 6 == 0 {
            church.bell(50, start + 5., 0.025);
        }
    }
    church.finish(0.62, 3_600., 0.)
}

/// Açık, dingin bir zihin için. Pes sesler uzayan bir temel üstünde tek ezgi söyler.
/// Dizi ve hız, sessizliğe göre teta ve alfayı artıran seslerinkidir (Frontiers
/// in Psychology 2024, 1369485).
pub fn monastery() -> Clip {
    /// Saniyede 0,2 nota.
    const STEP: f32 = 5.;
    const CHANT: [u8; 36] = [
        48, 51, 53, 55, 53, 51, 53, 48, 55, 58, 60, 58, 55, 53, 55, 51, 53, 55, 58, 55, 53, 51, 53,
        51, 48, 51, 55, 58, 60, 58, 55, 53, 51, 53, 51, 48,
    ];
    let mut church = Church::new(CHANT.len() * STEP as usize, 92);
    for (index, note) in CHANT.iter().enumerate() {
        let start = index as f32 * STEP;
        let sung = Span {
            start,
            length: 6.2,
            rise: 1.1,
            fall: 2.6,
        };
        church.sing(*note, if index % 4 < 2 { &O } else { &A }, sung, 0.17);
        church.glass(note + 12, start + 0.2, 0.05);
        // Temel ses iki notada bir nefes alır.
        if index % 2 == 0 {
            let breath = Span {
                start,
                length: 13.,
                rise: 4.,
                fall: 6.,
            };
            church.sing(36, &U, breath, 0.16);
            church.sing(43, &U, breath, 0.12);
            church.pipe(36, FLUTE, breath, 0.05);
        }
    }
    church.finish(0.6, 3_800., 0.)
}

/// Derin odak için. Ezgi dikkati çeker, bu yüzden yoktur; akorlar 16 saniyede bir
/// değişir. Odağa yardım etmesi beklenen, orta bandın 16 Hz'lik kısılmasıdır.
/// `flutter` bu kısılmanın derinliğidir.
pub fn organ(flutter: f32) -> Clip {
    const HOLD: f32 = 16.;
    const CHORDS: [[u8; 3]; 12] = [
        [48, 51, 55],
        [48, 51, 56],
        [48, 53, 56],
        [49, 53, 56],
        [48, 51, 55],
        [46, 53, 58],
        [46, 51, 55],
        [48, 55, 56],
        [48, 53, 60],
        [49, 56, 61],
        [50, 55, 58],
        [48, 50, 55],
    ];
    let mut church = Church::new(CHORDS.len() * HOLD as usize, 93);
    for (index, chord) in CHORDS.iter().enumerate() {
        let span = Span {
            start: index as f32 * HOLD,
            length: HOLD + 4.,
            rise: 4.,
            fall: 4.,
        };
        church.pipe(36, PRINCIPAL, span, 0.11);
        church.pipe(43, FLUTE, span, 0.07);
        for note in chord {
            church.pipe(*note, PRINCIPAL, span, 0.075);
            church.sing(*note, &U, span, 0.05);
        }
    }
    church.finish(0.5, 3_200., flutter)
}

/// Motivasyon için. Dakikada 120 vuruşla yürüyen org, davul ve yükselen koro. 16 Hz'i
/// sınayan müzik de bu hızdaydı; saniyede 16, vuruşun tam sekizde biridir.
pub fn rise() -> Clip {
    const BEAT: f32 = 0.5;
    /// Bir akor iki ölçü sürer.
    const HOLD: f32 = 8. * BEAT;
    const FLUTTER: f32 = 0.35;
    /// Bas ve üç ses.
    const LOOP: [[u8; 4]; 8] = [
        [38, 50, 53, 57],
        [34, 50, 53, 58],
        [41, 48, 53, 57],
        [36, 48, 52, 55],
        [38, 50, 53, 57],
        [43, 50, 55, 58],
        [34, 50, 53, 58],
        [36, 48, 55, 60],
    ];
    /// Bölümlerin gücü; sonu başına iner.
    const FORCE: [f32; 6] = [0.5, 0.6, 0.7, 0.85, 1., 0.7];
    let mut church = Church::new((FORCE.len() * LOOP.len()) * HOLD as usize, 94);
    for index in 0..FORCE.len() * LOOP.len() {
        let (force, chord) = (FORCE[index / LOOP.len()], LOOP[index % LOOP.len()]);
        let start = index as f32 * HOLD;
        let beat = |beat: f32, length: f32| Span {
            start: start + beat * BEAT,
            length,
            rise: 0.02,
            fall: 0.75 * length,
        };
        for eighth in 0..16 {
            let note = chord[[1, 3, 2, 3, 1, 3, 2, 3][eighth % 8]];
            // Yarısından sonra sekizlisi de katılır.
            let note = if eighth % 8 == 4 { note + 12 } else { note };
            let level = if eighth % 4 == 0 { 0.1 } else { 0.07 };
            let span = beat(eighth as f32 / 2., 0.42);
            church.pipe(note, PRINCIPAL, span, level * (0.6 + 0.4 * force));
        }
        for quarter in 0..8 {
            church.pipe(chord[0], PRINCIPAL, beat(quarter as f32, 0.48), 0.1 * force);
        }
        for (at, level) in [(0., 0.34), (3., 0.18), (4., 0.26), (6.5, 0.16), (7., 0.2)] {
            church.drum(start + at * BEAT, level * force * force);
        }
        let swell = Span {
            start,
            length: HOLD + 1.5,
            rise: 1.5,
            fall: 2.,
        };
        for note in chord {
            // Güçlendikçe ağız açılır.
            church.sing(note, &blend(&O, &A, force * force), swell, 0.13 * force);
        }
        if index % LOOP.len() == 0 {
            church.bell(50, start, 0.05 * force);
        }
    }
    church.finish(0.42, 5_200., FLUTTER)
}
