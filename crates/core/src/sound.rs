//! Odak sesleri: hangisi var, ne zaman çalar ve kodla nasıl üretilir.
//!
//! Üretilen ses başa dönerken ek yeri duyulmaz: bütün olaylar döngünün sonundan
//! başına taşar. Aynı ses her seferinde aynı üretilir.
//!
//! Bütün sesler aynı yüksekliktedir (-23 LUFS, `ffmpeg`'in `ebur128`
//! ölçümüyle); ses değiştirince düzeyi yeniden ayarlamak gerekmez.

mod ambient;
mod church;
mod dsp;
mod lofi;
mod nature;
mod noise;
mod sacred;

use crate::focus::Phase;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Rain,
    Waves,
    Stream,
    Fire,
    Night,
    Brown,
    Lofi,
    SlowLofi,
    Ambient,
    Classical,
    Cathedral,
    Monastery,
    Organ,
    /// Derin org, titreşimi daha belirgin.
    PulsingOrgan,
    Rise,
}

impl Sound {
    /// Listedeki sırayla: doğa, gürültü, müzik, kilise.
    pub const ALL: [Self; 15] = [
        Self::Rain,
        Self::Waves,
        Self::Stream,
        Self::Fire,
        Self::Night,
        Self::Brown,
        Self::Lofi,
        Self::SlowLofi,
        Self::Ambient,
        Self::Classical,
        Self::Cathedral,
        Self::Monastery,
        Self::Organ,
        Self::PulsingOrgan,
        Self::Rise,
    ];

    /// Ayarlarda durduğu ad.
    pub fn id(self) -> &'static str {
        match self {
            Self::Rain => "rain",
            Self::Waves => "waves",
            Self::Stream => "stream",
            Self::Fire => "fire",
            Self::Night => "night",
            Self::Brown => "brown",
            Self::Lofi => "lofi",
            Self::SlowLofi => "slow-lofi",
            Self::Ambient => "ambient",
            Self::Cathedral => "cathedral",
            Self::Monastery => "monastery",
            Self::Organ => "organ",
            Self::PulsingOrgan => "pulsing-organ",
            Self::Rise => "rise",
            Self::Classical => "classical",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sound| sound.id() == id)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Rain => "Yağmur",
            Self::Waves => "Deniz dalgaları",
            Self::Stream => "Dere",
            Self::Fire => "Şömine",
            Self::Night => "Yaz gecesi",
            Self::Brown => "Kahverengi gürültü",
            Self::Lofi => "Lofi",
            Self::SlowLofi => "Ağır lofi",
            Self::Ambient => "Ambient",
            Self::Cathedral => "Katedral",
            Self::Monastery => "Manastır",
            Self::Organ => "Derin org",
            Self::PulsingOrgan => "Derin org (titreşimli)",
            Self::Rise => "Yükseliş",
            Self::Classical => "Klasik",
        }
    }

    /// Kodla üretilen ses, WAV dosyası olarak. Klasik gömülü bir kayıttır.
    /// Birkaç saniye sürebilir, bu yüzden arka planda çağrılır.
    pub fn render(self) -> Option<Vec<u8>> {
        // Çarpan, sesi -23 LUFS'a getirir.
        let (clip, level) = match self {
            Self::Rain => (noise::rain(), 0.71),
            Self::Waves => (nature::waves(), 0.62),
            Self::Stream => (nature::stream(), 0.94),
            Self::Fire => (nature::fire(), 0.74),
            Self::Night => (nature::night(), 1.62),
            Self::Brown => (noise::brown(), 0.46),
            Self::Lofi => (lofi::render(lofi::LOFI), 0.47),
            Self::SlowLofi => (lofi::render(lofi::SLOW), 0.52),
            Self::Ambient => (ambient::render(), 0.44),
            Self::Cathedral => (sacred::cathedral(), 0.99),
            Self::Monastery => (sacred::monastery(), 1.23),
            Self::Organ => (sacred::organ(0.35), 0.88),
            Self::PulsingOrgan => (sacred::organ(0.7), 0.91),
            Self::Rise => (sacred::rise(), 1.02),
            Self::Classical => return None,
        };
        Some(clip.to_wav(level))
    }
}

/// Saklanan WAV baştan sona yazılmış mı? Yarım kalan dosya çalınmaz.
pub fn is_whole(wav: &[u8]) -> bool {
    let size = wav.get(40..44).and_then(|size| size.try_into().ok());
    wav.starts_with(b"RIFF")
        && size.is_some_and(|size| u32::from_le_bytes(size) as usize == wav.len() - 44)
}

