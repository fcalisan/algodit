//! Tuvalin kısayolları.

use algodit_core::drawing::Drawing;
use gpui_kit::{Context, KeyDownEvent, Window};

use super::{DrawingWindow, tools::Tool};

impl DrawingWindow {
    pub(super) fn on_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Yerinde yazılan kutu tuvalin içindedir; onun tuşları buraya da uğrar.
        let busy = self.writing.is_some() || self.drag.is_some();
        if busy || !self.ready || !self.focus.is_focused(window) {
            return;
        }
        let (key, held) = (event.keystroke.key.as_str(), event.keystroke.modifiers);
        if held.control || held.alt {
            return;
        }
        match (held.platform, held.shift, key) {
            (true, false, "z") => self.undo(cx),
            (true, true, "z") => self.redo(cx),
            (true, false, "a") => {
                let shapes = self.drawing.shapes.iter();
                self.selected = shapes.map(|shape| shape.id).collect();
                cx.notify();
            }
            (true, false, "d") => self.duplicate_selected(cx),
            (false, _, "backspace" | "delete") => self.remove_selected(cx),
            (false, false, "enter") => {
                if let [id] = self.selected[..] {
                    let before = self.drawing.shapes.clone();
                    self.start_writing(id, before, window, cx);
                }
            }
            (false, _, "left") => self.nudge([-10, 0], cx),
            (false, _, "right") => self.nudge([10, 0], cx),
            (false, _, "up") => self.nudge([0, -10], cx),
            (false, _, "down") => self.nudge([0, 10], cx),
            (false, false, key) => match Tool::of_key(key) {
                Some(tool) => self.set_tool(tool, window, cx),
                None => return,
            },
            _ => return,
        }
        cx.stop_propagation();
    }

    fn nudge(&mut self, by: [i32; 2], cx: &mut Context<Self>) {
        let selected = self.selected.clone();
        self.change(cx, |drawing: &mut Drawing| drawing.shift(&selected, by));
    }
}
