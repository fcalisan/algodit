//! Images: loading, selection, width, crop and caption.

use std::{path::PathBuf, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, ClipboardEntry, ClipboardItem, Context, CursorStyle, ElementId,
    ExternalPaths, Global, Image, ImageFormat, ImageSource, ImgResourceLoader, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, RenderImage, Role,
    Window, canvas, div, fill, outline, point, prelude::*, px, relative,
};
use image::{
    ExtendedColorType, ImageEncoder as _,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};
use serde_json::Value;

use super::{
    EditorEvent, EditorView,
    preview::{paint_part, visible_size},
};
use crate::document::{Align, Crop, Editor, ImageLook, Kind, Node};

/// Side of the handles.
const HANDLE: f32 = 10.0;
/// Smallest side (px) a crop can leave.
const LEAST_CROP: f32 = 16.0;

/// An image given to the editor. The application stores it, then calls
/// [`EditorView::insert_image`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageInput {
    /// Content of an image file.
    Bytes(Vec<u8>),
    /// An image file.
    File(PathBuf),
}

/// The selected image, for a toolbar.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedImage {
    /// Address of the image, without its look.
    pub name: String,
    /// Name of the image, shown when it cannot be.
    pub alt: String,
    /// Text under the image.
    pub caption: String,
    /// How it is shown.
    pub look: ImageLook,
    /// The crop is being changed.
    pub cropping: bool,
    /// The image could be read.
    pub loaded: bool,
}

/// State of an image file.
#[derive(Clone)]
pub(crate) enum Picture {
    Loading,
    Ready(Arc<RenderImage>),
    /// Its content changed: it stays on the screen until the new one is there.
    Outdated(Arc<RenderImage>),
    Broken,
}

impl Picture {
    fn shown(&self) -> Option<&Arc<RenderImage>> {
        match self {
            Self::Ready(picture) | Self::Outdated(picture) => Some(picture),
            Self::Loading | Self::Broken => None,
        }
    }

    fn outdate(&mut self) {
        *self = match std::mem::replace(self, Self::Loading) {
            Self::Ready(picture) => Self::Outdated(picture),
            Self::Broken => Self::Loading,
            other => other,
        };
    }
}

/// What a handle changes.
#[derive(Clone, Copy)]
enum Grip {
    /// The width, from the left or the right corner.
    Width { right: bool },
    /// The crop, see [`Crop::dragged`].
    Crop((i8, i8)),
}

#[derive(Clone, Copy)]
struct Drag {
    grip: Grip,
    /// Where the pointer was, and the crop at that time.
    from: Point<Pixels>,
    crop: Crop,
    /// Distance from the dragged edge to the pointer.
    beside: Pixels,
}

/// The selected image. The caret waits in the text after it.
pub(crate) struct ImageFocus {
    path: Vec<usize>,
    /// Look being changed, not in the document yet.
    draft: Option<ImageLook>,
    cropping: bool,
    drag: Option<Drag>,
    /// The caption is being typed: it is one step of the history.
    captioning: bool,
    /// The last click on the image was a single one, so the next can be the second of a pair. It
    /// is not when the first one closed the preview above the image.
    clicked: bool,
}

fn attr<'a>(node: &'a Node, key: &str) -> &'a str {
    node.attrs
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

/// `None` while the image is loading.
fn load(
    source: &ImageSource,
    window: &mut Window,
    cx: &mut App,
) -> Option<Option<Arc<RenderImage>>> {
    match source {
        ImageSource::Resource(resource) => window
            .use_asset::<ImgResourceLoader>(resource, cx)
            .map(Result::ok),
        ImageSource::Image(image) => image.clone().use_render_image(window, cx).map(Some),
        ImageSource::Render(picture) => Some(Some(picture.clone())),
        ImageSource::Custom(load) => load(window, cx).map(Result::ok),
    }
}