/// Kaydırıcının yüzdesinden ses düzeyine. Kulak eşit adımları karesiyle duyar.
pub fn gain(percent: u32) -> f32 {
    (percent.min(100) as f32 / 100.).powi(2)
}

/// Ses yalnızca süre işlerken çalar.
pub fn plays_in(phase: Option<Phase>) -> bool {
    phase == Some(Phase::Focus)
}

/// Başa dönerek çalınan iki kanallı ses.
struct Clip {
    rate: u32,
    sides: [Vec<f32>; 2],
}

impl Clip {
    fn to_wav(&self, level: f32) -> Vec<u8> {
        const HEADER: u32 = 36;
        let [left, right] = &self.sides;
        let size = left.len() as u32 * 4;
        let mut wav = Vec::with_capacity(size as usize + 44);
        wav.extend(b"RIFF");
        wav.extend((HEADER + size).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        // PCM, iki kanal.
        wav.extend(1u16.to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(self.rate.to_le_bytes());
        wav.extend((self.rate * 4).to_le_bytes());
        wav.extend(4u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(size.to_le_bytes());
        for pair in left.iter().zip(right) {
            for sample in [pair.0, pair.1] {
                let sample = ((sample * level).clamp(-1., 1.) * f32::from(i16::MAX)) as i16;
                wav.extend(sample.to_le_bytes());
            }
        }
        wav
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::*;

    /// WAV'ın örnek hızı ve iki kanalı.
    fn read(sound: Sound) -> (u32, [Vec<f32>; 2]) {
        let wav = sound.render().unwrap();
        let size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(size, wav.len() - 44);
        let samples: Vec<f32> = wav[44..]
            .as_chunks()
            .0
            .iter()
            .map(|pair| f32::from(i16::from_le_bytes(*pair)) / 32_768.)
            .collect();
        let side = |side: usize| samples.iter().copied().skip(side).step_by(2).collect();
        let rate = u32::from_le_bytes(wav[24..28].try_into().unwrap());
        (rate, [side(0), side(1)])
    }

    fn check(sound: Sound) {
        let (rate, sides) = read(sound);
        for line in sides {
            let peak = line
                .iter()
                .fold(0f32, |peak, sample| peak.max(sample.abs()));
            assert!((0.05..0.98).contains(&peak), "{sound:?} tepe {peak}");
            let mean = line.iter().sum::<f32>() / line.len() as f32;
            assert!(mean.abs() < 0.002, "{sound:?} kayık {mean}");
            // Ek yerindeki adım, sesin içindeki en büyük adımı aşmaz.
            let steps = line.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            let largest = steps.fold(0f32, f32::max);
            let seam = (line[0] - line[line.len() - 1]).abs();
            assert!(seam <= largest, "{sound:?} ek yeri {seam} > {largest}");
            // Tekdüze ses dönerken kısılıp açılmaz.
            let part = rate as usize * 3;
            let power = |part: &[f32]| part.iter().map(|sample| sample * sample).sum::<f32>();
            let ratio = power(&line[..part]) / power(&line[line.len() - part..]);
            if matches!(sound, Sound::Rain | Sound::Stream | Sound::Brown) {
                assert!((0.7..1.4).contains(&ratio), "{sound:?} düzey {ratio}");
            }
        }
    }

    #[test]
    fn uretilen_sesler_ek_yeri_duyulmadan_doner() {
        std::thread::scope(|scope| {
            for sound in Sound::ALL {
                if sound != Sound::Classical {
                    scope.spawn(move || check(sound));
                }
            }
        });
    }

    #[test]
    fn yarim_kalan_dosya_calinmaz() {
        let line = vec![0.5; 100];
        let clip = Clip {
            rate: 22_050,
            sides: [line.clone(), line],
        };
        let wav = clip.to_wav(1.);
        assert!(is_whole(&wav));
        for length in [0, 10, 43, 44, wav.len() - 1] {
            assert!(!is_whole(&wav[..length]), "{length}");
        }
    }

    #[test]
    fn ses_yalnizca_sure_islerken_calar() {
        assert!(plays_in(Some(Phase::Focus)));
        let on_break = Phase::Break {
            planned: Duration::from_secs(300),
            ends_at: SystemTime::now(),
        };
        for phase in [
            Phase::Paused,
            Phase::AskDone,
            on_break,
            Phase::Ready,
            Phase::Idle,
        ] {
            assert!(!plays_in(Some(phase)), "{phase:?}");
        }
        assert!(!plays_in(None));
    }

    #[test]
    fn ad_ayardan_geri_okunur() {
        for sound in Sound::ALL {
            assert_eq!(Sound::from_id(sound.id()), Some(sound));
        }
        assert_eq!(Sound::from_id("off"), None);
    }
}
