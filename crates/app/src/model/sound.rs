//! Odak sesi: sayacın evresini izler. Süre işlerken çalar, durunca kısılıp susar.
//! Müzik bağlantısı aynı kurala uyar ama kendi penceresinde çalar.

use std::{
    mem,
    time::{Duration, Instant},
};

use algodit_core::{
    link::{Link, Track},
    settings::SoundChoice,
    sound::{self, Sound},
};
use gpui_kit::{AppContext as _, Context, EventEmitter, SharedString, Task};

use super::Model;
use crate::platform::{
    player::Said,
    sound::{Player, file, prepare, ready, ring},
};

/// Müzik bağlantısının penceresi açılsın.
pub struct OpenPlayer;

impl EventEmitter<OpenPlayer> for Model {}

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
    link: LinkState,
    /// Çalan mola bitiş sesi.
    ringing: Option<Player>,
}

/// Seçilen bağlantının durumu. Oynatıcı penceresi bunu izler.
#[derive(Default)]
struct LinkState {
    is_wanted: bool,
    /// Oynatıcı çaldığını bildirdi.
    is_playing: bool,
    /// Kullanıcı oynatıcıda durdurdu.
    is_paused: bool,
    is_window_open: bool,
    /// Pencere Dock'ta: görünmeyen oynatıcı çalmaz.
    is_shrunk: bool,
    /// Pencereyi kullanıcı kapattı: sonraki tura ya da seçime kadar açılmaz.
    is_dismissed: bool,
    /// Yeni seçildi: ok tuşuyla geçilen her bağlantı açılmasın.
    settling: Option<Task<()>>,
}

impl Music {
    /// Program kapanıyor.
    pub(super) fn hush(&mut self) {
        self.link.is_wanted = false;
        self.ringing = None;
        if let Some((_, player)) = &self.player {
            player.fade(0., TURN);
        }
    }