/// Whether the name of a file is that of an image.
fn is_image_file(path: &std::path::Path) -> bool {
    const KINDS: [&str; 10] = [
        "png", "jpg", "jpeg", "gif", "webp", "heic", "heif", "tif", "tiff", "bmp",
    ];
    path.extension()
        .and_then(|kind| kind.to_str())
        .is_some_and(|kind| KINDS.contains(&kind.to_ascii_lowercase().as_str()))
}

/// The images of the clipboard. Text wins over an image, but not over files: Finder also gives
/// their names as text.
pub(super) fn copied_images(item: &ClipboardItem) -> Vec<ImageInput> {
    let entries = item.entries();
    let files: Vec<ImageInput> = entries
        .iter()
        .filter_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) => Some(paths.paths()),
            _ => None,
        })
        .flatten()
        .filter(|path| is_image_file(path))
        .map(|path| ImageInput::File(path.clone()))
        .collect();
    let has_text = |entry: &ClipboardEntry| matches!(entry, ClipboardEntry::String(_));
    if !files.is_empty() || entries.iter().any(has_text) {
        return files;
    }
    entries
        .iter()
        .filter_map(|entry| match entry {
            ClipboardEntry::Image(image) => Some(ImageInput::Bytes(image.bytes().to_vec())),
            _ => None,
        })
        .collect()
}

/// The image last copied by an editor. Pasted in a document it keeps its address, size and caption;
/// the clipboard only holds its pixels.
struct CopiedImage {
    id: u64,
    markdown: String,
}

impl Global for CopiedImage {}

/// PNG of the part of a BGRA image of `width` pixels that is shown.
fn shown_png(pixels: &[u8], width: usize, shown: Crop) -> Option<Vec<u8>> {
    let row = width.checked_mul(4).filter(|bytes| *bytes > 0)?;
    let rows: Vec<&[u8]> = pixels.chunks_exact(row).collect();
    let (x, y) = shown.pixels(width, rows.len());
    let size = (u32::try_from(x.len()).ok()?, u32::try_from(y.len()).ok()?);
    let mut kept = Vec::with_capacity(x.len() * y.len() * 4);
    for row in rows.get(y)? {
        for [blue, green, red, alpha] in row[x.start * 4..x.end * 4].as_chunks().0 {
            kept.extend([red, green, blue, alpha]);
        }
    }
    let mut png = Vec::new();
    PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Adaptive)
        .write_image(&kept, size.0, size.1, ExtendedColorType::Rgba8)
        .ok()?;
    Some(png)
}

impl EditorView {
    // --- Loading ---

    /// Starts loading the new images of the document and takes those that arrived.
    pub(crate) fn load_images(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A drawing is made for the scale of the screen.
        if self.scale != window.scale_factor() {
            self.scale = window.scale_factor();
            self.pictures.values_mut().for_each(Picture::outdate);
        }
        let revision = self.editor.revision();
        if self.pictures_at != Some(revision) {
            self.pictures_at = Some(revision);
            for name in self.editor.image_names() {
                self.pictures.entry(name).or_insert(Picture::Loading);
            }
        }
        let loading = |(name, picture): (&String, &Picture)| {
            matches!(picture, Picture::Loading | Picture::Outdated(_)).then(|| name.clone())
        };
        let names: Vec<String> = self.pictures.iter().filter_map(loading).collect();
        for name in names {
            let picture = match self.resolve_image(&name) {
                None => Picture::Broken,
                Some(source) => match load(&source, window, cx) {
                    None => continue,
                    Some(None) => Picture::Broken,
                    Some(Some(picture)) => Picture::Ready(picture),
                },
            };
            let new = picture.shown().cloned();
            let old = self.pictures.insert(name, picture);
            let old = old.as_ref().and_then(Picture::shown).cloned();
            if let Some(old) = old.filter(|old| new.is_none_or(|new| !Arc::ptr_eq(old, &new))) {
                cx.drop_image(old, Some(window));
            }
            // The block is no longer as high as its marker.
            self.heights.borrow_mut().clear();
        }
    }

