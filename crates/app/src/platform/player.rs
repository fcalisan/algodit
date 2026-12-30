//! YouTube ve SoundCloud'un kendi oynatıcısı. macOS'un tarayıcı bileşeninde
//! açılır ve GPUI penceresinin içinde durur.
//!
//! YouTube'un kuralları: oynatıcının üstüne hiçbir şey çizilmez, düğmeleri ve
//! reklamları değiştirilmez, küçültülen pencerede çalınmaz.

use algodit_core::link::Track;

/// Sayfanın bildirdikleri.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// Sayfa yüklendi. Öncesinde söylenenleri duymamıştır.
    Loaded,
    /// Parçanın adıyla.
    Playing(String),
    Paused,
    /// Kaldırılmış ya da dışarıda çalınması yasak; ikisi ayırt edilemez.
    Failed,
    /// Oynatıcı yüklenemedi.
    Offline,
    /// Pencere küçültüldü ya da geri geldi. Sayfa bunu bilmez: üstü örtülü
    /// pencere küçültülünce ona haber gitmez.
    Seen,
    /// Oynatıcının içinden açılmak istenen adres.
    Open(String),
}

impl Said {
    #[cfg(target_os = "macos")]
    fn read(text: &str) -> Option<Self> {
        let (kind, rest) = text.split_once(' ').unwrap_or((text, ""));
        Some(match kind {
            "loaded" => Self::Loaded,
            "playing" => Self::Playing(rest.trim().to_owned()),
            "paused" => Self::Paused,
            "failed" => Self::Failed,
            "offline" => Self::Offline,
            _ => return None,
        })
    }
}

/// Oynatıcının sayfası. `Track`'in parçaları yalnızca harf, rakam, `-` ve `_`
/// taşır, bu yüzden sayfaya olduğu gibi yazılır.
#[cfg(target_os = "macos")]
fn page(track: &Track) -> String {
    let player = match track {
        Track::Video { id, list: None } => youtube(&format!(
            "videoId: '{id}', playerVars: {{ playsinline: 1, loop: 1, playlist: '{id}' }}"
        )),
        Track::Video {
            id,
            list: Some(list),
        } => youtube(&format!(
            "videoId: '{id}', playerVars: {{ playsinline: 1, loop: 1, listType: 'playlist', list: '{list}' }}"
        )),
        Track::Playlist(list) => youtube(&format!(
            "playerVars: {{ playsinline: 1, loop: 1, listType: 'playlist', list: '{list}' }}"
        )),
        Track::SoundCloud(path) => SOUNDCLOUD.replace("PATH", &path.replace('/', "%2F")),
    };
    COMMON.replace("PLAYER", &player)
}

#[cfg(target_os = "macos")]
fn youtube(options: &str) -> String {
    YOUTUBE.replace("OPTIONS", options)
}

