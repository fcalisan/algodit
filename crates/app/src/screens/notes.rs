//! İşin, fikrin ve kasa kaydının paylaştığı başlık kutusu ve not editörü.

use algodit_core::{drawing, images};
use algodit_editor::{EditorView, document::Node};
use gpui_kit::{
    AnyElement, App, AppContext as _, Entity, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Styled as _, TestSupportExt as _, component::input::InputState, div, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{checkbox_face, text_field},
        sketch::sketch_source,
        table_menu::{OpenMenu, table_items},
    },
    model::Model,
    theme::{ActiveSkin as _, Lettering as _},
};

/// Not editörü. `drawings` verilmezse resim de şema da yoktur: nottaki hiçbir
/// resim adresi okunmaz.
pub(super) fn note_view(
    note: &str,
    drawings: Option<&Entity<Model>>,
    cx: &mut App,
) -> Entity<EditorView> {
    let model = drawings.cloned();
    let images = model.is_some();
    if let Some(model) = &model {
        model.update(cx, |model, cx| {
            for id in drawing::ids_in(note) {
                model.read_drawing(id, cx);
            }
        });
    }
    let note = Node::from_markdown(note);
    cx.new(|cx| {
        let mut editor = EditorView::new(note, cx.skin().editor(), cx);
        editor.set_accessible_label("Notlar", cx);
        editor.set_placeholder("Notlar. Blok eklemek için / yaz.", cx);
        editor.set_image_resolver(
            move |src| match drawing::id_of(src) {
                Some(id) => Some(sketch_source(id, model.as_ref()?)),
                None => images.then(|| images::path(src))?.map(Into::into),
            },
            cx,
        );
        editor.offer_images(images, cx);
        editor.set_checkbox(
            |checked, cx| checkbox_face(checked, cx).into_any_element(),
            cx,
        );
        editor
    })
}

pub(super) fn title_field(input: &Entity<InputState>, cx: &App) -> AnyElement {
    text_field(input, "Başlık", cx)
        .flex_none()
        .strong(cx.skin())
        .into_any_element()
}

/// Araç çubuğu ve altında not. Tabloya sağ tıklanınca `open_menu` onun menüsünü açar.
pub(super) fn note_field(
    editor: &Entity<EditorView>,
    toolbar: AnyElement,
    open_menu: OpenMenu,
    cx: &App,
) -> AnyElement {
    let roles = cx.skin().roles;
    let noted = editor.clone();
    let notes = div()
        .id("notlar")
        .flex_1()
        .min_h_0()
        .p(px(2.))
        .bg(roles.field)
        .sunken(&roles)
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            if noted.update(cx, |editor, cx| editor.enter_cell(event.position, cx)) {
                cx.stop_propagation();
                open_menu(table_items(&noted, cx), event.position, window, cx);
            }
        })
        .child(editor.clone())
        .test_support();
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(toolbar)
        .child(notes)
        .into_any_element()
}

/// Nottaki bağlantı yalnızca tarayıcıda ya da postada açılır; dosya ve program açmaz.
pub(super) fn is_web_link(url: &str) -> bool {
    ["https://", "http://", "mailto:"]
        .iter()
        .any(|scheme| url.starts_with(scheme))
}