    /// Addresses of the images of the document.
    #[must_use]
    pub fn image_names(&self) -> Vec<String> {
        self.editor.image_names()
    }

    /// Asks the resolver again for the image at the address `name`: its content changed.
    pub fn reload_image(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(picture) = self.pictures.get_mut(name) {
            picture.outdate();
            cx.notify();
        }
    }

    /// Frees the decoded images: GPUI would keep them until the application quits.
    pub(super) fn drop_images(&mut self, cx: &mut App) {
        for (name, picture) in std::mem::take(&mut self.pictures) {
            if let Some(source) = self.resolve_image(&name) {
                source.remove_asset(cx);
            }
            if let Some(picture) = picture.shown() {
                cx.drop_image(picture.clone(), None);
            }
        }
    }

    // --- Selection ---

    /// The selected image, if any.
    #[must_use]
    pub fn selected_image(&self) -> Option<SelectedImage> {
        let focus = self.image.as_ref()?;
        let (node, saved) = self.focused_image()?;
        Some(SelectedImage {
            name: ImageLook::read(attr(node, "src")).0.to_owned(),
            alt: attr(node, "alt").to_owned(),
            caption: attr(node, "title").to_owned(),
            look: focus.draft.unwrap_or(saved),
            cropping: focus.cropping,
            loaded: self.selected_picture().is_some(),
        })
    }

    pub(super) fn selected_picture(&self) -> Option<Arc<RenderImage>> {
        let name = ImageLook::read(attr(self.focused_image()?.0, "src")).0;
        self.pictures.get(name)?.shown().cloned()
    }

    fn focused_image(&self) -> Option<(&Node, ImageLook)> {
        let node = self.editor.image(&self.image.as_ref()?.path)?;
        Some((node, ImageLook::read(attr(node, "src")).1))
    }

    fn focus_image(&mut self, path: Vec<usize>) {
        self.image = Some(ImageFocus {
            path,
            draft: None,
            cropping: false,
            drag: None,
            captioning: false,
            clicked: false,
        });
        self.image_box.set(Bounds::default());
        self.selecting = false;
        self.reveal_caret = false;
    }

    fn select_image(&mut self, path: Vec<usize>, reveal: bool, cx: &mut Context<Self>) {
        self.nav(cx, |editor| editor.leave_image(&path, true));
        self.focus_image(path);
        self.reveal_image = reveal;
    }

    /// Selects the image next to the caret, when the caret cannot go further in its block.
    pub(super) fn select_image_beside(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        let beside = self.editor.image_beside_caret(forward);
        let found = self.image.is_none() && beside.is_some();
        if let Some(path) = beside.filter(|_| found) {
            self.select_image(path, true, cx);
        }
        found
    }

    /// Unselects the image, keeping the crop being made, and returns its path.
    pub(super) fn take_image(&mut self, cx: &mut Context<Self>) -> Option<Vec<usize>> {
        self.finish_crop(true, cx);
        self.image.take().map(|focus| focus.path)
    }

    /// Moves the caret from the selected image to the text around it.
    pub(super) fn step_from_image(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        let Some(path) = self.take_image(cx) else {
            return false;
        };
        self.edit(cx, |editor| editor.leave_image(&path, forward));
        true
    }

    /// Text given while an image is selected goes to a line of its own, after the image.
    pub(super) fn write_after_image(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(path) = self.take_image(cx) else {
            return false;
        };
        self.edit(cx, |editor| editor.write_after_image(&path));
        true
    }

    /// Escape: gives up the crop, then the selection.
    pub(super) fn cancel_image(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(focus) = &self.image else {
            return false;
        };
        if focus.cropping {
            self.finish_crop(false, cx);
        } else {
            self.image = None;
            cx.notify();
        }
        true
    }

    /// Undo and redo keep the image selected if it is still there.
    pub(super) fn travel(&mut self, cx: &mut Context<Self>, run: impl FnOnce(&mut Editor)) {
        let selected = self.image.take().and_then(|focus| {
            let name = self.image_name(&focus.path)?;
            Some((focus.path, name))
        });
        self.edit(cx, run);
        if let Some((path, name)) = selected
            && self.image_name(&path) == Some(name)
        {
            self.focus_image(path);
        }
    }

