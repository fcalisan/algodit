//! Odak sesi: sayacın evresini izler. Süre işlerken çalar, durunca kısılıp susar.

use std::{
    mem,
    time::{Duration, Instant},
};

use algodit_core::{
    settings::SoundChoice,
    sound::{self, Sound},
};
use gpui_kit::{AppContext as _, Context, SharedString, Task};

use super::Model;
use crate::platform::sound::{Player, file, prepare, ready};

const FADE: Duration = Duration::from_millis(800);
/// Düzey değişince sıçrama duyulmasın.
const TURN: Duration = Duration::from_millis(80);
/// Sayaç dururken seçilen sesin örneği.
const SAMPLE: Duration = Duration::from_secs(6);
/// Listede ok tuşuyla hızla gezerken aradaki sesler üretilmesin ve çalmasın.
const SETTLE: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Music {
    /// Ayarlardan bir kez okunur, sonra yalnızca burada değişir: yoldaki eski
    /// bir okuma çalan sesi değiştirmesin.
    pub(super) choice: SoundChoice,
    player: Option<(Sound, Player)>,
    is_playing: bool,
    is_sampling: bool,
    problem: Option<SharedString>,
    picked_at: Option<Instant>,
    /// Bir öncekinin hemen ardından seçildi.
    is_hurried: bool,
    loading: Option<(Sound, Task<()>)>,
    /// Kısılan sesi durdurur.
    pausing: Option<Task<()>>,
    /// Örneği bitirir.
    sampling: Option<Task<()>>,
}

impl Music {
    /// Program kapanıyor.
    pub(super) fn hush(&self) {
        if let Some((_, player)) = &self.player {
            player.fade(0., TURN);
        }
    }

    fn volume(&self) -> f32 {
        sound::gain(self.choice.volume)
    }
}

impl Model {
    /// Seçilen ses; boşsa kapalıdır.
    pub fn sound(&self) -> Option<Sound> {
        Sound::from_id(&self.music.choice.id)
    }

    /// Yüzde olarak.
    pub fn volume(&self) -> u32 {
        self.music.choice.volume
    }

    /// Şu anda ne olduğu; ses susuyorsa boştur.
    pub fn sound_status(&self) -> Option<SharedString> {
        let name = self.sound()?.name();
        if self.music.is_playing {
            return Some(format!("{name} çalıyor").into());
        }
        if self.music.loading.is_some() {
            return Some(format!("{name} hazırlanıyor").into());
        }
        self.music.problem.clone()
    }

    pub fn pick_sound(&mut self, sound: Option<Sound>, cx: &mut Context<Self>) {
        self.music.choice.id = sound.map(Sound::id).unwrap_or_default().to_owned();
        let last = self.music.picked_at.replace(Instant::now());
        self.music.is_hurried = last.is_some_and(|last| last.elapsed() < SETTLE);
        self.sample(cx);
        self.save_settings(self.data.settings.clone(), cx);
    }

    /// Kaydırıcı oynarken; kaydedilmez.
    pub fn turn_volume(&mut self, volume: u32, cx: &mut Context<Self>) {
        self.music.choice.volume = volume.min(100);
        if self.music.is_playing
            && let Some((_, player)) = &self.music.player
        {
            player.fade(self.music.volume(), TURN);
        }
        self.sample(cx);
    }

    /// Kaydırıcı bırakıldı.
    pub fn keep_volume(&mut self, cx: &mut Context<Self>) {
        self.save_settings(self.data.settings.clone(), cx);
    }

    fn is_sound_time(&self) -> bool {
        sound::plays_in(self.active.as_ref().map(|active| active.focus.phase()))
    }

    /// Süre işlemiyorsa sesten kısa bir örnek çalar.
    fn sample(&mut self, cx: &mut Context<Self>) {
        self.music.sampling = None;
        self.music.is_sampling = !self.is_sound_time();
        let was_playing = self.music.is_playing;
        self.update_sound(cx);
        if was_playing && self.music.is_playing {
            self.end_sample_later(cx);
        }
        cx.notify();
    }

