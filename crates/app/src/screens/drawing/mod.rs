//! Şemanın çizildiği pencere. Her değişiklik hemen modele gider; notta duran
//! resim ordan yenilenir.

mod canvas;
mod guide;
mod keys;
mod tools;

use std::rc::Rc;

use algodit_core::drawing::{Drawing, Kind, Rect, Shape};
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, FocusHandle, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, Render, SharedString, Styled as _, Subscription,
    Window, WindowBounds,
    component::input::{InputEvent, TextareaState},
    div,
};

use crate::{
    components::window_frame::{status_bar, window_frame},
    model::{Model, Sketch},
    platform::window::with_main_window,
    screens::{CloseOverlay, CloseWindow, ShowDetail, on_main_keys},
};

use canvas::Drag;
use tools::Tool;

/// Gösterilen şeklin tuvalin kenarına uzaklığı.
const EDGE: f32 = 30.;
/// Geri alınabilen adım sayısı.
const STEPS: usize = 200;

pub struct DrawingWindow {
    id: i64,
    title: SharedString,
    model: Entity<Model>,
    /// Tuvalin odağı; kısayollar yalnızca ondayken çalışır.
    focus: FocusHandle,
    /// Kılavuzun odağı; sekme tuşu altına geçmesin.
    layer_focus: FocusHandle,
    drawing: Drawing,
    /// Okunana kadar çizilmez: boş hâli eskisinin üstüne yazılırdı.
    ready: bool,
    problem: Option<SharedString>,
    past: Vec<Vec<Shape>>,
    future: Vec<Vec<Shape>>,
    tool: Tool,
    /// Yeni şekillerin rengi.
    tone: Option<u8>,
    selected: Vec<u32>,
    drag: Option<Drag>,
    /// Farenin şemadaki son yeri.
    pointer: [i32; 2],
    writing: Option<Writing>,
    /// Tuvalin penceredeki yeri; ilk çizimden önce boştur.
    area: Bounds<Pixels>,
    /// Tuvalin sol üst köşesine düşen şema noktası. Boşsa sıradaki çizimde
    /// `target` görünecek gibi seçilir.
    corner: Option<[f32; 2]>,
    /// Gösterilecek yer; boşsa şemanın tamamı.
    target: Option<Rect>,
    /// Yazıdan şema kutusu; kapalıysa yalnızca çizilmez.
    text: Entity<TextareaState>,
    text_open: bool,
    /// Kutudaki yazının sonucu. Hata ise `true`.
    text_result: Option<(SharedString, bool)>,
    guide_open: bool,
    _subscriptions: [Subscription; 3],
}

/// Yerinde yazılan kutu ya da ok yazısı.
struct Writing {
    id: u32,
    input: Entity<TextareaState>,
    /// Geri alınınca dönülecek hâl.
    before: Vec<Shape>,
    /// Yazılmaya başlandığı hâl. Kutu her harfte buradan büyür, yazı silinince küçülür.
    from: Drawing,
    _events: Subscription,
}

