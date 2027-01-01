//! Notların araç çubuğu: WordPad gibi küçük, kabarık düğmeler.

use algodit_editor::{
    EditorView,
    document::{Format, Kind, MarkKind},
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Toggled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        pixel::pattern,
        table_menu::{OpenMenu, table_items},
    },
    theme::{ActiveSkin as _, Lettering as _, Style},
};

const BUTTON: (f32, f32) = (28., 26.);

const BULLETS: [&str; 10] = [
    "XX............",
    "XX..XXXXXXXXXX",
    "..............",
    "..............",
    "XX............",
    "XX..XXXXXXXXXX",
    "..............",
    "..............",
    "XX............",
    "XX..XXXXXXXXXX",
];
const NUMBERS: [&str; 11] = [
    ".X............",
    "XX............",
    ".X..XXXXXXXXXX",
    ".X............",
    "XXX...........",
    "..............",
    "XX............",
    "..X...........",
    ".X..XXXXXXXXXX",
    "X.............",
    "XXX...........",
];
const CHECK: [&str; 11] = [
    "XXXXXXXXXXX",
    "X.........X",
    "X.......X.X",
    "X......XX.X",
    "X.X...XXX.X",
    "X.XX.XXX..X",
    "X.XXXXX...X",
    "X..XXX....X",
    "X...X.....X",
    "X.........X",
    "XXXXXXXXXXX",
];
const QUOTE: [&str; 10] = [
    "XX............",
    "XX..XXXXXXXXXX",
    "XX............",
    "XX............",
    "XX..XXXXXXXXXX",
    "XX............",
    "XX............",
    "XX..XXXXXX....",
    "XX............",
    "XX............",
];

const IMAGE: [&str; 11] = [
    "XXXXXXXXXXXXXX",
    "X............X",
    "X.........XX.X",
    "X.........XX.X",
    "X...X........X",
    "X..XXX.......X",
    "X.XXXXX..X...X",
    "XXXXXXXXXXX..X",
    "XXXXXXXXXXXX.X",
    "XXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXX",
];

const TABLE: [&str; 11] = [
    "XXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXX",
    "XXXXXXXXXXXXXX",
    "X...X....X...X",
    "X...X....X...X",
    "XXXXXXXXXXXXXX",
    "X...X....X...X",
    "X...X....X...X",
    "XXXXXXXXXXXXXX",
    "X...X....X...X",
    "XXXXXXXXXXXXXX",
];

/// Okla bağlı iki kutu.
const DRAWING: [&str; 12] = [
    "XXXXXX........",
    "X....X........",
    "X....X........",
    "XXXXXX........",
    "..X...........",
    "..X......X....",
    "..X......XX...",
    "..XXXXXXXXXX..",
    ".........XX...",
    ".........X....",
    "........XXXXXX",
    "........XXXXXX",
];

enum Face {
    Text(&'static str),
    Pixels(&'static [&'static str]),
}

struct Tool {
    id: &'static str,
    name: &'static str,
    keys: &'static str,
    face: Face,
    format: Format,
}

fn tool(
    id: &'static str,
    name: &'static str,
    keys: &'static str,
    face: Face,
    format: Format,
) -> Tool {
    Tool {
        id,
        name,
        keys,
        face,
        format,
    }
}

/// Aralarında boşluk bırakılan düğme grupları.
fn groups() -> [Vec<Tool>; 3] {
    use Face::{Pixels, Text};
    let mark = Format::Mark;
    [
        vec![
            tool("kalin", "Kalın", "⌘B", Text("K"), mark(MarkKind::Bold)),
            tool("egik", "Eğik", "⌘I", Text("E"), mark(MarkKind::Italic)),
            tool(
                "alti-cizili",
                "Altı çizili",
                "⌘U",
                Text("A"),
                mark(MarkKind::Underline),
            ),
            tool(
                "ustu-cizili",
                "Üstü çizili",
                "⌘⇧X",
                Text("Ç"),
                mark(MarkKind::Strike),
            ),
            tool("kod", "Kod", "⌘E", Text("<>"), mark(MarkKind::Code)),
        ],
        vec![
            tool(
                "baslik-1",
                "Başlık 1",
                "⌘⌥1",
                Text("B1"),
                Format::Heading(1),
            ),
            tool(
                "baslik-2",
                "Başlık 2",
                "⌘⌥2",
                Text("B2"),
                Format::Heading(2),
            ),
            tool(
                "baslik-3",
                "Başlık 3",
                "⌘⌥3",
                Text("B3"),
                Format::Heading(3),
            ),
        ],
        vec![
            tool(
                "yapilacak",
                "Yapılacaklar",
                "⌘⌥4",
                Pixels(&CHECK),
                Format::List(Kind::TaskList),
            ),
            tool(
                "madde",
                "Madde listesi",
                "⌘⌥5",
                Pixels(&BULLETS),
                Format::List(Kind::BulletList),
            ),
            tool(
                "numara",
                "Numaralı liste",
                "⌘⌥6",
                Pixels(&NUMBERS),
                Format::List(Kind::OrderedList),
            ),
            tool("alinti", "Alıntı", "", Pixels(&QUOTE), Format::Quote),
        ],
    ]
}

