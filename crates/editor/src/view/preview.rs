//! The selected image, shown large by the application.

use std::sync::Arc;

use gpui::{
    Bounds, Corners, IntoElement, Pixels, RenderImage, Size, Window, canvas, point, prelude::*,
    size,
};

use super::EditorView;
use crate::document::Crop;

/// What the document shows of an image, see [`EditorView::image_preview`].
#[derive(Clone)]
pub struct ImagePreview {
    /// Text under the image, or its name.
    pub name: String,
    pub(super) picture: Arc<RenderImage>,
    pub(super) crop: Crop,
}

impl ImagePreview {
    /// The image, as large as its container allows.
    pub fn element(&self) -> impl IntoElement + use<> {
        let (picture, crop) = (self.picture.clone(), self.crop);
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let part = visible_size(&picture, crop);
                paint_part(picture, crop, fitted(part, bounds), window);
            },
        )
        .size_full()
    }
}

impl EditorView {
    /// The selected image, to show it large. `None` while it cannot be shown.
    #[must_use]
    pub fn image_preview(&self) -> Option<ImagePreview> {
        let (picture, image) = (self.selected_picture()?, self.selected_image()?);
        Some(ImagePreview {
            name: if image.caption.is_empty() {
                image.alt
            } else {
                image.caption
            },
            picture,
            crop: image.look.crop,
        })
    }
}

/// Size (in pixels of the image) of its `shown` part.
pub(super) fn visible_size(picture: &RenderImage, shown: Crop) -> Size<f32> {
    let pixels = picture.size(0).map(|side| side.0.max(1) as f32);
    size(pixels.width * shown.width(), pixels.height * shown.height())
}

/// The largest bounds with the proportions of `part`, in the middle of `bounds`.
fn fitted(part: Size<f32>, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    let scale = (bounds.size.width / part.width).min(bounds.size.height / part.height);
    Bounds::centered_at(
        bounds.center(),
        size(scale * part.width, scale * part.height),
    )
}

/// Paints the `shown` part of the picture over the whole `bounds`.
pub(super) fn paint_part(
    picture: Arc<RenderImage>,
    shown: Crop,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let whole = size(
        bounds.size.width / shown.width(),
        bounds.size.height / shown.height(),
    );
    let origin = bounds.origin - point(whole.width * shown.left, whole.height * shown.top);
    window
        .paint_image(
            bounds,
            Bounds::new(origin, whole),
            Corners::default(),
            picture,
            0,
            false,
        )
        .ok();
}