impl DrawingWindow {
    pub fn new(
        id: i64,
        title: SharedString,
        model: Entity<Model>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        window.set_window_title(&title);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            this.update(cx, |this, cx| this.put_away(window, cx)).ok();
            true
        });
        let text =
            cx.new(|cx| TextareaState::new(window, cx).placeholder("Sipariş -> Ödeme -> Kargo"));
        let subscriptions = [
            cx.observe_in(&model, window, |this, _, window, cx| {
                this.sync(window, cx);
                cx.notify();
            }),
            cx.on_focus_lost(window, |this, window, cx| window.focus(&this.focus, cx)),
            cx.subscribe_in(&text, window, |this, _, event, _, cx| match event {
                InputEvent::Change => this.keep_text(cx),
                InputEvent::PressEnter {
                    secondary: true, ..
                } => this.add_text(cx),
                _ => {}
            }),
        ];
        model.update(cx, |model, cx| model.read_drawing(id, cx));
        let mut this = Self {
            id,
            title,
            model,
            focus,
            layer_focus: cx.focus_handle(),
            drawing: Drawing::default(),
            ready: false,
            problem: None,
            past: Vec::new(),
            future: Vec::new(),
            tool: Tool::Select,
            tone: None,
            selected: Vec::new(),
            drag: None,
            pointer: [0, 0],
            writing: None,
            area: Bounds::default(),
            corner: None,
            target: None,
            text,
            text_open: false,
            text_result: None,
            guide_open: false,
            _subscriptions: subscriptions,
        };
        this.sync(window, cx);
        this
    }

    /// Şemayı okununca alır. Sonra yalnızca bu pencere değiştirir.
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ready {
            return;
        }
        match self.model.read(cx).drawing(self.id) {
            Some(Sketch::Ready(drawing)) => {
                self.drawing = Rc::unwrap_or_clone(drawing.clone());
                self.ready = true;
                self.problem = None;
                let text = self.drawing.text.clone();
                self.text
                    .update(cx, |input, cx| input.set_value(text, window, cx));
            }
            Some(Sketch::Broken(problem)) => self.problem = Some(problem.clone()),
            Some(Sketch::Loading) | None => {}
        }
    }

    // ----- Değişiklik -----

    fn save(&mut self, cx: &mut Context<Self>) {
        let (id, drawing) = (self.id, self.drawing.clone());
        self.model
            .update(cx, |model, cx| model.set_drawing(id, drawing, cx));
        cx.notify();
    }

    /// Şemayı değiştirir; bir adımda geri alınır.
    fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Drawing)) {
        let before = self.drawing.shapes.clone();
        change(&mut self.drawing);
        self.changed(before, cx);
    }

    /// `before` hâlinden bu yana olanı tek adım yapar ve kaydeder.
    fn changed(&mut self, before: Vec<Shape>, cx: &mut Context<Self>) {
        if before != self.drawing.shapes {
            self.past.push(before);
            if self.past.len() > STEPS {
                self.past.remove(0);
            }
            self.future.clear();
            self.save(cx);
        }
        let drawing = &self.drawing;
        self.selected.retain(|id| drawing.get(*id).is_some());
        cx.notify();
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(shapes) = self.past.pop() {
            let now = std::mem::replace(&mut self.drawing.shapes, shapes);
            self.future.push(now);
            self.travelled(cx);
        }
    }

    fn redo(&mut self, cx: &mut Context<Self>) {
        if let Some(shapes) = self.future.pop() {
            let now = std::mem::replace(&mut self.drawing.shapes, shapes);
            self.past.push(now);
            self.travelled(cx);
        }
    }

    fn travelled(&mut self, cx: &mut Context<Self>) {
        let drawing = &self.drawing;
        self.selected.retain(|id| drawing.get(*id).is_some());
        self.save(cx);
    }

    fn remove_selected(&mut self, cx: &mut Context<Self>) {
        let selected = std::mem::take(&mut self.selected);
        self.change(cx, |drawing| drawing.remove(&selected));
    }

    fn duplicate_selected(&mut self, cx: &mut Context<Self>) {
        let selected = std::mem::take(&mut self.selected);
        let mut copies = Vec::new();
        self.change(cx, |drawing| {
            copies = drawing.duplicate(&selected, [20, 20]);
        });
        self.selected = copies;
    }

    /// Kutuları bağlantılarına göre dizer.
    fn arrange(&mut self, cx: &mut Context<Self>) {
        self.change(cx, Drawing::arrange);
        self.show(None);
    }

    /// Seçili şekillerin ve bundan sonra çizileceklerin rengi.
    fn set_tone(&mut self, tone: Option<u8>, cx: &mut Context<Self>) {
        self.tone = tone;
        let selected = self.selected.clone();
        self.change(cx, |drawing| drawing.set_tone(&selected, tone));
    }

    /// Seçili okların ucu; seçimde ok yoksa boştur.
    fn heads(&self) -> Option<bool> {
        let mut heads = self
            .selected
            .iter()
            .filter_map(|id| match &self.drawing.get(*id)?.kind {
                Kind::Arrow { head, .. } => Some(*head),
                _ => None,
            });
        let first = heads.next()?;
        Some(first && heads.all(|head| head))
    }

    fn toggle_heads(&mut self, cx: &mut Context<Self>) {
        let Some(on) = self.heads() else { return };
        let selected = self.selected.clone();
        self.change(cx, |drawing| {
            for shape in &mut drawing.shapes {
                if selected.contains(&shape.id)
                    && let Kind::Arrow { head, .. } = &mut shape.kind
                {
                    *head = !on;
                }
            }
        });
    }

    // ----- Yazı -----

    /// Kutunun ya da okun yazısını yerinde açar. `before`, adımın başladığı hâldir:
    /// yeni kutu ile ilk yazısı birlikte geri alınır.
    fn start_writing(
        &mut self,
        id: u32,
        before: Vec<Shape>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(text) = self.drawing.text_of(id).map(str::to_owned) else {
            return;
        };
        let input = cx.new(|cx| TextareaState::new(window, cx).submit_on_enter(true));
        input.update(cx, |input, cx| {
            input.set_value(text, window, cx);
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Change => this.write(cx),
            InputEvent::PressEnter { shift: false, .. } => {
                this.finish_writing(window, cx);
            }
            _ => {}
        });
        self.selected = vec![id];
        self.writing = Some(Writing {
            id,
            input,
            before,
            from: self.drawing.clone(),
            _events: events,
        });
        cx.notify();
    }

    /// Yazılanı şemaya geçirir. Adım, yazma bitince sayılır.
    fn write(&mut self, cx: &mut Context<Self>) {
        let Some(writing) = &self.writing else { return };
        let text = writing.input.read(cx).value();
        let mut drawing = writing.from.clone();
        // Boş bırakılan çerçevesiz yazı, yazma bitince silinir.
        if !text.trim().is_empty() {
            drawing.set_text(writing.id, &text);
        } else if let Some(shape) = drawing.shapes.iter_mut().find(|s| s.id == writing.id)
            && let Kind::Box { text, .. } | Kind::Arrow { text, .. } = &mut shape.kind
        {
            text.clear();
        }
        drawing.text.clone_from(&self.drawing.text);
        self.drawing = drawing;
        self.save(cx);
    }

    /// Yazıyı bitirir; yazılmıyorsa `false` döner.
    fn finish_writing(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(writing) = self.writing.take() else {
            return false;
        };
        let text = writing.input.read(cx).value();
        self.drawing.set_text(writing.id, &text);
        // Yazarken kaydedildi; adım da kayıt da son hâliyledir.
        self.changed(writing.before, cx);
        self.save(cx);
        window.focus(&self.focus, cx);
        true
    }

    // ----- Görünen yer -----

    /// Şemanın tamamını, sığmıyorsa `target`'ı gösterir.
    fn show(&mut self, target: Option<Rect>) {
        self.corner = None;
        self.target = target;
    }

    /// Tuvalin yeri belli olunca ve değişince. Görünen yer değiştiyse `true`.
    fn settle(&mut self, area: Bounds<Pixels>) -> bool {
        let old = std::mem::replace(&mut self.area, area).size;
        let (width, height) = (f32::from(area.size.width), f32::from(area.size.height));
        if let Some(corner) = &mut self.corner {
            // Pencere büyüyünce ya da yazı kutusu açılınca şemanın ortası yerinde kalır.
            corner[0] += (f32::from(old.width) - width) / 2.;
            corner[1] += (f32::from(old.height) - height) / 2.;
            return old != area.size;
        }
        let all = self.drawing.bounds().unwrap_or_default();
        let fits = all.w as f32 <= width - 2. * EDGE && all.h as f32 <= height - 2. * EDGE;
        let shown = self.target.take().filter(|_| !fits).unwrap_or(all);
        let [x, y] = shown.center();
        // Sığmayanın üstü görünür.
        let top = (y - height / 2.).min(shown.y as f32 - EDGE);
        self.corner = Some([(x - width / 2.).round(), top.round()]);
        true
    }

    fn scroll(&mut self, by: [f32; 2], cx: &mut Context<Self>) {
        let Some(corner) = &mut self.corner else {
            return;
        };
        let size = [self.area.size.width, self.area.size.height].map(f32::from);
        let all = self.drawing.bounds();
        for axis in 0..2 {
            corner[axis] = (corner[axis] - by[axis]).round();
            // Şema bütünüyle gözden kaybolmaz.
            if let Some(all) = all {
                let (start, end) = [(all.x, all.right()), (all.y, all.bottom())][axis];
                let (least, most) = (start as f32 - size[axis] + 40., end as f32 - 40.);
                corner[axis] = corner[axis].clamp(least.min(most), most.max(least));
            }
        }
        cx.notify();
    }

    // ----- Kapanma -----

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.put_away(window, cx);
        window.remove_window();
    }

    /// Pencere kapanmadan ya da programdan çıkılmadan önce.
    pub fn put_away(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_writing(window, cx);
        if let WindowBounds::Windowed(bounds) = window.window_bounds()
            && !window.is_maximized()
        {
            let size = [bounds.size.width.into(), bounds.size.height.into()];
            self.model
                .update(cx, |model, _| model.keep_drawing_size(size));
        }
    }

    /// `Esc` en üsttekini kapatır: kılavuz, yazı, çizim aracı, seçim, sonra pencere.
    fn step_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.guide_open {
            return self.show_guide(false, window, cx);
        }
        if self.finish_writing(window, cx) {
            return;
        }
        // Yazı kutusundan tuvale dönülür.
        if self.text.read(cx).focus_handle(cx).is_focused(window) {
            return window.focus(&self.focus, cx);
        }
        if self.drag.take().is_some() || self.tool != Tool::Select {
            self.tool = Tool::Select;
        } else if !self.selected.is_empty() {
            self.selected.clear();
        } else {
            return self.close(window, cx);
        }
        cx.notify();
    }

    fn status(&self, cx: &Context<Self>) -> (SharedString, bool) {
        let error = self.model.read(cx).error.as_ref();
        let error = error.map(|error| format!("Kaydedilemedi: {error}").into());
        match self.problem.clone().or(error) {
            Some(problem) => (problem, true),
            None => (self.hint().into(), false),
        }
    }
}

impl Render for DrawingWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let (status, danger) = self.status(cx);
        let body = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .child(self.toolbar(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap_2()
                    .child(self.canvas(cx))
                    .children(self.text_open.then(|| self.text_panel(cx))),
            );
        let frame = window_frame(Some(self.title.clone()), cx, move |window, cx| {
            this.update(cx, |this, cx| this.close(window, cx)).ok();
        })
        .on_action(cx.listener(|this, _: &CloseOverlay, window, cx| this.step_back(window, cx)))
        .on_action(cx.listener(|this, _: &CloseWindow, window, cx| this.close(window, cx)))
        .on_action(|_: &ShowDetail, _, _| {})
        .child(body)
        .child(status_bar(vec![status], danger, cx))
        .children(self.guide_open.then(|| self.guide(cx)));
        let model = self.model.clone();
        on_main_keys(frame, move |action, _, cx| {
            with_main_window(&model, cx, move |_, window, cx| {
                window.dispatch_action(action, cx);
            });
        })
    }
}
