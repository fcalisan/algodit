//! Tarayıcıdan kaydedilenler: sayfa fikir olur, görsel seçilen nota eklenir.

use std::time::Duration;

use algodit_core::{
    db::{board::Edit, ideas::IdeaEdit, search::Target},
    images, page,
    page::Page,
    site,
};
use algodit_editor::document::{Editor, Node};
use gpui_kit::{AppContext as _, AsyncApp, Context, EventEmitter, SharedString};
use smol::channel::unbounded;

use super::{Job, Model};
use crate::platform::{extension::Tell, notify};

/// Yazma bundan uzun sürerse tarayıcıya nedeni söylenir.
const SLOW_WRITE: Duration = Duration::from_secs(5);

/// Görsel geliyor: nereye ekleneceği sorulmalı.
pub struct AskPlace;

impl EventEmitter<AskPlace> for Model {}

/// Görselin gideceği yer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    NewIdea,
    /// Projede, ona bağlı yeni bir fikir.
    On(Target),
}

/// Dosyası yazılmış, nota eklenmeyi bekleyen görsel. Notun penceresi açıksa
/// oradaki editöre eklenir (`main`): editör notu bir kez okur, veritabanına
/// yazılanı sonraki harfte ezerdi.
#[derive(Clone, Debug)]
pub struct NewImage {
    pub place: Place,
    pub src: String,
    /// Görselin geldiği site.
    pub caption: String,
    /// Yeni fikrin başlığı.
    title: String,
}

impl EventEmitter<NewImage> for Model {}

/// Yeri sorulan görsel.
pub struct AskedImage {
    pub site: SharedString,
    pub problem: Option<SharedString>,
}

/// Tarayıcıdaki görsel: köprünün ve eklentinin verdiği numara.
type ClipId = (u64, u64);

#[derive(Default)]
pub struct Clips(Vec<Clip>);

struct Clip {
    id: ClipId,
    title: String,
    site: String,
    bytes: Vec<u8>,
    /// Hepsi geldi ya da gelemeyeceği anlaşıldı.
    arrived: Option<Result<(), SharedString>>,
    /// Daha sorulmadıysa boştur.
    place: Option<Place>,
}

/// Yalnızca bağlantıdan oluşan not; yazısı adresin tamamıdır.
fn link_note(address: &str) -> String {
    Node::from_markdown(&format!("<{address}>")).to_markdown()
}

/// Adresin nottaki yazılışı: bağlantının yazısı değişse de aynı kalır.
fn link_target(address: &str) -> String {
    format!("]({address})")
}

impl Model {
    /// Sayfayı fikir olarak kaydeder; aynı sayfa ikinci kez eklenmez.
    pub(super) fn keep_page(
        &mut self,
        browser: u64,
        url: &str,
        title: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(Page { title, address }) = page::read(url, title) else {
            let problem = Some("Yalnızca web sayfası kaydedilir.");
            return self.tell(browser, &Tell::Kept { problem });
        };
        self.edit(Edit::Idea(IdeaEdit::Keep {
            title,
            body: link_note(&address),
            project: None,
            once: Some(link_target(&address)),
            source: None,
        }));
        self.tell_when_written(browser, cx);
    }

    /// Sıradaki her şey yazılınca tarayıcıya haber verir; gecikirse önce onu söyler.
    fn tell_when_written(&mut self, browser: u64, cx: &mut Context<Self>) {
        self.write_typed();
        let (done, written) = unbounded();
        self.send(Job::Flush(done));
        cx.spawn(async move |this, cx| {
            let tell = |problem, cx: &mut AsyncApp| {
                this.update(cx, |this, _| this.tell(browser, &Tell::Kept { problem }))
                    .ok();
            };
            let slow = cx.background_executor().timer(SLOW_WRITE);
            let in_time = smol::future::or(async { written.recv().await.is_ok() }, async {
                slow.await;
                false
            });
            if !in_time.await {
                let problem = "Veritabanı yanıt vermiyor. Algodit açık kalırsa kaydedilecek.";
                tell(Some(problem), cx);
                if written.recv().await.is_err() {
                    return;
                }
            }
            tell(None, cx);
        })
        .detach();
    }

    pub(super) fn on_image(&mut self, id: ClipId, url: &str, title: &str, cx: &mut Context<Self>) {
        // Yeri seçilmemiş eski görselin yerine yenisi sorulur.
        self.clips.0.retain(|clip| clip.place.is_some());
        let page = page::read(url, title);
        self.clips.0.push(Clip {
            id,
            title: page.map_or_else(|| "Görsel".into(), |page| page.title),
            site: site::read(url).unwrap_or_default(),
            bytes: Vec::new(),
            arrived: None,
            place: None,
        });
        cx.emit(AskPlace);
    }

    pub(super) fn on_image_part(
        &mut self,
        id: ClipId,
        data: &[u8],
        last: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(clip) = self.coming(id) else {
            return;
        };
        clip.bytes.extend_from_slice(data);
        if clip.bytes.len() as u64 > images::LARGEST {
            let problem = images::Error::TooLarge.to_string();
            return self.on_image_lost(id, problem.into(), cx);
        }
        if last {
            clip.arrived = Some(Ok(()));
            self.store_placed(cx);
        }
    }