    /// Sesi seçime ve sayacın evresine uydurur.
    pub(super) fn update_sound(&mut self, cx: &mut Context<Self>) {
        let sound = self.sound();
        let music = &mut self.music;
        if let Some((_, old)) = music.player.take_if(|(kind, _)| Some(*kind) != sound) {
            music.is_playing = false;
            music.pausing = None;
            old.fade(0., FADE);
            cx.spawn(async move |_, cx| {
                cx.background_executor().timer(FADE).await;
                drop(old);
            })
            .detach();
        }
        if music.loading.as_ref().map(|(kind, _)| *kind) != sound {
            music.loading = None;
        }
        let Some(sound) = sound else {
            music.is_sampling = false;
            music.problem = None;
            return;
        };
        let is_sound_time = self.is_sound_time();
        if is_sound_time {
            // İş başladı: örnek biter, duraklatınca ses hemen sussun.
            self.music.is_sampling = false;
            self.music.sampling = None;
        }
        let is_wanted = is_sound_time || self.music.is_sampling;
        match &self.music.player {
            None if is_wanted && self.music.loading.is_none() => self.load_sound(sound, cx),
            Some(_) if is_wanted && !self.music.is_playing => self.play_sound(cx),
            Some(_) if !is_wanted && self.music.is_playing => self.stop_sound(cx),
            _ => {}
        }
    }

    /// Sesleri seçilmeden önce sırayla üretir; seçilen ses beklemeden başlar.
    /// İlk açılışta yaklaşık 15 saniye sürer, sonra yapacak iş kalmaz.
    pub(super) fn prepare_sounds(&self, cx: &mut Context<Self>) {
        cx.background_spawn(async {
            for sound in Sound::ALL {
                prepare(sound);
                // Başka işler araya girebilsin.
                smol::future::yield_now().await;
            }
        })
        .detach();
    }

    fn load_sound(&mut self, sound: Sound, cx: &mut Context<Self>) {
        let is_hurried = mem::take(&mut self.music.is_hurried);
        let loading = cx.spawn(async move |this, cx| {
            let stored = cx.background_spawn(async move { ready(sound) }).await;
            if is_hurried || stored.is_none() {
                cx.background_executor().timer(SETTLE).await;
            }
            let file = match stored {
                Some(file) => file,
                None => cx.background_spawn(async move { file(sound) }).await,
            };
            this.update(cx, |this, cx| {
                this.music.loading = None;
                match Player::new(&file) {
                    Ok(player) => {
                        this.music.player = Some((sound, player));
                        this.update_sound(cx);
                    }
                    Err(error) => {
                        this.music.problem = Some(format!("Ses açılamadı: {error}").into())
                    }
                }
                cx.notify();
            })
            .ok();
        });
        self.music.loading = Some((sound, loading));
    }

    fn play_sound(&mut self, cx: &mut Context<Self>) {
        self.music.pausing = None;
        let Some((_, player)) = &self.music.player else {
            return;
        };
        if !player.play() {
            self.music.problem = Some("Ses çalınamadı: ses çıkışı yok".into());
            self.music.is_sampling = false;
            return;
        }
        player.fade(self.music.volume(), FADE);
        self.music.is_playing = true;
        self.music.problem = None;
        self.end_sample_later(cx);
    }

    fn stop_sound(&mut self, cx: &mut Context<Self>) {
        self.music.is_playing = false;
        if let Some((_, player)) = &self.music.player {
            player.fade(0., FADE);
        }
        self.music.pausing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FADE).await;
            this.update(cx, |this, _| {
                if let Some((_, player)) = &this.music.player {
                    player.pause();
                }
            })
            .ok();
        }));
    }

    fn end_sample_later(&mut self, cx: &mut Context<Self>) {
        if !self.music.is_sampling {
            return;
        }
        self.music.sampling = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAMPLE).await;
            this.update(cx, |this, cx| {
                this.music.is_sampling = false;
                this.update_sound(cx);
                cx.notify();
            })
            .ok();
        }));
    }
}