    /// Mola bitti. Bildirim görünmeyebilir, sessizdir de; bu duyulur.
    pub(super) fn ring(&mut self) {
        match ring() {
            Ok(player) => self.ringing = Some(player),
            Err(error) => eprintln!("mola bitiş sesi çalınamadı: {error}"),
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

    /// Seçilen müzik bağlantısı.
    pub fn link(&self) -> Option<&Link> {
        let choice = &self.music.choice;
        choice.links.iter().find(|link| link.url == choice.id)
    }

    pub fn links(&self) -> &[Link] {
        &self.music.choice.links
    }

    pub fn sound_id(&self) -> &str {
        &self.music.choice.id
    }

    /// Oynatıcı şimdi çalmalı mı?
    pub fn is_link_wanted(&self) -> bool {
        self.music.link.is_wanted && !self.music.link.is_shrunk
    }

    /// Seçim durulana kadar sayfa açılmaz.
    pub fn is_link_settling(&self) -> bool {
        self.music.link.settling.is_some()
    }

    /// Oynatıcının düzeyi, 0 ile 100 arası.
    pub fn link_level(&self) -> u32 {
        (self.music.volume() * 100.).round() as u32
    }

    /// Yüzde olarak.
    pub fn volume(&self) -> u32 {
        self.music.choice.volume
    }

    /// Şu anda ne olduğu; ses susuyorsa boştur.
    pub fn sound_status(&self) -> Option<SharedString> {
        if let Some(link) = self.link() {
            let state = &self.music.link;
            return match (&self.music.problem, state.is_wanted) {
                (Some(problem), _) => Some(problem.clone()),
                (None, true) if state.is_shrunk => Some("Oynatıcı küçültüldü".into()),
                _ if state.is_playing => Some(format!("{} çalıyor", link.shown_name()).into()),
                (None, true) if state.is_dismissed => Some("Oynatıcı kapatıldı".into()),
                (None, true) if state.is_paused => {
                    Some(format!("{} duraklatıldı", link.shown_name()).into())
                }
                (None, true) => Some(format!("{} açılıyor", link.shown_name()).into()),
                (None, false) => None,
            };
        }
        let name = self.sound()?.name();
        if self.music.is_playing {
            return Some(format!("{name} çalıyor").into());
        }
        if self.music.loading.is_some() {
            return Some(format!("{name} hazırlanıyor").into());
        }
        self.music.problem.clone()
    }

    /// Sesin adı ya da bağlantının adresi; boş yazı sesi kapatır.
    pub fn pick_sound(&mut self, id: &str, cx: &mut Context<Self>) {
        self.music.problem = None;
        self.music.link.is_dismissed = false;
        self.music.link.settling = None;
        if self.music.choice.id != id {
            self.music.choice.id = id.to_owned();
            self.music.link.is_playing = false;
            self.music.link.is_paused = false;
            if self.link().is_some() {
                self.settle_link(cx);
            }
        }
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
        // Düzey değişti diye oynatıcının penceresi açılmaz.
        if self.link().is_none() || self.music.link.is_window_open {
            self.sample(cx);
        }
        cx.notify();
    }

    /// Kaydırıcı bırakıldı.
    pub fn keep_volume(&mut self, cx: &mut Context<Self>) {
        self.save_settings(self.data.settings.clone(), cx);
    }

    /// Bağlantıyı listeye ekler ve seçer. Kilitli sitenin yenisi eklenmez,
    /// yoksa kilitli site burada izlenirdi.
    pub fn add_link(&mut self, track: &Track, cx: &mut Context<Self>) -> Result<(), &'static str> {
        let url = track.url();
        if !self.links().iter().any(|link| link.url == url) {
            if self.closed_sites().any(|site| track.is_on(site)) {
                return Err("Bu site şu anda kilitli. Yeni bağlantıyı molada ekle.");
            }
            self.music.choice.links.push(Link {
                url: url.clone(),
                ..Link::default()
            });
        }
        self.pick_sound(&url, cx);
        Ok(())
    }

    pub fn remove_link(&mut self, url: &str, cx: &mut Context<Self>) {
        self.music.choice.links.retain(|link| link.url != url);
        if self.music.choice.id == url {
            return self.pick_sound("", cx);
        }
        self.save_settings(self.data.settings.clone(), cx);
    }

    pub fn on_player_said(&mut self, said: Said, cx: &mut Context<Self>) {
        match said {
            Said::Playing(title) => {
                self.music.link.is_playing = true;
                self.music.link.is_paused = false;
                self.music.problem = None;
                self.name_link(&title, cx);
                if self.music.sampling.is_none() {
                    self.end_sample_later(cx);
                }
            }
            Said::Paused => {
                self.music.link.is_playing = false;
                self.music.link.is_paused = true;
            }
            Said::Failed => self.link_failed("Bağlantı burada çalmıyor, tarayıcıda dene"),
            Said::Offline => self.link_failed("Oynatıcı açılamadı, internete bak"),
            Said::Loaded | Said::Seen | Said::Open(_) => {}
        }
        cx.notify();
    }

    fn link_failed(&mut self, problem: &'static str) {
        self.music.link.is_playing = false;
        self.music.problem = Some(problem.into());
    }

    /// Adsız bağlantı, çalan ilk parçanın adını alır.
    fn name_link(&mut self, title: &str, cx: &mut Context<Self>) {
        let choice = &mut self.music.choice;
        let link = choice.links.iter_mut().find(|link| link.url == choice.id);
        let Some(link) = link.filter(|link| link.name.is_empty() && !title.is_empty()) else {
            return;
        };
        let is_list = link.track().is_some_and(|track| track.is_list());
        link.name = match is_list {
            true => format!("{title} (liste)"),
            false => title.to_owned(),
        };
        self.save_settings(self.data.settings.clone(), cx);
    }

    /// Oynatıcının penceresi Dock'a küçültüldü ya da geri geldi.
    pub fn player_shrunk(&mut self, is_shrunk: bool, cx: &mut Context<Self>) {
        let link = &mut self.music.link;
        if link.is_shrunk != is_shrunk {
            link.is_shrunk = is_shrunk;
            link.is_paused = false;
            cx.notify();
        }
    }

    /// Oynatıcının penceresi kapandı ya da açılamadı.
    pub fn player_closed(&mut self, cx: &mut Context<Self>) {
        self.music.link.is_window_open = false;
        self.music.link.is_shrunk = false;
        if self.link().is_none() {
            // Başka ses seçildiği için kapandı, o ses sürer.
            return;
        }
        self.music.link.is_playing = false;
        self.music.link.is_dismissed = true;
        self.music.is_sampling = false;
        self.update_sound(cx);
        cx.notify();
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
        if (was_playing && self.music.is_playing) || self.music.link.is_playing {
            self.end_sample_later(cx);
        }
        cx.notify();
    }

    /// Sesi seçime ve sayacın evresine uydurur.
    pub(super) fn update_sound(&mut self, cx: &mut Context<Self>) {
        if self.is_sound_time() {
            // Yeni tur başladı, uyarı duyulmuş.
            self.music.ringing = None;
        }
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
        if self.link().is_some() {
            return self.update_link(cx);
        }
        let music = &mut self.music;
        music.link.is_wanted = false;
        music.link.is_playing = false;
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

    fn settle_link(&mut self, cx: &mut Context<Self>) {
        self.music.link.settling = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            this.update(cx, |this, cx| {
                this.music.link.settling = None;
                this.sample(cx);
            })
            .ok();
        }));
    }

    /// Bağlantıyı pencere çalar: burada yalnızca çalması gerekip gerekmediği
    /// bilinir ve gerekiyorsa pencere istenir.
    fn update_link(&mut self, cx: &mut Context<Self>) {
        let is_sound_time = self.is_sound_time();
        let music = &mut self.music;
        if music.link.settling.is_some() {
            music.link.is_wanted = false;
            return cx.notify();
        }
        if is_sound_time {
            music.is_sampling = false;
            music.sampling = None;
        }
        let link = &mut music.link;
        let is_wanted = is_sound_time || music.is_sampling;
        if is_wanted && !link.is_wanted {
            link.is_dismissed = false;
            link.is_paused = false;
        }
        link.is_wanted = is_wanted;
        if is_wanted && !link.is_window_open && !link.is_dismissed {
            link.is_window_open = true;
            cx.emit(OpenPlayer);
        }
        cx.notify();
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
