//! Odak sesini çalar. Döngü ve kısılma macOS'un kendi oynatıcısındadır.

use std::{borrow::Cow, env, fs, io, path::PathBuf, process, thread};

use algodit_core::sound::{Sound, is_whole};

/// Open Goldberg Variations, Kimiko Ishizaka. CC0.
static CLASSICAL: &[u8] = include_bytes!("../../../../assets/sounds/klasik.m4a");

/// Üretilen sesler burada saklanır, yoksa her seçişte yeniden üretilirdi. macOS
/// yer açmak için silebilir, silineni program yeniden üretir. Bir sesin üretimi
/// değişirse sondaki sayı büyür.
const FOLDER: &str = "Library/Caches/Algodit/sesler-1";

/// Mola bitince çalan ses; macOS'un içindedir.
const CHIME: &str = "/System/Library/Sounds/Glass.aiff";
/// Bir kez çalınca kaçırılıyor.
const RINGS: isize = 3;

/// Mola bitiş sesini çalar. Dönen bırakılınca susar.
pub fn ring() -> Result<Player, String> {
    let file = fs::read(CHIME).map_err(|error| error.to_string())?;
    let player = Player::ringing(&file, RINGS)?;
    match player.play() {
        true => Ok(player),
        false => Err("ses çıkışı yok".to_owned()),
    }
}

fn path(sound: Sound) -> Option<PathBuf> {
    let name = format!("{}.wav", sound.id());
    Some(env::home_dir()?.join(FOLDER).join(name))
}

/// Üretilmeyi beklemeyen ses. Diskten okur, arka planda çağrılır.
pub fn ready(sound: Sound) -> Option<Cow<'static, [u8]>> {
    if sound == Sound::Classical {
        return Some(Cow::Borrowed(CLASSICAL));
    }
    let wav = fs::read(path(sound)?).ok()?;
    is_whole(&wav).then_some(Cow::Owned(wav))
}

/// Sesin dosyası. Hazır değilse üretip saklar; birkaç saniye sürebilir, arka
/// planda çağrılır.
pub fn file(sound: Sound) -> Cow<'static, [u8]> {
    if let Some(file) = ready(sound) {
        return file;
    }
    let Some(wav) = sound.render() else {
        return Cow::Borrowed(CLASSICAL);
    };
    // Saklanamayan ses yine çalar, yalnızca bir dahaki sefere yeniden üretilir.
    store(sound, &wav).ok();
    Cow::Owned(wav)
}

/// Saklanmamış sesi üretir. Arka planda çağrılır.
pub fn prepare(sound: Sound) {
    let is_stored = || path(sound).is_some_and(|path| path.exists());
    if sound != Sound::Classical && !is_stored() {
        file(sound);
    }
}

/// Yarım dosya görünmesin diye önce yanına yazılır. Aynı sesi iki iş parçacığı
/// birden üretebilir, bu yüzden geçici ad ayrıdır.
fn store(sound: Sound, wav: &[u8]) -> io::Result<()> {
    let path = path(sound).ok_or_else(|| io::Error::other("ev klasörü bulunamadı"))?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let part = path.with_extension(format!("{}-{:?}", process::id(), thread::current().id()));
    let stored = fs::write(&part, wav).and_then(|()| fs::rename(&part, &path));
    if stored.is_err() {
        fs::remove_file(&part).ok();
    }
    stored
}

#[cfg(target_os = "macos")]
mod imp {
    use std::time::Duration;

    use objc2::{AnyThread as _, rc::Retained};
    use objc2_avf_audio::AVAudioPlayer;
    use objc2_foundation::NSData;

    use crate::platform::is_driven;

    /// Tek ses. Betikle sürülürken dosyayı açar ama çalmaz.
    pub struct Player(Retained<AVAudioPlayer>);

    impl Player {
        /// Baştan başa döner ve kısık başlar.
        pub fn new(file: &[u8]) -> Result<Self, String> {
            Self::open(file, -1, 0.)
        }

        /// `times` kez çalıp susar.
        pub fn ringing(file: &[u8], times: isize) -> Result<Self, String> {
            Self::open(file, times - 1, 1.)
        }

        fn open(file: &[u8], loops: isize, volume: f32) -> Result<Self, String> {
            let data = NSData::with_bytes(file);
            // SAFETY: Oynatıcı veriyi kendisi tutar; hata `Err` olarak döner.
            let player =
                unsafe { AVAudioPlayer::initWithData_error(AVAudioPlayer::alloc(), &data) }
                    .map_err(|error| error.localizedDescription().to_string())?;
            // SAFETY: İkisi de yalnızca oynatıcının kendi değerini yazar.
            unsafe {
                player.setNumberOfLoops(loops);
                player.setVolume(volume);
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

        pub fn ringing(_: &[u8], _: isize) -> Result<Self, String> {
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