    pub(super) fn on_image_lost(
        &mut self,
        id: ClipId,
        problem: SharedString,
        cx: &mut Context<Self>,
    ) {
        if let Some(clip) = self.coming(id) {
            clip.bytes = Vec::new();
            clip.arrived = Some(Err(problem));
            self.store_placed(cx);
        }
    }

    /// Tarayıcı kapandı: yarım kalan görselin gerisi gelmez.
    pub(super) fn on_browser_closed(&mut self, link: u64, cx: &mut Context<Self>) {
        let ids = self.clips.0.iter().map(|clip| clip.id);
        let ids: Vec<_> = ids.filter(|id| id.0 == link).collect();
        for id in ids {
            self.on_image_lost(id, "Tarayıcının bağlantısı koptu.".into(), cx);
        }
    }

    fn coming(&mut self, id: ClipId) -> Option<&mut Clip> {
        let mut clips = self.clips.0.iter_mut();
        clips.find(|clip| clip.id == id && clip.arrived.is_none())
    }

    pub fn asked_image(&self) -> Option<AskedImage> {
        let clip = self.clips.0.iter().find(|clip| clip.place.is_none())?;
        Some(AskedImage {
            site: clip.site.clone().into(),
            problem: clip.arrived.clone().and_then(Result::err),
        })
    }

    /// Yeri seçildi. Görselin gerisi gelince eklenir.
    pub fn place_image(&mut self, place: Place, cx: &mut Context<Self>) {
        let mut clips = self.clips.0.iter_mut();
        if let Some(clip) = clips.find(|clip| clip.place.is_none()) {
            clip.place = Some(place);
            self.store_placed(cx);
            cx.notify();
        }
    }

    /// Yer seçmekten vazgeçildi.
    pub fn drop_image(&mut self) {
        self.clips.0.retain(|clip| clip.place.is_some());
    }

    /// Hem gelen hem yeri seçilen görsellerin dosyasını yazar.
    fn store_placed(&mut self, cx: &mut Context<Self>) {
        let is_ready = |clip: &Clip| clip.arrived.is_some() && clip.place.is_some();
        let (ready, waiting) = std::mem::take(&mut self.clips.0)
            .into_iter()
            .partition(is_ready);
        self.clips.0 = waiting;
        for clip in ready {
            let (Some(arrived), Some(place)) = (clip.arrived, clip.place) else {
                continue;
            };
            let storing = cx.background_spawn(async move {
                arrived?;
                images::store(&clip.bytes).map_err(|error| error.to_string().into())
            });
            let (id, title, caption) = (clip.id, clip.title, clip.site);
            cx.spawn(async move |this, cx| {
                let stored: Result<String, SharedString> = storing.await;
                let is_stored = stored.is_ok();
                this.update(cx, |this, cx| match stored {
                    Ok(src) => cx.emit(NewImage {
                        place,
                        src,
                        caption,
                        title,
                    }),
                    Err(problem) => {
                        notify::show("Görsel eklenemedi", problem.clone(), cx);
                        let problem = Some(&*problem);
                        this.tell(id.0, &Tell::Kept { problem });
                    }
                })
                .ok();
                // Görsel nota, olay dağıtılınca yani üstteki `update` bitince eklenir.
                if is_stored {
                    this.update(cx, |this, cx| this.tell_when_written(id.0, cx))
                        .ok();
                }
            })
            .detach();
        }
        cx.notify();
    }

    /// Görseli, penceresi açık olmayan nota yazar.
    pub fn write_image(&mut self, image: &NewImage) {
        let mut note = Editor::new(Node::from_markdown(""));
        note.append_image(&image.src, &image.caption);
        let text = note.doc().to_markdown();
        let keep = |project| {
            Edit::Idea(IdeaEdit::Keep {
                title: image.title.clone(),
                body: text.clone(),
                project,
                once: None,
                source: None,
            })
        };
        self.edit(match image.place {
            Place::NewIdea => keep(None),
            Place::On(Target::Project(project)) => keep(Some(project)),
            Place::On(Target::Task(task)) => Edit::AddToBody { task, text },
            Place::On(Target::Idea(idea)) => Edit::Idea(IdeaEdit::AddToBody { idea, text }),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kaydedilen_adres_notta_tam_yazar_ve_yeniden_bulunur() {
        for address in [
            "https://abc.com/dklasfjkl",
            "https://a.com/_x_/*y*/~~z~~/[1]?a=1&b=%28c%29&lt=2#d_e",
            "https://tr.wikipedia.org/wiki/Rust_%28dil%29",
        ] {
            let note = link_note(address);
            let read = Node::from_markdown(&note);
            assert_eq!(read.plain_text().trim(), address);
            assert!(note.contains(&link_target(address)), "{note}");
            // Not düzenlenince yeniden yazılır; adres orada da bulunmalı.
            assert_eq!(read.to_markdown(), note);
        }
    }
}
