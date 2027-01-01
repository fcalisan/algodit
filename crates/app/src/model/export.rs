//! İşi dosyaya yazar: PDF ya da Markdown.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use algodit_core::{
    drawing::{self, Drawing, Palette},
    export::{Sheet, address, file_name},
    images,
};
use algodit_editor::document::{Crop, ImageLook, relink_images, to_html, visible_png};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use gpui_kit::{AppContext as _, AsyncApp, Context, WeakEntity};
use smol::channel::unbounded;

use super::{Job, Model, today};
use crate::{
    platform::{is_driven, pdf},
    theme::paper_palette,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Markdown,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Markdown => "md",
        }
    }
}

impl Model {
    /// Yeri sorar, bekleyen her şey yazıldıktan sonra işi oraya yazar.
    pub fn export_task(&mut self, id: i64, format: Format, cx: &mut Context<Self>) {
        let Some(task) = self.task(id) else {
            return;
        };
        let name = format!("{}.{}", file_name(&task.title), format.extension());
        let folder = env::home_dir().unwrap_or_default().join("Downloads");
        // Betikle sürülürken soru çalışan kişinin ekranında açılırdı.
        let asked = (!is_driven()).then(|| cx.prompt_for_new_path(&folder, Some(&name)));
        cx.spawn(async move |this, cx| {
            let chosen = match asked {
                None => Some(folder.join(&name)),
                Some(asked) => match asked.await {
                    Ok(Ok(chosen)) => chosen,
                    Ok(Err(error)) => {
                        fail(&this, &name, &error.to_string(), cx);
                        return;
                    }
                    // Program kapanıyor.
                    Err(_) => return,
                },
            };
            let Some(path) = chosen.map(|path| with_extension(path, format)) else {
                return;
            };
            match write(&this, id, format, &path, cx).await {
                Ok(()) if is_driven() => {}
                Ok(()) => cx.update(|cx| cx.reveal_path(&path)),
                Err(error) => fail(&this, &shown_name(&path), &error, cx),
            }
        })
        .detach();
    }
}

fn fail(this: &WeakEntity<Model>, name: &str, error: &str, cx: &mut AsyncApp) {
    this.update(cx, |this, cx| {
        this.error = Some(format!("{name}: {error}").into());
        cx.notify();
    })
    .ok();
}

async fn write(
    this: &WeakEntity<Model>,
    id: i64,
    format: Format,
    path: &Path,
    cx: &mut AsyncApp,
) -> Result<(), String> {
    let (done, written) = unbounded();
    let pool = this
        .update(cx, |this, _| {
            this.flush_typed();
            this.send(Job::Flush(done));
            this.pool.clone()
        })
        .map_err(|error| error.to_string())?
        .ok_or("Veritabanı açık değil.")?;
    let sheet = cx.background_spawn(async move {
        written.recv().await.ok();
        Sheet::load(&pool, id, today()).await
    });
    let sheet = sheet.await.map_err(|error| error.to_string())?;
    let sheet = sheet.ok_or("İş silinmiş.")?;
    let to = path.to_owned();
    let palette = cx.update(|cx| paper_palette(cx));
    if format == Format::Markdown {
        let writing = cx.background_spawn(async move { write_markdown(&sheet, &palette, &to) });
        return writing.await.map_err(|error| error.to_string());
    }
    let title = sheet.title.clone();
    let page = cx
        .background_spawn(async move { page(&sheet, &palette) })
        .await;
    let executor = cx.background_executor().clone();
    let file = pdf::write(page, title, executor).await?;
    cx.background_spawn(async move { fs::write(to, file) })
        .await
        .map_err(|error| error.to_string())
}

/// Resimler dosyanın yanındaki klasöre kopyalanır. Adları içeriklerinden
/// geldiği için klasördeki başka bir dosyayı ezmezler.
fn write_markdown(sheet: &Sheet, palette: &Palette, path: &Path) -> io::Result<()> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let folder = format!("{stem} resimleri");
    let mut problem = None;
    let moved = relink_images(&sheet.markdown(), |src| {
        let (name, file) = shown_drawing(src, sheet, palette).or_else(|| shown_image(src))?;
        let to = path.with_file_name(&folder);
        let copied = fs::create_dir_all(&to).and_then(|()| fs::write(to.join(&name), file));
        if let Err(error) = copied {
            problem.get_or_insert(error);
        }
        Some(address(&folder, &name))
    });
    match problem {
        Some(error) => Err(error),
        None => fs::write(path, moved),
    }
}