/// İmlecin durduğu yerde açık olan biçimlerin düğmesi basılı durur. `add`, resim ve
/// şema ekler; verilmezse düğmeleri çizilmez. Tablo düğmesi, `open_menu` ile tablonun menüsünü açar.
pub fn note_toolbar(
    editor: &Entity<EditorView>,
    add: Option<(
        impl Fn(&(), &mut Window, &mut App) + 'static,
        impl Fn(&(), &mut Window, &mut App) + 'static,
    )>,
    open_menu: OpenMenu,
    cx: &App,
) -> AnyElement {
    let groups = groups().map(|tools| {
        div().flex().joined(&cx.skin().roles).children(
            tools
                .into_iter()
                .map(|tool| format_button(tool, editor, cx)),
        )
    });
    let ink = cx.skin().roles.ink;
    let add = add.map(|(add_image, add_drawing)| {
        let image = tool_button(
            "resim-ekle",
            ("Resim ekle", ""),
            pattern(&IMAGE, ink),
            false,
            cx,
            move |window, cx| add_image(&(), window, cx),
        );
        let drawing = tool_button(
            "sema-ekle",
            ("Şema çiz", ""),
            pattern(&DRAWING, ink),
            false,
            cx,
            move |window, cx| add_drawing(&(), window, cx),
        );
        [image, drawing]
    });
    let in_table = editor.read(cx).in_table();
    let noted = editor.clone();
    let table = tool_button(
        "tablo",
        ("Tablo", ""),
        pattern(&TABLE, ink),
        in_table,
        cx,
        move |window, cx| {
            let at = window.mouse_position();
            open_menu(table_items(&noted, cx), at, window, cx);
        },
    );
    div()
        .id("not-araclari")
        .role(Role::Toolbar)
        .aria_label("Not araçları")
        .flex_none()
        .h(px(cx.skin().shape.control))
        .flex()
        .items_center()
        .gap(px(8.))
        .children(groups)
        .child(
            div()
                .flex()
                .joined(&cx.skin().roles)
                .child(table)
                .children(add.into_iter().flatten()),
        )
        .into_any_element()
}

fn format_button(tool: Tool, editor: &Entity<EditorView>, cx: &App) -> AnyElement {
    let skin = cx.skin();
    let on = editor.read(cx).has_format(&tool.format);
    let editor = editor.clone();
    let format = tool.format.clone();
    let face = match tool.face {
        Face::Pixels(rows) => pattern(rows, skin.roles.ink).into_any_element(),
        Face::Text(text) => div()
            .text_size(px(skin.font.size))
            .map(|this| match tool.format {
                Format::Mark(MarkKind::Italic) => {
                    this.italic().font_family(skin.font.notes.clone())
                }
                Format::Mark(MarkKind::Underline) => this.underline(),
                Format::Mark(MarkKind::Strike) => this.line_through(),
                Format::Mark(MarkKind::Code) => this
                    .font_family(skin.font.mono.clone())
                    .text_size(px(skin.font.size_small)),
                Format::Heading(_) => this.strong(skin).text_size(px(skin.font.size_small)),
                _ => this.strong(skin),
            })
            .child(text)
            .into_any_element(),
    };
    tool_button(
        tool.id,
        (tool.name, tool.keys),
        face,
        on,
        cx,
        move |window, cx| {
            editor.update(cx, |editor, cx| editor.toggle_format(&format, window, cx));
        },
    )
}

/// Kabarık küçük düğme; `on` ise basılı durur. İpucunda adı ve kısayolu yazar.
pub fn tool_button(
    id: &'static str,
    (name, keys): (&'static str, &'static str),
    face: impl IntoElement,
    on: bool,
    cx: &App,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let roles = cx.skin().roles;
    let hint = SharedString::from(format!("{name}  {keys}").trim_end().to_owned());
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .flex_none()
        .w(px(BUTTON.0))
        .h(px(BUTTON.1))
        .flex()
        .items_center()
        .justify_center()
        .map(|this| match roles.style {
            // Çizimler siyahtır, basılı düğmenin zemini açık kalır.
            Style::Mac if on => this.bg(roles.selection).sunken(&roles),
            _ if on => this.held(&roles),
            _ => this.face(&roles).raised(&roles),
        })
        .cursor_pointer()
        .active(move |style| style.pushed(&roles))
        // Odak notta kalır: seçim kaybolmaz.
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .on_click(move |_, window, cx| on_click(window, cx))
        .tooltip(move |_, cx| cx.new(|_| Hint(hint.clone())).into())
        .child(face)
        .test_support()
        .into_any_element()
}

/// Düğmenin adı ve kısayolu.
pub struct Hint(pub SharedString);

impl Render for Hint {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let skin = cx.skin();
        div()
            .px(px(6.))
            .py(px(3.))
            .bg(skin.roles.field)
            .text_color(skin.roles.ink)
            .border_1()
            .border_color(skin.roles.ink)
            .plain(skin)
            .text_size(px(skin.font.size_small))
            .child(self.0.clone())
    }
}