    /// Puts the shown part of the selected image on the clipboard, as an image. `false` when there
    /// is none, or when it could not be read.
    pub fn copy_image(&mut self, cx: &mut Context<Self>) -> bool {
        let (Some(markdown), Some(picture), Some(image), None) = (
            self.image_markdown(),
            self.selected_picture(),
            self.selected_image(),
            &self.clipboard_writer,
        ) else {
            return false;
        };
        // A large photo takes a moment. The window may be closed meanwhile.
        let png = cx.background_spawn(async move {
            let width = usize::try_from(picture.size(0).width.0).ok()?;
            shown_png(picture.as_bytes(0)?, width, image.look.crop)
        });
        cx.spawn(async move |_, cx| {
            let Some(png) = png.await else {
                return;
            };
            cx.update(|cx| {
                let image = Image::from_bytes(ImageFormat::Png, png);
                cx.set_global(CopiedImage {
                    id: image.id(),
                    markdown,
                });
                cx.write_to_clipboard(ClipboardItem::new_image(&image));
            });
        })
        .detach();
        true
    }

    /// Markdown of the image on the clipboard, if an editor put it there.
    pub(super) fn copied_image(&self, item: &ClipboardItem, cx: &App) -> Option<String> {
        let copied = cx.try_global::<CopiedImage>()?;
        let [ClipboardEntry::Image(image)] = item.entries() else {
            return None;
        };
        (self.offers_images && image.id() == copied.id).then(|| copied.markdown.clone())
    }

    /// Markdown of the selected image, to copy it.
    pub(super) fn image_markdown(&self) -> Option<String> {
        let mut doc = Node::new(Kind::Doc);
        doc.content.push(self.focused_image()?.0.clone());
        Some(doc.to_markdown())
    }

    fn image_name(&self, path: &[usize]) -> Option<String> {
        let node = self.editor.image(path)?;
        Some(ImageLook::read(attr(node, "src")).0.to_owned())
    }

    /// Scrolls the image that was just selected into view, once its size is known.
    pub(crate) fn reveal_image_now(&mut self) -> bool {
        let image = self.image_box.get();
        if !self.reveal_image || self.image.is_none() || image.size.height <= px(0.0) {
            return false;
        }
        self.reveal_image = false;
        let view = self.scroll.bounds();
        let margin = px(HANDLE);
        let offset = self.scroll.offset();
        let mut y = offset.y;
        if image.top() < view.top() + margin || image.size.height + margin * 2.0 > view.size.height
        {
            y += view.top() + margin - image.top();
        } else if image.bottom() > view.bottom() - margin {
            y -= image.bottom() - (view.bottom() - margin);
        }
        let y = y.clamp(-self.scroll.max_offset().y, px(0.0));
        self.scroll.set_offset(point(offset.x, y));
        y != offset.y
    }

    // --- Changes ---

    /// Runs a change that keeps the image selected.
    fn change(&mut self, cx: &mut Context<Self>, run: impl FnOnce(&mut Editor, &[usize])) {
        let Some(focus) = self.image.take() else {
            return;
        };
        let before = self.editor.revision();
        run(&mut self.editor, &focus.path);
        if self.editor.revision() != before {
            self.changed(cx);
            self.reveal_caret = false;
        }
        self.image = Some(focus);
        cx.notify();
    }

    /// Inserts an image after the selected image or the block of the caret, and selects it.
    pub fn insert_image(&mut self, src: &str, alt: &str, cx: &mut Context<Self>) {
        let after = self.take_image(cx).map(|path| path[0]);
        let path = self.editor.insert_image(src, alt, after);
        self.marked = None;
        self.changed(cx);
        self.focus_image(path);
        self.reveal_image = true;
    }