/// Resmin görünen kısmı ve dosya adı. Kırpılan kısım dışarı çıkmaz.
fn shown_image(src: &str) -> Option<(String, Vec<u8>)> {
    let (address, look) = ImageLook::read(src);
    let path = images::path(address)?;
    let file = fs::read(&path).ok()?;
    if look.crop == Crop::FULL {
        return Some((shown_name(&path), file));
    }
    let edges = src.split_once("kirp=")?.1;
    let edges = edges.split('&').next()?.replace('.', "_");
    let stem = path.file_stem()?.to_string_lossy();
    Some((
        format!("{stem}-{edges}.png"),
        visible_png(&file, look.crop)?,
    ))
}

/// Şemanın görünen kısmının SVG'si ve dosya adı.
fn shown_drawing(src: &str, sheet: &Sheet, palette: &Palette) -> Option<(String, Vec<u8>)> {
    let (address, look) = ImageLook::read(src);
    let id = drawing::id_of(address)?;
    let known = sheet.drawings.iter().find(|(known, _)| *known == id);
    let empty = Drawing::default();
    let crop = look.crop;
    let shown = [crop.left, crop.top, crop.right, crop.bottom];
    let svg = drawing::svg(known.map_or(&empty, |(_, drawing)| drawing), palette, shown);
    // Kırpılmış hâli ile tamamı aynı notta durabilir.
    let edges = match crop == Crop::FULL {
        true => String::new(),
        false => shown.map(|edge| format!("-{:.0}", edge * 1000.)).concat(),
    };
    Some((format!("sema-{id}{edges}.svg"), svg.into_bytes()))
}

/// PDF'in sayfası. Resimler içindedir; sayfa başka hiçbir yere ulaşamaz.
fn page(sheet: &Sheet, palette: &Palette) -> String {
    let facts = to_html(&sheet.facts(), |_| None);
    let contents = to_html(&sheet.contents(), |src| {
        let (name, file) = shown_drawing(src, sheet, palette).or_else(|| shown_image(src))?;
        let kind = match name.rsplit('.').next()? {
            "jpg" => "jpeg",
            "svg" => "svg+xml",
            kind => kind,
        };
        let file = BASE64_STANDARD.encode(file);
        Some(format!("data:image/{kind};base64,{file}"))
    });
    format!("{HEAD}<section class=\"facts\">{facts}</section>{contents}")
}

/// Sistem yazı tipi kullanılmaz: Türkçe bilgisayarda "i" harfini PDF'e yanlış
/// yazar, kopyalanınca ve aranınca başka bir işaret çıkar.
const HEAD: &str = r#"<!doctype html><html lang="tr"><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'">
<style>
body { margin: 0; color: #1a1a1a; font: 11pt/1.5 "Helvetica Neue", sans-serif; overflow-wrap: anywhere }
h1, h2, h3, h4 { margin: 1.3em 0 .4em; line-height: 1.25; break-after: avoid }
h1 { margin-top: 0; font-size: 20pt }
h2 { font-size: 14pt }
h3 { font-size: 12pt }
h4 { font-size: 11pt }
p, ul, ol, pre, blockquote, table { margin: 0 0 .7em }
ul, ol { padding-left: 1.5em }
li > p, li > ul, li > ol { margin: 0 }
li:has(> input), li:has(> p > input) { list-style: none; margin-left: -1.3em }
input { appearance: none; box-sizing: border-box; width: .85em; height: .85em; margin: 0 .45em 0 0; border: 1px solid #555; border-radius: 2px; vertical-align: -.05em; font: inherit }
input:checked::before { content: "✓"; display: block; margin-top: -.3em; font-size: .9em; line-height: 1.2 }
table { border-collapse: collapse }
th, td { padding: .3em .8em; border: 1px solid #c8c8c8; text-align: left; vertical-align: top }
th { background: #f4f4f4; -webkit-print-color-adjust: exact }
.facts th { background: none; font-weight: normal }
.facts tr > :first-child { color: #666; white-space: nowrap }
tr { break-inside: avoid }
pre { padding: .7em .9em; background: #f4f4f4; white-space: pre-wrap; -webkit-print-color-adjust: exact }
code { font: 9.5pt Menlo, monospace }
blockquote { padding-left: .9em; border-left: 3px solid #c8c8c8; color: #444 }
hr { margin: 1.2em 0; border: 0; border-top: 1px solid #c8c8c8 }
a { color: #0b57b7 }
.figure { display: block; break-inside: avoid }
.figure.center { text-align: center }
.figure.right { text-align: right }
.figure img { max-width: 100%; max-height: 220mm }
.caption { display: block; color: #666; font-size: 9.5pt }
</style>
"#;

fn with_extension(path: PathBuf, format: Format) -> PathBuf {
    let wanted = format.extension();
    let has_it = path
        .extension()
        .is_some_and(|kind| kind.eq_ignore_ascii_case(wanted));
    if has_it {
        return path;
    }
    let mut name = path.into_os_string();
    name.push(".");
    name.push(wanted);
    name.into()
}

fn shown_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}
