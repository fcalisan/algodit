//! Odak sesini çalar. Döngü ve kısılma macOS'un kendi oynatıcısındadır.

use std::borrow::Cow;

use algodit_core::sound::Sound;

/// Open Goldberg Variations, Kimiko Ishizaka. CC0.
static CLASSICAL: &[u8] = include_bytes!("../../../../assets/sounds/klasik.m4a");

/// Sesin dosyası. Üretilmesi birkaç saniye sürebilir, arka planda çağrılır.
pub fn file(sound: Sound) -> Cow<'static, [u8]> {
    sound.render().map_or(Cow::Borrowed(CLASSICAL), Cow::Owned)
}

#[cfg(target_os = "macos")]
mod imp {
    use std::time::Duration;

    use objc2::{AnyThread as _, rc::Retained};
    use objc2_avf_audio::AVAudioPlayer;
    use objc2_foundation::NSData;

    use crate::platform::is_driven;

    /// Baştan başa dönen tek ses. Betikle sürülürken dosyayı açar ama çalmaz.
    pub struct Player(Retained<AVAudioPlayer>);

    impl Player {
        pub fn new(file: &[u8]) -> Result<Self, String> {
            let data = NSData::with_bytes(file);
            // SAFETY: Oynatıcı veriyi kendisi tutar; hata `Err` olarak döner.
            let player =
                unsafe { AVAudioPlayer::initWithData_error(AVAudioPlayer::alloc(), &data) }
                    .map_err(|error| error.localizedDescription().to_string())?;
            // SAFETY: İkisi de yalnızca oynatıcının kendi değerini yazar.
            unsafe {
                player.setNumberOfLoops(-1);
                player.setVolume(0.);
            }
            Ok(Self(player))
        }

        /// Kaldığı yerden çalar. Ses çıkışı yoksa `false` döner.
        pub fn play(&self) -> bool {
            // SAFETY: Oynatıcı kuruldu ve yalnızca ana iş parçacığında kullanılır.
            is_driven() || unsafe { self.0.play() }
        }

        /// Sesi verilen sürede `volume`'a getirir; 0 sessiz, 1 tamdır.
        pub fn fade(&self, volume: f32, length: Duration) {
            // SAFETY: `play` ile aynı.
            unsafe {
                self.0.setVolume_fadeDuration(volume, length.as_secs_f64());
            }
        }

        pub fn pause(&self) {
            // SAFETY: `play` ile aynı.
            unsafe { self.0.pause() };
        }
    }

    impl Drop for Player {
        fn drop(&mut self) {
            // SAFETY: `play` ile aynı.
            unsafe { self.0.stop() };
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use std::time::Duration;

    pub struct Player;

    impl Player {
        pub fn new(_: &[u8]) -> Result<Self, String> {
            Err("yalnızca macOS'ta çalınır".to_owned())
        }

        pub fn play(&self) -> bool {
            false
        }

        pub fn fade(&self, _: f32, _: Duration) {}

        pub fn pause(&self) {}
    }
}

pub use imp::Player;
