//! Seçili resmin araçları. Not araçlarının yerine geçer. Şema da nottaki bir
//! resimdir; onun bir de `Düzenle` düğmesi vardır.

use algodit_editor::{
    EditorView, SelectedImage,
    document::{Align, ImageLook},
};
use gpui_kit::{
    AnyElement, App, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, component::input::InputState, div, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, text_field},
        note_toolbar::tool_button,
        pixel::pattern,
    },
    theme::ActiveSkin as _,
};

const LEFT: [&str; 11] = [
    "XXXXXXXXXXXXXX",
    "..............",
    "XXXXXXX.......",
    "X.....X.......",
    "X.....X.......",
    "X.....X.......",
    "X.....X.......",
    "X.....X.......",
    "XXXXXXX.......",
    "..............",
    "XXXXXXXXXXXXXX",
];
const CENTER: [&str; 11] = [
    "XXXXXXXXXXXXXX",
    "..............",
    "...XXXXXXXX...",
    "...X......X...",
    "...X......X...",
    "...X......X...",
    "...X......X...",
    "...X......X...",
    "...XXXXXXXX...",
    "..............",
    "XXXXXXXXXXXXXX",
];
const RIGHT: [&str; 11] = [
    "XXXXXXXXXXXXXX",
    "..............",
    ".......XXXXXXX",
    ".......X.....X",
    ".......X.....X",
    ".......X.....X",
    ".......X.....X",
    ".......X.....X",
    ".......XXXXXXX",
    "..............",
    "XXXXXXXXXXXXXX",
];
/// Satırı dolduran genişlik.
const WIDE: [&str; 11] = [
    "X............X",
    "X............X",
    "X..X......X..X",
    "X.XX......XX.X",
    "XXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXX",
    "X.XX......XX.X",
    "X..X......X..X",
    "X............X",
    "X............X",
];
const CROP: [&str; 13] = [
    "...X..........",
    "...X..........",
    "...X..........",
    "XXXXXXXXXXX...",
    "...X......X...",
    "...X......X...",
    "...X......X...",
    "...X......X...",
    "...X......X...",
    "...XXXXXXXXXXX",
    "..........X...",
    "..........X...",
    "..........X...",
];
const COPY: [&str; 13] = [
    "XXXXXXXX......",
    "X......X......",
    "X......X......",
    "X..XXXXXXXXXXX",
    "X..X.........X",
    "X..X.........X",
    "X..X.........X",
    "X..X.........X",
    "XXXX.........X",
    "...X.........X",
    "...X.........X",
    "...X.........X",
    "...XXXXXXXXXXX",
];
const DELETE: [&str; 10] = [
    "XX......XX",
    "XXX....XXX",
    ".XXX..XXX.",
    "..XXXXXX..",
    "...XXXX...",
    "...XXXX...",
    "..XXXXXX..",
    ".XXX..XXX.",
    "XXX....XXX",
    "XX......XX",
];

pub fn image_toolbar(
    image: &SelectedImage,
    editor: &Entity<EditorView>,
    caption: Option<&Entity<InputState>>,
    edit: Option<impl Fn(&(), &mut Window, &mut App) + 'static>,
    cx: &App,
) -> AnyElement {
    let bar = div()
        .id("resim-araclari")
        .role(Role::Toolbar)
        .aria_label("Resim araçları")
        .flex_none()
        .h(px(cx.skin().shape.control))
        .flex()
        .items_center()
        .gap(px(8.));
    if image.cropping {
        return bar.children(crop_buttons(editor)).into_any_element();
    }
    let look = image.look;
    let ink = cx.skin().roles.ink;
    let danger = cx.skin().roles.danger;
    let align = |id, name, rows, align: Align| {
        change(
            id,
            name,
            rows,
            look.align == align,
            editor,
            cx,
            move |look| {
                look.align = align;
            },
        )
    };
    let roles = cx.skin().roles;
    let aligns = div()
        .flex()
        .joined(&roles)
        .child(align("resim-sola", "Sola yasla", &LEFT, Align::Left))
        .child(align("resim-ortaya", "Ortala", &CENTER, Align::Center))
        .child(align("resim-saga", "Sağa yasla", &RIGHT, Align::Right));
    let wide = look.width == Some(100.);
    let hint = if wide {
        "Kendi boyutuna döndür"
    } else {
        "Satıra yay"
    };
    let width = change("resim-genis", hint, &WIDE, wide, editor, cx, move |look| {
        look.width = (!wide).then_some(100.);
    });
    let (cropped, copied, deleted) = (editor.clone(), editor.clone(), editor.clone());
    let crop = tool_button(
        "resim-kirp",
        ("Kırp", ""),
        pattern(&CROP, ink),
        false,
        cx,
        move |window, cx| {
            cropped.update(cx, |editor, cx| {
                editor.focus(window, cx);
                editor.start_crop(cx);
            });
        },
    );
    let copy = tool_button(
        "resim-kopyala",
        ("Kopyala", "⌘C"),
        pattern(&COPY, ink),
        false,
        cx,
        move |_, cx| {
            copied.update(cx, |editor, cx| editor.copy_image(cx));
        },
    );
    let delete = tool_button(
        "resim-sil",
        ("Resmi sil", "⌫"),
        pattern(&DELETE, danger),
        false,
        cx,
        move |window, cx| {
            deleted.update(cx, |editor, cx| {
                editor.focus(window, cx);
                editor.remove_image(cx);
            });
        },
    );
    let shape = image.loaded.then(|| {
        div()
            .flex()
            .joined(&roles)
            .child(width)
            .child(crop)
            .child(copy)
            .into_any_element()
    });
    let edit = edit.map(|edit| {
        button("semayi-duzenle", "Düzenle").on_click(move |_, window, cx| edit(&(), window, cx))
    });
    bar.children(edit)
        .child(aligns)
        .children(shape)
        .child(delete)
        .children(caption.map(|input| text_field(input, "Alt yazı", cx).flex_1().min_w_0()))
        .into_any_element()
}

/// Resmin görünümünü değiştiren düğme.
fn change(
    id: &'static str,
    name: &'static str,
    rows: &'static [&'static str],
    on: bool,
    editor: &Entity<EditorView>,
    cx: &App,
    change: impl Fn(&mut ImageLook) + Clone + 'static,
) -> AnyElement {
    let editor = editor.clone();
    let face = pattern(rows, cx.skin().roles.ink);
    tool_button(id, (name, ""), face, on, cx, move |_, cx| {
        editor.update(cx, |editor, cx| editor.change_image(change.clone(), cx));
    })
}

fn crop_buttons(editor: &Entity<EditorView>) -> [AnyElement; 3] {
    let (apply, reset, cancel) = (editor.clone(), editor.clone(), editor.clone());
    [
        button("kirpmayi-uygula", "Kırp")
            .primary()
            .on_click(move |_, window, cx| {
                apply.update(cx, |editor, cx| {
                    editor.focus(window, cx);
                    editor.finish_crop(true, cx);
                });
            })
            .into_any_element(),
        button("kirpmayi-kaldir", "Tamamını göster")
            .on_click(move |_, _, cx| reset.update(cx, |editor, cx| editor.reset_crop(cx)))
            .into_any_element(),
        button("kirpmadan-vazgec", "Vazgeç")
            .on_click(move |_, window, cx| {
                cancel.update(cx, |editor, cx| {
                    editor.focus(window, cx);
                    editor.finish_crop(false, cx);
                });
            })
            .into_any_element(),
    ]
}