    /// Adds an image with a caption at the end. Neither the caret nor the view moves.
    pub fn append_image(&mut self, src: &str, caption: &str, cx: &mut Context<Self>) {
        self.editor.append_image(src, caption);
        self.changed(cx);
        self.reveal_caret = false;
    }

    /// Changes how the selected image is shown.
    pub fn change_image(&mut self, change: impl FnOnce(&mut ImageLook), cx: &mut Context<Self>) {
        let Some((_, saved)) = self.focused_image() else {
            return;
        };
        let mut look = saved;
        change(&mut look);
        if let Some(focus) = &mut self.image {
            focus.captioning = false;
        }
        self.change(cx, |editor, path| {
            let src = editor.image(path).map(|node| attr(node, "src").to_owned());
            if let Some(src) = src {
                let name = ImageLook::read(&src).0;
                editor.set_image_attr(path, "src", &look.write(name), true);
            }
        });
    }

    /// Sets the text under the selected image.
    pub fn set_image_caption(&mut self, caption: &str, cx: &mut Context<Self>) {
        let known = self.focused_image().map(|(node, _)| attr(node, "title"));
        if known.is_none_or(|known| known == caption) {
            return;
        }
        let first = self
            .image
            .as_mut()
            .is_some_and(|focus| !std::mem::replace(&mut focus.captioning, true));
        self.change(cx, |editor, path| {
            editor.set_image_attr(path, "title", caption, first);
        });
    }

    /// Removes the selected image.
    pub fn remove_image(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(focus) = self.image.take() else {
            return false;
        };
        self.edit(cx, |editor| editor.remove_image(&focus.path));
        true
    }

    // --- Crop ---

    /// Shows the whole selected image with handles around its visible part.
    pub fn start_crop(&mut self, cx: &mut Context<Self>) {
        let Some(selected) = self.selected_image().filter(|image| image.loaded) else {
            return;
        };
        if let Some(focus) = &mut self.image {
            focus.draft = Some(selected.look);
            focus.cropping = true;
        }
        cx.notify();
    }

    /// Makes the whole image visible again; still to be applied.
    pub fn reset_crop(&mut self, cx: &mut Context<Self>) {
        if let Some(draft) = self.image.as_mut().and_then(|focus| focus.draft.as_mut()) {
            draft.crop = Crop::FULL;
            cx.notify();
        }
    }

    /// Ends the crop. The visible part keeps its scale.
    pub fn finish_crop(&mut self, apply: bool, cx: &mut Context<Self>) {
        let Some(focus) = self.image.as_mut().filter(|focus| focus.cropping) else {
            return;
        };
        focus.cropping = false;
        focus.drag = None;
        let draft = focus.draft.take();
        if let Some(draft) = draft.filter(|_| apply) {
            self.change_image(|look| look.recrop(draft.crop), cx);
        }
        cx.notify();
    }

    // --- Mouse ---

    fn on_image_down(
        &mut self,
        path: &[usize],
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        window.focus(&self.focus_handle, cx);
        self.close_menus();
        let same = self.image.as_ref().is_some_and(|focus| focus.path == path);
        if !same {
            self.take_image(cx);
            // Applying the crop of another image keeps every path.
            self.select_image(path.to_vec(), false, cx);
        } else if let Some(draft) = self.crop_draft() {
            let image = self.image_box.get();
            let at = event.position - image.origin;
            let (x, y) = (at.x / image.size.width, at.y / image.size.height);
            let crop = draft.crop;
            if (crop.left..crop.right).contains(&x) && (crop.top..crop.bottom).contains(&y) {
                self.start_drag(Grip::Crop((0, 0)), event.position, cx);
            }
            return;
        }
        let Some(focus) = &mut self.image else { return };
        let second = std::mem::replace(&mut focus.clicked, event.click_count == 1);
        if second && event.click_count == 2 && self.selected_picture().is_some() {
            cx.emit(EditorEvent::ImageOpened);
        }
    }

    fn crop_draft(&self) -> Option<ImageLook> {
        let focus = self.image.as_ref().filter(|focus| focus.cropping)?;
        focus.draft
    }