/// İki oynatıcı da aynı üç işi bilir: `start`, `halt` ve `tune`. Hazır olmadan
/// gelen istek saklanır.
#[cfg(target_os = "macos")]
const COMMON: &str = r"<!doctype html><meta charset=utf-8>
<style>html,body{margin:0;height:100%;overflow:hidden;background:#000}#player{display:block;width:100%;height:100%;border:0}</style>
<script>
const say = text => webkit.messageHandlers.algodit.postMessage(text);
let ready = false, wanted = false, loud = 0;
const go = () => { wanted = true; if (ready) start(); };
const stop = () => { wanted = false; if (ready) halt(); };
const level = value => { loud = value; if (ready) tune(); };
const opened = () => { ready = true; tune(); if (wanted) start(); };
say('loaded');
</script>
PLAYER";

#[cfg(target_os = "macos")]
const YOUTUBE: &str = r"<div id=player></div>
<script>
let player;
const start = () => player.playVideo(), halt = () => player.pauseVideo(), tune = () => player.setVolume(loud);
const onYouTubeIframeAPIReady = () => {
  player = new YT.Player('player', { width: '100%', height: '100%', OPTIONS, events: {
    onReady: opened,
    onError: () => say('failed'),
    onStateChange: ({ data }) => {
      if (data === 1) say('playing ' + ((player.getVideoData() || {}).title || ''));
      if (data === 2) say('paused');
    } } });
};
window.onYouTubeIframeAPIReady = onYouTubeIframeAPIReady;
</script>
<script src='https://www.youtube.com/iframe_api' onerror='say(`offline`)'></script>";

/// Listenin sonunda baştan başlar; YouTube'da bunu `loop` yapar.
#[cfg(target_os = "macos")]
const SOUNDCLOUD: &str = r"<iframe id=player allow=autoplay src='https://w.soundcloud.com/player/?url=https%3A%2F%2Fsoundcloud.com%2FPATH&auto_play=false&visual=true'></iframe>
<script src='https://w.soundcloud.com/player/api.js' onerror='say(`offline`)'></script>
<script>
const player = SC.Widget('player'), on = SC.Widget.Events;
const start = () => player.play(), halt = () => player.pause(), tune = () => player.setVolume(loud);
player.bind(on.READY, opened);
player.bind(on.ERROR, () => say('failed'));
// Haber geç gelebilir; o arada durduysa çalıyor denmez.
player.bind(on.PLAY, () => player.getCurrentSound(sound => player.isPaused(paused => {
  if (!paused) say('playing ' + ((sound || {}).title || ''));
})));
player.bind(on.PAUSE, () => say('paused'));
player.bind(on.FINISH, () => player.getSounds(sounds => player.getCurrentSoundIndex(index => {
  if (!wanted || index < sounds.length - 1) return;
  if (sounds.length > 1) player.skip(0); else player.seekTo(0);
  player.play();
})));
</script>";

#[cfg(target_os = "macos")]
mod imp {
    use std::cell::Cell;

    use algodit_core::link::Track;
    use block2::DynBlock;
    use gpui_kit::{Bounds, Pixels, Window};
    use objc2::{
        DefinedClass as _, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
        runtime::ProtocolObject, sel,
    };
    use objc2_app_kit::{
        NSWindow, NSWindowDidDeminiaturizeNotification, NSWindowDidMiniaturizeNotification,
    };
    use objc2_foundation::{
        NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize,
        NSString, NSURL,
    };
    use objc2_web_kit::{
        WKAudiovisualMediaTypes, WKNavigationAction, WKNavigationActionPolicy,
        WKNavigationDelegate, WKNavigationType, WKScriptMessage, WKScriptMessageHandler,
        WKUserContentController, WKWebView, WKWebViewConfiguration, WKWebsiteDataStore,
    };
    use smol::channel::Sender;

    use super::{Said, page};
    use crate::platform::{is_driven, window::native_view};

    /// YouTube oynatıcıyı kimin açtığını buradan öğrenir; paketin kimliğidir.
    /// Verilmezse 153 hatası gelir.
    const ORIGIN: &str = "https://com.algoriel.algodit/";
    const CHANNEL: &str = "algodit";

    define_class!(
        /// Sayfanın iletilerini ve açmak istediği adresleri dinler.
        // SAFETY: NSObject alt sınıfa koşul koymaz, `Drop` yazılmadı.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[ivars = Sender<Said>]
        struct Listener;

        impl Listener {
            // SAFETY: Bildirim yöntemi tek nesne alır, değer döndürmez.
            #[unsafe(method(windowSeen:))]
            fn on_seen(&self, _: &NSNotification) {
                self.tell(Said::Seen);
            }
        }

        // SAFETY: Protokolün ek koşulu yok.
        unsafe impl NSObjectProtocol for Listener {}

        // SAFETY: Yöntemin imzası protokoldekiyle aynı.
        unsafe impl WKScriptMessageHandler for Listener {
            #[unsafe(method(userContentController:didReceiveScriptMessage:))]
            fn on_message(&self, _: &WKUserContentController, message: &WKScriptMessage) {
                // SAFETY: Yalnızca iletinin gövdesini okur.
                let body = unsafe { message.body() }.downcast::<NSString>();
                if let Some(said) = body.ok().and_then(|text| Said::read(&text.to_string())) {
                    self.tell(said);
                }
            }
        }

        // SAFETY: Yöntemin imzası protokoldekiyle aynı.
        unsafe impl WKNavigationDelegate for Listener {
            /// Oynatıcının kendi çerçeveleri yüklenir; tıklanan bağlantı, yeni
            /// pencere ve sayfanın yerine geçecek adres tarayıcıya gider.
            #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
            fn on_navigation(
                &self,
                _: &WKWebView,
                action: &WKNavigationAction,
                decide: &DynBlock<dyn Fn(WKNavigationActionPolicy)>,
            ) {
                // SAFETY: Yalnızca eylemin kendi değerlerini okur.
                let (request, frame, kind) = unsafe {
                    (action.request(), action.targetFrame(), action.navigationType())
                };
                let url = request.URL().and_then(|url| url.absoluteString());
                let url = url.map(|url| url.to_string()).unwrap_or_default();
                // SAFETY: Aynısı.
                let is_main = frame.map(|frame| unsafe { frame.isMainFrame() });
                let is_inside = kind != WKNavigationType::LinkActivated
                    && match is_main {
                        Some(true) => url == ORIGIN,
                        Some(false) => true,
                        None => false,
                    };
                if is_inside {
                    decide.call((WKNavigationActionPolicy::Allow,));
                } else {
                    decide.call((WKNavigationActionPolicy::Cancel,));
                    self.tell(Said::Open(url));
                }
            }
        }
    );

    impl Listener {
        /// Bırakılan dinleyiciyi macOS listesinden kendisi çıkarır.
        fn watch(&self, window: &NSWindow) {
            let center = NSNotificationCenter::defaultCenter();
            // SAFETY: Adlar macOS'un sabitleridir, `windowSeen:` bildirimi alır.
            unsafe {
                for name in [
                    NSWindowDidMiniaturizeNotification,
                    NSWindowDidDeminiaturizeNotification,
                ] {
                    center.addObserver_selector_name_object(
                        self,
                        sel!(windowSeen:),
                        Some(name),
                        Some(window),
                    );
                }
            }
        }

        fn tell(&self, said: Said) {
            // Pencere kapandıysa dinleyen de yoktur.
            self.ivars().try_send(said).ok();
        }
    }

    /// Betikle sürülürken sayfa hiç yüklenmez: ne ses çıkar ne internete gidilir.
    pub struct Page {
        view: Retained<WKWebView>,
        listener: Retained<Listener>,
        is_wanted: Cell<bool>,
        level: Cell<u32>,
    }

    impl Page {
        pub fn new(track: &Track, window: &Window, said: Sender<Said>) -> Option<Self> {
            let thread = MainThreadMarker::new()?;
            let host = native_view(window)?;
            let listener = Listener::alloc(thread).set_ivars(said);
            // SAFETY: Üst sınıf NSObject'tir, `init` koşulsuzdur.
            let listener: Retained<Listener> = unsafe { msg_send![super(listener), init] };
            if let Some(window) = host.window() {
                listener.watch(&window);
            }
            // SAFETY: Ana iş parçacığındayız; dinleyici `Page` ile birlikte yaşar.
            let view = unsafe {
                let config = WKWebViewConfiguration::new(thread);
                config.setWebsiteDataStore(&WKWebsiteDataStore::nonPersistentDataStore(thread));
                config.setMediaTypesRequiringUserActionForPlayback(WKAudiovisualMediaTypes::None);
                config.userContentController().addScriptMessageHandler_name(
                    ProtocolObject::from_ref(&*listener),
                    &NSString::from_str(CHANNEL),
                );
                let view = WKWebView::initWithFrame_configuration(
                    WKWebView::alloc(thread),
                    NSRect::ZERO,
                    &config,
                );
                view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*listener)));
                host.addSubview(&view);
                if !is_driven() {
                    let origin = NSURL::URLWithString(&NSString::from_str(ORIGIN));
                    let page = NSString::from_str(&page(track));
                    view.loadHTMLString_baseURL(&page, origin.as_deref());
                }
                view
            };
            Some(Self {
                view,
                listener,
                is_wanted: Cell::new(false),
                level: Cell::new(0),
            })
        }

        /// Oynatıcıyı pencerede `area`'ya koyar.
        pub fn place(&self, area: Bounds<Pixels>, window: &Window) {
            let Some(host) = native_view(window) else {
                return;
            };
            let [x, y, width, height] = [
                area.origin.x,
                area.origin.y,
                area.size.width,
                area.size.height,
            ]
            .map(f64::from);
            // macOS yüksekliği aşağıdan sayar.
            let y = match host.isFlipped() {
                true => y,
                false => host.bounds().size.height - y - height,
            };
            let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(width, height));
            self.view.setFrame(frame);
        }

        /// Yüklenen sayfaya son istenenleri söyler.
        pub fn catch_up(&self) {
            self.run(&format!("level({})", self.level.get()));
            if self.is_wanted.get() {
                self.run("go()");
            }
        }

        pub fn play(&self) {
            self.is_wanted.set(true);
            self.run("go()");
            if is_driven() {
                self.listener
                    .tell(Said::Playing("Deneme parçası".to_owned()));
            }
        }

        pub fn pause(&self) {
            self.is_wanted.set(false);
            self.run("stop()");
            if is_driven() {
                self.listener.tell(Said::Paused);
            }
        }

        /// 0 ile 100 arası.
        pub fn set_level(&self, level: u32) {
            self.level.set(level);
            self.run(&format!("level({level})"));
        }

        /// Pencere Dock'a mı küçültüldü?
        pub fn is_minimized(&self) -> bool {
            self.view.window().is_some_and(|w| w.isMiniaturized())
        }

        fn run(&self, script: &str) {
            // SAFETY: Betik burada yazılan sabitlerdir, sonucu beklenmez.
            unsafe {
                self.view
                    .evaluateJavaScript_completionHandler(&NSString::from_str(script), None);
            }
        }
    }

    impl Drop for Page {
        fn drop(&mut self) {
            // SAFETY: Görünüm hâlâ yaşıyor ve ana iş parçacığındayız.
            unsafe {
                self.view.stopLoading();
                self.view
                    .configuration()
                    .userContentController()
                    .removeScriptMessageHandlerForName(&NSString::from_str(CHANNEL));
                // Görünüm bir süre daha yaşayabilir; ses hemen sussun.
                self.view.pauseAllMediaPlaybackWithCompletionHandler(None);
            }
            self.view.removeFromSuperview();
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use algodit_core::link::Track;
    use gpui_kit::{Bounds, Pixels, Window};
    use smol::channel::Sender;

    use super::Said;

    pub struct Page;

    impl Page {
        pub fn new(_: &Track, _: &Window, _: Sender<Said>) -> Option<Self> {
            None
        }

        pub fn place(&self, _: Bounds<Pixels>, _: &Window) {}

        pub fn catch_up(&self) {}

        pub fn play(&self) {}

        pub fn pause(&self) {}

        pub fn set_level(&self, _: u32) {}

        pub fn is_minimized(&self) -> bool {
            false
        }
    }
}

pub use imp::Page;
