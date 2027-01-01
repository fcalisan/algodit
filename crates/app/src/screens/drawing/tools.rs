//! Şemanın araç çubuğu.

use algodit_core::drawing::Form;
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    Role, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Toggled, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::DrawingWindow;
use crate::{
    components::{bevel::Bevel as _, controls::button, note_toolbar::tool_button, pixel::pattern},
    theme::{ActiveSkin as _, TAG_NAMES},
};

const SELECT: [&str; 12] = [
    "X.......", "XX......", "XXX.....", "XXXX....", "XXXXX...", "XXXXXX..", "XXXXXXX.", "XXXXX...",
    "XX.XX...", "X...XX..", "....XX..", ".....X..",
];
const BOX: [&str; 10] = [
    "XXXXXXXXXXXXXX",
    "X............X",
    "X............X",
    "X............X",
    "X............X",
    "X............X",
    "X............X",
    "X............X",
    "X............X",
    "XXXXXXXXXXXXXX",
];
const ELLIPSE: [&str; 10] = [
    "....XXXXXX....",
    "..XX......XX..",
    ".X..........X.",
    "X............X",
    "X............X",
    "X............X",
    "X............X",
    ".X..........X.",
    "..XX......XX..",
    "....XXXXXX....",
];
const TEXT: [&str; 11] = [
    "XXXXXXXXXXX",
    "X....X....X",
    ".....X.....",
    ".....X.....",
    ".....X.....",
    ".....X.....",
    ".....X.....",
    ".....X.....",
    ".....X.....",
    ".....X.....",
    "...XXXXX...",
];
const ARROW: [&str; 11] = [
    ".....XXXXXX",
    ".......XXXX",
    ".......XXXX",
    "......XX.XX",
    ".....XX...X",
    "....XX.....",
    "...XX......",
    "..XX.......",
    ".XX........",
    "XX.........",
    "X..........",
];
const PENCIL: [&str; 11] = [
    ".......XXX.",
    "......X..XX",
    ".....X...XX",
    "....X...X.X",
    "...X...X.X.",
    "..X...X.X..",
    ".X...X.X...",
    "XX..X.X....",
    "X.XX.X.....",
    "XX..X......",
    "XXXX.......",
];
const UNDO: [&str; 9] = [
    "...X.......",
    "..XX.......",
    ".XXXXXXXX..",
    "..XX....XX.",
    "...X.....X.",
    ".........X.",
    "........XX.",
    "...XXXXXX..",
    "...........",
];
const REDO: [&str; 9] = [
    ".......X...",
    ".......XX..",
    "..XXXXXXXX.",
    ".XX....XX..",
    ".X.....X...",
    ".X.........",
    ".XX........",
    "..XXXXXX...",
    "...........",
];
const HEAD: [&str; 7] = [
    ".........X....",
    ".........XXX..",
    "XXXXXXXXXXXXX.",
    "XXXXXXXXXXXXXX",
    "XXXXXXXXXXXXX.",
    ".........XXX..",
    ".........X....",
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Select,
    Box(Form),
    Arrow,
    Stroke,
}

struct ToolButton {
    tool: Tool,
    id: &'static str,
    name: &'static str,
    key: &'static str,
    face: &'static [&'static str],
}

const TOOLS: [ToolButton; 6] = [
    ToolButton {
        tool: Tool::Select,
        id: "sec",
        name: "Seç",
        key: "S",
        face: &SELECT,
    },
    ToolButton {
        tool: Tool::Box(Form::Rectangle),
        id: "kutu",
        name: "Kutu",
        key: "K",
        face: &BOX,
    },
    ToolButton {
        tool: Tool::Box(Form::Ellipse),
        id: "elips",
        name: "Elips",
        key: "E",
        face: &ELLIPSE,
    },
    ToolButton {
        tool: Tool::Box(Form::Plain),
        id: "yazi",
        name: "Yazı",
        key: "Y",
        face: &TEXT,
    },
    ToolButton {
        tool: Tool::Arrow,
        id: "ok",
        name: "Ok",
        key: "O",
        face: &ARROW,
    },
    ToolButton {
        tool: Tool::Stroke,
        id: "serbest",
        name: "Serbest çizgi",
        key: "C",
        face: &PENCIL,
    },
];

impl Tool {
    /// Harfiyle seçilen araç.
    pub(super) fn of_key(key: &str) -> Option<Self> {
        let found = TOOLS
            .iter()
            .find(|button| button.key.eq_ignore_ascii_case(key));
        found.map(|button| button.tool)
    }
}