    fn start_drag(&mut self, grip: Grip, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(look) = self.selected_image().map(|image| image.look) else {
            return;
        };
        let image = self.image_box.get();
        let beside = match grip {
            Grip::Width { right: true } => at.x - image.right(),
            Grip::Width { right: false } => at.x - image.left(),
            Grip::Crop(_) => px(0.0),
        };
        if let Some(focus) = &mut self.image {
            focus.drag = Some(Drag {
                grip,
                from: at,
                crop: look.crop,
                beside,
            });
        }
        cx.notify();
    }

    fn drag_to(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (image, row) = (self.image_box.get(), self.image_row.get());
        let Some((_, saved)) = self.focused_image() else {
            return;
        };
        let Some(focus) = &mut self.image else { return };
        let Some(drag) = focus.drag else { return };
        if image.is_empty() || row.is_empty() {
            return;
        }
        let mut look = focus.draft.unwrap_or(saved);
        match drag.grip {
            Grip::Width { .. } => {
                let x = (at.x - drag.beside - row.left()) / row.size.width;
                look.width = Some(look.align.width_at(x));
            }
            Grip::Crop(grip) => {
                let by = at - drag.from;
                let least = |side: Pixels| (px(LEAST_CROP) / side).clamp(0.01, 1.0);
                look.crop = drag.crop.dragged(
                    grip,
                    (by.x / image.size.width, by.y / image.size.height),
                    (least(image.size.width), least(image.size.height)),
                );
            }
        }
        focus.draft = Some(look);
        cx.notify();
    }

    fn end_drag(&mut self, cx: &mut Context<Self>) {
        let Some(focus) = &mut self.image else { return };
        focus.drag = None;
        if !focus.cropping
            && let Some(draft) = focus.draft.take()
        {
            self.change_image(|look| *look = draft, cx);
        }
        cx.notify();
    }

    pub(crate) fn on_drop_files(
        &mut self,
        files: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        self.take_image(cx);
        if let Some(pos) = self.hit_test(window.mouse_position()) {
            self.nav(cx, |editor| editor.move_to(pos, false));
        }
        let files = files.paths().iter().cloned().map(ImageInput::File);
        cx.emit(EditorEvent::ImagesGiven(files.collect()));
    }

    // --- Rendering ---

