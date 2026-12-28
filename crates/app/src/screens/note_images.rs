//! Notlardaki resimler: seçme, saklama, alt yazı, önizleme.

use std::path::Path;

use algodit_core::images;
use algodit_editor::{EditorView, ImageInput, ImagePreview};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent, ParentElement as _,
    PathPromptOptions, Styled as _, TestSupportExt as _, Window, base::FocusTrapElement as _,
    component::input::InputEvent, div, px,
};

use super::{Shell, overlay::Slot};
use crate::{
    components::{bevel::Bevel as _, window_frame::child_window},
    theme::ActiveSkin as _,
};

pub(super) struct Preview {
    image: ImagePreview,
    /// Odak notta kalsaydı `⌫` önizlemenin altındaki resmi silerdi.
    focus: FocusHandle,
}

impl Shell {
    /// Dosya penceresini açar ve seçilen resimleri nota ekler.
    pub(super) fn pick_images(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Ekle".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let images = paths.into_iter().map(ImageInput::File).collect();
            this.update_in(cx, |this, window, cx| this.add_images(images, window, cx))
                .ok();
        })
        .detach();
    }

    /// Resimleri saklar, sonra adreslerini nota yazar.
    pub(super) fn add_images(
        &mut self,
        images: Vec<ImageInput>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.note_editor().map(Entity::downgrade) else {
            return;
        };
        if let Some(overlay) = &mut self.overlay {
            overlay.problem = None;
        }
        let storing =
            cx.background_spawn(async move { images.iter().map(store).collect::<Vec<_>>() });
        cx.spawn_in(window, async move |this, cx| {
            for stored in storing.await {
                match stored {
                    Ok((src, name)) => editor
                        .update(cx, |editor, cx| editor.insert_image(&src, &name, cx))
                        .ok(),
                    Err(error) => this
                        .update(cx, |this, cx| this.report(error.to_string(), cx))
                        .ok(),
                };
            }
        })
        .detach();
    }

    pub(super) fn note_editor(&self) -> Option<&Entity<EditorView>> {
        self.overlay.as_ref()?.body.as_ref()
    }

    /// Alt yazı kutusunu seçili resme göre doldurur. Yazılmakta olan kutuya dokunmaz.
    pub(super) fn sync_caption(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(image) = self
            .note_editor()
            .and_then(|editor| editor.read(cx).selected_image())
        else {
            return;
        };
        let input = self.line(Slot::Caption, String::new(), "Alt yazı", window, cx);
        let writing = input.read(cx).focus_handle(cx).is_focused(window);
        if !writing && input.read(cx).value() != image.caption {
            input.update(cx, |input, cx| input.set_value(image.caption, window, cx));
        }
    }

    pub(super) fn on_caption(
        &mut self,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.note_editor().cloned() else {
            return;
        };
        match event {
            InputEvent::Change => {
                let input = self.overlay.as_ref().and_then(|o| o.input(Slot::Caption));
                if let Some(input) = input {
                    let caption = input.read(cx).value();
                    editor.update(cx, |editor, cx| editor.set_image_caption(&caption, cx));
                }
            }
            InputEvent::PressEnter { .. } => {
                editor.update(cx, |editor, cx| editor.focus(window, cx));
            }
            InputEvent::Focus | InputEvent::Blur => {}
        }
    }

    /// Çift tıklanan resmi büyük gösterir.
    pub(super) fn open_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let image = self
            .note_editor()
            .and_then(|editor| editor.read(cx).image_preview());
        let (Some(image), Some(overlay)) = (image, &mut self.overlay) else {
            return;
        };
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        overlay.preview = Some(Preview { image, focus });
        cx.notify();
    }

    /// Önizlemeyi kapatıp nota döner; resim seçili kalır. Önizleme yoksa `false`.
    pub(super) fn close_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let preview = self.overlay.as_mut().and_then(|o| o.preview.take());
        if preview.is_none() {
            return false;
        }
        if let Some(editor) = self.note_editor().cloned() {
            editor.update(cx, |editor, cx| editor.focus(window, cx));
        }
        cx.notify();
        true
    }

    /// Resim, pencereye sığan en büyük boyda.
    pub(super) fn preview_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Preview { image, focus } = self.overlay.as_ref()?.preview.as_ref()?;
        let roles = cx.skin().roles;
        let title = if image.name.is_empty() {
            "Resim".to_owned()
        } else {
            image.name.clone()
        };
        let shell = cx.entity();
        let picture = div()
            .id("onizleme-resmi")
            .flex_1()
            .min_h_0()
            .mt(px(4.))
            .p(px(2.))
            .bg(roles.field)
            .sunken(&roles)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    // Açan çift tıklamanın fazladan basışı kapatmasın.
                    if event.click_count == 1 {
                        this.close_preview(window, cx);
                    }
                }),
            )
            .child(image.element())
            .test_support();
        let layer = child_window(title, cx, move |window, cx| {
            shell.update(cx, |this, cx| {
                this.close_preview(window, cx);
            });
        })
        .absolute()
        .inset_0()
        .occlude()
        .child(picture)
        .focus_trap("onizleme", focus);
        Some(layer.into_any_element())
    }
}

/// Resmin adresi ve adı.
fn store(image: &ImageInput) -> Result<(String, String), images::Error> {
    match image {
        ImageInput::Bytes(bytes) => Ok((images::store(bytes)?, String::new())),
        ImageInput::File(path) => Ok((images::store_file(path)?, file_name(path))),
    }
}

fn file_name(path: &Path) -> String {
    path.file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