impl DrawingWindow {
    pub(super) fn set_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_writing(window, cx);
        self.tool = tool;
        if tool != Tool::Select {
            self.selected.clear();
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Durum satırı: seçili araç ne yapar?
    pub(super) fn hint(&self) -> &'static str {
        if self.writing.is_some() {
            return "Enter bitirir, ⇧Enter yeni satır açar.";
        }
        match self.tool {
            Tool::Select if self.selected.is_empty() => {
                "Taşımak için sürükle. Yazmak için kutuya ya da oka çift tıkla."
            }
            Tool::Select => "⌘D çoğaltır, ⌫ siler, oklar 10 piksel kaydırır. ⇧ tık seçime ekler.",
            Tool::Box(Form::Plain) => "Yazının duracağı yere tıkla.",
            Tool::Box(_) => "Tıkla ya da sürükle, sonra yazısını yaz.",
            Tool::Arrow => "Bir kutudan ötekine sürükle. Kutu taşınınca ok da gelir.",
            Tool::Stroke => "Basılı tutup çiz. Bitince S ile seçime dön.",
        }
    }

    pub(super) fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let tools = TOOLS.iter().map(|button| {
            let act = cx.listener(move |this, _: &(), window, cx| {
                this.set_tool(button.tool, window, cx);
            });
            tool_button(
                button.id,
                (button.name, button.key),
                pattern(button.face, roles.ink),
                self.tool == button.tool,
                cx,
                move |window, cx| act(&(), window, cx),
            )
        });
        let tools: Vec<_> = tools.collect();
        let plain = |id, name, face, color, on, act: fn(&mut Self, &mut Context<Self>)| {
            let act = cx.listener(move |this: &mut Self, _: &(), window: &mut Window, cx| {
                this.finish_writing(window, cx);
                act(this, cx);
            });
            tool_button(id, name, pattern(face, color), on, cx, move |window, cx| {
                act(&(), window, cx);
            })
        };
        let history = [
            plain(
                "geri-al",
                ("Geri al", "⌘Z"),
                &UNDO[..],
                roles.ink,
                false,
                Self::undo,
            ),
            plain(
                "yinele",
                ("Yinele", "⌘⇧Z"),
                &REDO[..],
                roles.ink,
                false,
                Self::redo,
            ),
        ];
        let head = self.heads().map(|on| {
            plain(
                "ok-ucu",
                ("Ok ucu", ""),
                &HEAD[..],
                roles.ink,
                on,
                Self::toggle_heads,
            )
        });
        let delete = (!self.selected.is_empty()).then(|| {
            let act = Self::remove_selected;
            plain(
                "sekil-sil",
                ("Sil", "⌫"),
                &DELETE[..],
                roles.danger,
                false,
                act,
            )
        });
        div()
            .id("sema-araclari")
            .role(Role::Toolbar)
            .aria_label("Şema araçları")
            .flex_none()
            .h(px(cx.skin().shape.control))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().flex().joined(&roles).children(tools))
            .child(self.tones(cx))
            .child(div().flex().joined(&roles).children(history))
            .child(
                button("diz", "Diz")
                    .disabled(self.drawing.shapes.is_empty())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.finish_writing(window, cx);
                        this.arrange(cx);
                        window.focus(&this.focus, cx);
                    })),
            )
            .children(head)
            .children(delete)
            .child(div().flex_1())
            .child(
                button("yazidan-sema", "Yazıdan şema")
                    .pressed(self.text_open)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.show_text(!this.text_open, window, cx);
                    })),
            )
    }

    /// Renkler. İlki renksizdir.
    fn tones(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let roles = skin.roles;
        // Seçili tek şeklin rengi, yoksa sıradakinin.
        let current = match self.selected[..] {
            [id] => self.drawing.get(id).and_then(|shape| shape.tone),
            _ => self.tone,
        };
        let tones = (0..TAG_NAMES.len() as u8).map(Some);
        let colors: Vec<AnyElement> = std::iter::once(None)
            .chain(tones)
            .map(|tone| {
                let (name, color) = match tone {
                    None => ("Renksiz", roles.field),
                    Some(tone) => (TAG_NAMES[usize::from(tone)], skin.tag(i16::from(tone))),
                };
                let on = tone == current;
                div()
                    .id(("renk", tone.map_or(0, |tone| usize::from(tone) + 1)))
                    .role(Role::Button)
                    .aria_label(name)
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .size(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .border_1()
                    .map(|this| match on {
                        true => this.border_color(roles.ink),
                        false => this.border_color(gpui_kit::transparent_black()),
                    })
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.finish_writing(window, cx);
                        this.set_tone(tone, cx);
                    }))
                    .child(
                        div()
                            .size(px(14.))
                            .bg(color)
                            .border_1()
                            .border_color(roles.ink),
                    )
                    .test_support()
                    .into_any_element()
            })
            .collect();
        div().flex().items_center().children(colors)
    }
}