    /// An image with its caption and, once selected, its handles. An image that cannot be shown
    /// is a `[resim: name]` marker.
    pub(crate) fn image_block(&self, node: &Node, cx: &mut Context<Self>) -> AnyElement {
        let path = self.editor.path_to(node).unwrap_or_default();
        let (name, saved) = ImageLook::read(attr(node, "src"));
        let focus = self.image.as_ref().filter(|focus| focus.path == path);
        let look = focus.and_then(|focus| focus.draft).unwrap_or(saved);
        let cropping = focus.is_some_and(|focus| focus.cropping);
        let (alt, caption) = (attr(node, "alt"), attr(node, "title"));
        let theme = &self.theme;

        let id = path.iter().map(|index| format!("-{index}"));
        let frame = div()
            .id(ElementId::Name(
                format!("gpui-editor-image{}", id.collect::<String>()).into(),
            ))
            .role(Role::Image)
            .aria_label(if caption.is_empty() { alt } else { caption }.to_owned())
            .flex_none()
            .max_w_full()
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, event, window, cx| {
                    view.on_image_down(&path, event, window, cx);
                }),
            );
        let frame = match self.pictures.get(name).and_then(Picture::shown) {
            Some(picture) => {
                let shown = if cropping { Crop::FULL } else { look.crop };
                let part = visible_size(picture, shown);
                let frame = match look.width {
                    Some(width) => {
                        // While cropping, `width` still belongs to the saved crop.
                        let wider = shown.width() / saved.crop.width();
                        frame.w(relative((width / 100.0 * wider).min(1.0)))
                    }
                    // One pixel of the image on one pixel of the screen.
                    None => frame.w(px(part.width / self.scale)),
                };
                let picture = self.picture(picture.clone(), shown, focus);
                frame.child(
                    div()
                        .relative()
                        .w_full()
                        .child(picture.w_full().aspect_ratio(part.width / part.height))
                        .children(focus.map(|_| self.handles(look, cropping, cx))),
                )
            }
            _ => {
                let marker = if alt.is_empty() {
                    format!("[{}]", self.labels.image)
                } else {
                    format!("[{}: {alt}]", self.labels.image)
                };
                let marker = div().text_color(theme.muted).child(marker);
                frame.child(match focus {
                    Some(_) => marker.bg(theme.active).text_color(theme.active_text),
                    None => marker,
                })
            }
        };
        let frame = frame.when(!caption.is_empty(), |frame| {
            frame.child(
                div()
                    .w_full()
                    .pt(px(4.0))
                    .text_center()
                    .text_size(theme.font_size * 0.9)
                    .line_height(theme.line_height * 0.9)
                    .text_color(theme.muted)
                    .child(caption.to_owned()),
            )
        });

        let row = self.image_row.clone();
        let measure = canvas(move |bounds, _, _| row.set(bounds), |_, (), _, _| {});
        div()
            .relative()
            .w_full()
            .flex()
            .map(|this| match look.align {
                Align::Left => this.justify_start(),
                Align::Center => this.justify_center(),
                Align::Right => this.justify_end(),
            })
            .children(focus.map(|_| measure.absolute().size_full()))
            .child(frame)
            .into_any_element()
    }

    /// The `shown` part of the picture. While cropping, what the crop hides is faded.
    fn picture(
        &self,
        picture: Arc<RenderImage>,
        shown: Crop,
        focus: Option<&ImageFocus>,
    ) -> gpui::Canvas<()> {
        let selected = focus.is_some();
        let crop = focus
            .filter(|focus| focus.cropping)
            .and_then(|focus| focus.draft)
            .map(|draft| draft.crop);
        let dragged = focus.is_some_and(|focus| focus.drag.is_some());
        let (accent, veil) = (self.theme.active, self.theme.background.opacity(0.7));
        let image_box = self.image_box.clone();
        let view = self.this.clone();
        canvas(
            move |bounds, _, _| {
                if selected {
                    image_box.set(bounds);
                }
            },
            move |bounds, (), window, _| {
                paint_part(picture, shown, bounds, window);
                if let Some(crop) = crop {
                    let at = |x: f32, y: f32| {
                        bounds.origin + point(bounds.size.width * x, bounds.size.height * y)
                    };
                    for (from, to) in [
                        (at(0.0, 0.0), at(1.0, crop.top)),
                        (at(0.0, crop.bottom), at(1.0, 1.0)),
                        (at(0.0, crop.top), at(crop.left, crop.bottom)),
                        (at(crop.right, crop.top), at(1.0, crop.bottom)),
                    ] {
                        window.paint_quad(fill(Bounds::from_corners(from, to), veil));
                    }
                    let kept =
                        Bounds::from_corners(at(crop.left, crop.top), at(crop.right, crop.bottom));
                    window.paint_quad(outline(kept, accent, gpui::BorderStyle::Dashed));
                } else if selected {
                    window.paint_quad(outline(bounds, accent, gpui::BorderStyle::Solid));
                }
                if dragged {
                    follow_drag(&view, window);
                }
            },
        )
    }

    /// Handles of the selected image: its free lower corners, or the edges of the crop.
    fn handles(&self, look: ImageLook, cropping: bool, cx: &mut Context<Self>) -> AnyElement {
        let crop = look.crop;
        let grips: Vec<(Grip, (f32, f32), CursorStyle)> = if cropping {
            let edge = |side: i8, low: f32, high: f32| match side {
                -1 => low,
                1 => high,
                _ => f32::midpoint(low, high),
            };
            (-1..=1)
                .flat_map(|x| (-1..=1).map(move |y| (x, y)))
                .filter(|side| *side != (0, 0))
                .map(|(x, y)| {
                    let at = (
                        edge(x, crop.left, crop.right),
                        edge(y, crop.top, crop.bottom),
                    );
                    let cursor = match x * y {
                        1 => CursorStyle::ResizeUpLeftDownRight,
                        -1 => CursorStyle::ResizeUpRightDownLeft,
                        _ if x == 0 => CursorStyle::ResizeUpDown,
                        _ => CursorStyle::ResizeLeftRight,
                    };
                    (Grip::Crop((x, y)), at, cursor)
                })
                .collect()
        } else {
            let left = (
                Grip::Width { right: false },
                (0.0, 1.0),
                CursorStyle::ResizeUpRightDownLeft,
            );
            let right = (
                Grip::Width { right: true },
                (1.0, 1.0),
                CursorStyle::ResizeUpLeftDownRight,
            );
            match look.align {
                Align::Left => vec![right],
                Align::Center => vec![left, right],
                Align::Right => vec![left],
            }
        };
        let theme = &self.theme;
        let handles = grips.into_iter().map(|(grip, (x, y), cursor)| {
            div()
                .absolute()
                .left(relative(x))
                .top(relative(y))
                .ml(px(-HANDLE / 2.0))
                .mt(px(-HANDLE / 2.0))
                .size(px(HANDLE))
                .bg(theme.active)
                .border_1()
                .border_color(theme.background)
                .cursor(cursor)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |view, event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        window.focus(&view.focus_handle, cx);
                        view.start_drag(grip, event.position, cx);
                    }),
                )
        });
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .children(handles)
            .into_any_element()
    }
}

