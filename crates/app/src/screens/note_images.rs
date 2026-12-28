//! Notlardaki resimler: seçme, saklama, alt yazı.

use std::path::Path;

use algodit_core::images;
use algodit_editor::{EditorView, ImageInput};
use gpui_kit::{
    AppContext as _, Context, Entity, Focusable as _, PathPromptOptions, Window,
    component::input::InputEvent,
};

use super::{Shell, overlay::Slot};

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