/// Follows the pointer wherever it goes in the window until the button is released.
fn follow_drag(view: &gpui::WeakEntity<EditorView>, window: &mut Window) {
    let (moved, released) = (view.clone(), view.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase.capture() {
            moved
                .update(cx, |view, cx| {
                    if event.pressed_button == Some(MouseButton::Left) {
                        view.drag_to(event.position, cx);
                    } else {
                        view.end_drag(cx);
                    }
                })
                .ok();
        }
    });
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase.capture() && event.button == MouseButton::Left {
            released.update(cx, |view, cx| view.end_drag(cx)).ok();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{Crop, shown_png};

    /// Genişlik, yükseklik ve RGBA pikseller.
    fn read(png: &[u8]) -> (u32, u32, Vec<u8>) {
        let image = image::load_from_memory(png).unwrap().into_rgba8();
        (image.width(), image.height(), image.into_raw())
    }

    #[test]
    fn kopyalanan_resim_gorunen_parcadir() {
        // 4×2 piksel; mavi kanal sütunu, yeşil satırı söyler.
        let pixels: Vec<u8> = (0..2)
            .flat_map(|y| (0..4).flat_map(move |x| [x, y, 9, 255]))
            .collect();
        let (width, height, all) = read(&shown_png(&pixels, 4, Crop::FULL).unwrap());
        assert_eq!((width, height, &all[..4]), (4, 2, &[9, 0, 0, 255][..]));

        let corner = Crop {
            left: 0.5,
            top: 0.5,
            ..Crop::FULL
        };
        let (width, height, part) = read(&shown_png(&pixels, 4, corner).unwrap());
        assert_eq!((width, height), (2, 1));
        assert_eq!(part, [9, 1, 2, 255, 9, 1, 3, 255]);
    }

    #[test]
    fn en_dar_kirpmada_da_piksel_kalir() {
        let pixels = [7; 2 * 2 * 4];
        let sliver = Crop {
            left: 0.99,
            top: 0.99,
            ..Crop::FULL
        };
        let (width, height, _) = read(&shown_png(&pixels, 2, sliver).unwrap());
        assert_eq!((width, height), (1, 1));
        assert!(shown_png(&[], 2, Crop::FULL).is_none());
        assert!(shown_png(&pixels, 0, Crop::FULL).is_none());
    }
}
