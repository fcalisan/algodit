//! Tuval: çizim ve fare.

use algodit_core::drawing::{Drawing, End, Form, Kind, LINE, Rect, Shape, size_for};
use gpui_kit::{
    AnyElement, App, Bounds, Context, CursorStyle, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point,
    Role, ScrollEvent, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    canvas, component::input::Textarea, div, fill, outline, point, px, relative, size,
};

use super::{DrawingWindow, tools::Tool};
use crate::{
    components::{bevel::Bevel as _, sketch::paint_marks},
    theme::ActiveSkin as _,
};

/// Şekiller bu aralığa oturur.
const GRID: i32 = 10;
/// Çizgiye bu kadar yakın tıklama ona sayılır.
const NEAR: f32 = 6.;
/// Boyut tutamağının kenarı.
const HANDLE: i32 = 10;

/// Basılı fareyle yapılan.
pub(super) enum Drag {
    /// Boş yerden çekilen seçim. `kept`, `⇧` ile korunan eski seçimdir.
    Around {
        from: [i32; 2],
        kept: Vec<u32>,
    },
    Move {
        from: [i32; 2],
        /// Tıklanan şekil.
        hit: u32,
        before: Vec<Shape>,
    },
    Resize {
        id: u32,
        before: Vec<Shape>,
    },
    Box {
        form: Form,
        from: [i32; 2],
    },
    Arrow {
        from: End,
    },
    Stroke {
        points: Vec<[i32; 2]>,
    },
}

fn snap(n: i32) -> i32 {
    (n + GRID / 2).div_euclid(GRID) * GRID
}

fn snapped(point: [i32; 2]) -> [i32; 2] {
    point.map(snap)
}

/// Noktanın ortasında duran, yazıya göre boylanmış kutu.
fn centered(form: Form, [x, y]: [i32; 2], text: &str) -> Rect {
    let (w, h) = size_for(text, form);
    Rect {
        x: snap(x - w / 2),
        y: snap(y - h / 2),
        w,
        h,
    }
}

fn new_box(form: Form, at: Rect) -> Kind {
    Kind::Box {
        form,
        at,
        text: String::new(),
    }
}

impl DrawingWindow {
    /// Penceredeki noktanın şemadaki yeri.
    fn point_at(&self, position: Point<Pixels>) -> [i32; 2] {
        let [x, y] = self.corner.unwrap_or_default();
        let inside = position - self.area.origin;
        [f32::from(inside.x) + x, f32::from(inside.y) + y].map(|n| n.round() as i32)
    }

    /// Sürüklenen noktadaki şekil: kutunun içindeyse kutu, değilse nokta.
    fn end_at(&self, point: [i32; 2]) -> End {
        self.drawing
            .box_at(point)
            .map_or(End::Point(snapped(point)), End::Shape)
    }

    /// Seçili tek kutunun boyut tutamağı.
    fn handle(&self) -> Option<(u32, Rect)> {
        let [id] = self.selected[..] else { return None };
        match &self.drawing.get(id)?.kind {
            Kind::Box { form, at, .. } if *form != Form::Plain => {
                let corner = Rect {
                    x: at.right() - HANDLE / 2,
                    y: at.bottom() - HANDLE / 2,
                    w: HANDLE,
                    h: HANDLE,
                };
                Some((id, corner))
            }
            _ => None,
        }
    }

    // ----- Fare -----

    fn on_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Yazılan kutunun dışına tıklanınca yazı biter.
        self.finish_writing(window, cx);
        window.focus(&self.focus, cx);
        // Yoksa tıklama odağı açılan yazı kutusundan tuvale geri alırdı.
        window.prevent_default();
        if !self.ready {
            return;
        }
        let point = self.point_at(event.position);
        self.drag = match self.tool {
            Tool::Select => return self.select_at(point, event, window, cx),
            Tool::Box(Form::Plain) => {
                let before = self.drawing.shapes.clone();
                let at = centered(Form::Plain, point, "");
                let id = self.drawing.add(new_box(Form::Plain, at), self.tone);
                self.tool = Tool::Select;
                return self.start_writing(id, before, window, cx);
            }
            Tool::Box(form) => Some(Drag::Box {
                form,
                from: snapped(point),
            }),
            Tool::Arrow => Some(Drag::Arrow {
                from: self.end_at(point),
            }),
            Tool::Stroke => Some(Drag::Stroke {
                points: vec![point],
            }),
        };
        self.pointer = point;
        self.selected.clear();
        cx.notify();
    }

    fn select_at(
        &mut self,
        point: [i32; 2],
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pointer = point;
        let before = self.drawing.shapes.clone();
        if let Some((id, corner)) = self.handle()
            && corner.grown(3).holds(point)
        {
            self.drag = Some(Drag::Resize { id, before });
            return;
        }
        let hit = self.drawing.hit(point, NEAR);
        let shift = event.modifiers.shift;
        self.drag = match hit {
            Some(id) if event.click_count == 2 && !shift => {
                return self.start_writing(id, before, window, cx);
            }
            Some(id) if shift => {
                match self.selected.iter().position(|other| *other == id) {
                    Some(index) => {
                        self.selected.remove(index);
                    }
                    None => self.selected.push(id),
                }
                None
            }
            Some(hit) => {
                if !self.selected.contains(&hit) {
                    self.selected = vec![hit];
                }
                Some(Drag::Move {
                    from: point,
                    hit,
                    before,
                })
            }
            None => {
                let kept = match shift {
                    true => self.selected.clone(),
                    false => Vec::new(),
                };
                self.selected.clone_from(&kept);
                Some(Drag::Around { from: point, kept })
            }
        };
        cx.notify();
    }

    fn drag_to(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let point = self.point_at(position);
        self.pointer = point;
        match &mut self.drag {
            None => return,
            Some(Drag::Around { from, kept }) => {
                let inside = self.drawing.within(&Rect::between(*from, point));
                self.selected.clone_from(kept);
                self.selected
                    .extend(inside.into_iter().filter(|id| !kept.contains(id)));
            }
            Some(Drag::Move { from, before, .. }) => {
                let by = [point[0] - from[0], point[1] - from[1]];
                self.drawing.shapes.clone_from(before);
                self.drawing.shift(&self.selected, snapped(by));
            }
            Some(Drag::Resize { id, .. }) => self.drawing.resize(*id, snapped(point)),
            Some(Drag::Stroke { points }) => {
                // Sık noktalar çizgiyi titretir, satırı da şişirir.
                let last = points.last().copied().unwrap_or(point);
                if (point[0] - last[0]).pow(2) + (point[1] - last[1]).pow(2) >= 16 {
                    points.push(point);
                }
            }
            Some(Drag::Box { .. } | Drag::Arrow { .. }) => {}
        }
        cx.notify();
    }

    fn end_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else { return };
        let before = self.drawing.shapes.clone();
        match drag {
            Drag::Around { .. } => {}
            Drag::Move { hit, before, .. } => {
                // Çoklu seçimde yalnızca tıklanan şekil, seçimi ona indirir.
                if before == self.drawing.shapes {
                    self.selected = vec![hit];
                }
                self.changed(before, cx);
            }
            Drag::Resize { before, .. } => self.changed(before, cx),
            Drag::Box { form, from } => {
                let drawn = Rect::between(from, snapped(self.pointer));
                // Tıklama ya da küçük sürükleme hazır boyda kutu bırakır.
                let at = match drawn.w < 2 * GRID || drawn.h < 2 * GRID {
                    true => centered(form, from, ""),
                    false => drawn,
                };
                let id = self.drawing.add(new_box(form, at), self.tone);
                self.tool = Tool::Select;
                self.start_writing(id, before, window, cx);
            }
            Drag::Arrow { from } => {
                if let Some(kind) = self.arrow(from) {
                    let id = self.drawing.add(kind, self.tone);
                    self.selected = vec![id];
                    self.tool = Tool::Select;
                    self.changed(before, cx);
                }
            }
            Drag::Stroke { points } => {
                self.drawing.add(Kind::Stroke { points }, self.tone);
                self.changed(before, cx);
            }
        }
        cx.notify();
    }

    /// Çekilmekte olan ok. Kutudan kendisine ok çizilmez.
    fn arrow(&self, from: End) -> Option<Kind> {
        let to = self.end_at(self.pointer);
        (from != to).then(|| Kind::Arrow {
            from,
            to,
            text: String::new(),
            head: true,
        })
    }

    // ----- Çizim -----

    /// Ekrandaki hâl: çekilmekte olan şekil eklenmiş, yazılmakta olan yazı çıkarılmış.
    fn shown(&self) -> Drawing {
        let mut drawing = self.drawing.clone();
        let new = match &self.drag {
            Some(Drag::Box { form, from }) => {
                let at = Rect::between(*from, snapped(self.pointer));
                Some(new_box(*form, at))
            }
            Some(Drag::Arrow { from }) => self.arrow(*from),
            Some(Drag::Stroke { points }) => Some(Kind::Stroke {
                points: points.clone(),
            }),
            _ => None,
        };
        if let Some(new) = new {
            drawing.add(new, self.tone);
        }
        if let Some(writing) = &self.writing
            && let Some(shape) = drawing.shapes.iter_mut().find(|s| s.id == writing.id)
            && let Kind::Box { text, .. } | Kind::Arrow { text, .. } = &mut shape.kind
        {
            text.clear();
        }
        drawing
    }

    fn paint(&self, window: &mut Window, cx: &mut App) {
        let drawing = self.shown();
        let corner = self.corner.unwrap_or_default();
        let origin = self.area.origin - point(px(corner[0]), px(corner[1]));
        paint_marks(&drawing.marks(), origin, 1., window, cx);

        let line = cx.skin().roles.accent_line;
        let placed = |rect: Rect| {
            Bounds::new(
                origin + point(px(rect.x as f32), px(rect.y as f32)),
                size(px(rect.w as f32), px(rect.h as f32)),
            )
        };
        let knob = |[x, y]: [f32; 2]| {
            let center = origin + point(px(x), px(y));
            Bounds::centered_at(center, size(px(8.), px(8.)))
        };
        for shape in &self.drawing.shapes {
            if !self.selected.contains(&shape.id) {
                continue;
            }
            if let Some((from, to)) = self.drawing.arrow_ends(shape) {
                window.paint_quad(fill(knob(from), line));
                window.paint_quad(fill(knob(to), line));
            } else if let Some(bounds) = self.drawing.bounds_of(shape) {
                let ring = placed(bounds.grown(4));
                window.paint_quad(outline(ring, line, Default::default()));
            }
        }
        if let Some((_, handle)) = self.handle().filter(|_| self.writing.is_none()) {
            window.paint_quad(fill(placed(handle), line));
        }
        match &self.drag {
            Some(Drag::Around { from, .. }) => {
                let around = placed(Rect::between(*from, self.pointer));
                window.paint_quad(outline(around, line, Default::default()));
            }
            // Okun tutacağı kutu belli olsun.
            Some(Drag::Arrow { .. }) => {
                let over = self.drawing.box_at(self.pointer);
                let over = over.and_then(|id| self.drawing.text_place(id));
                if let Some(over) = over {
                    let ring = placed(over.grown(4));
                    window.paint_quad(outline(ring, line, Default::default()));
                }
            }
            _ => {}
        }
    }

    pub(super) fn canvas(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let (settled, painted) = (cx.entity(), cx.entity());
        let sheet = canvas(
            move |bounds, window, cx| {
                // Yazı kutusu bu çizimde eski yerindedir.
                if settled.update(cx, |this, _| this.settle(bounds)) {
                    window.request_animation_frame();
                }
            },
            move |_, (), window, cx| {
                // Şemanın bir kopyası çizilir: çizerken model değiştirilmez.
                painted.update(cx, |this, cx| this.paint(window, cx));
                let (moved, released) = (painted.downgrade(), painted.downgrade());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase.capture() {
                        moved
                            .update(cx, |this, cx| match event.pressed_button {
                                Some(MouseButton::Left) => this.drag_to(event.position, cx),
                                _ => this.end_drag(window, cx),
                            })
                            .ok();
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase.capture() && event.button == MouseButton::Left {
                        released
                            .update(cx, |this, cx| this.end_drag(window, cx))
                            .ok();
                    }
                });
            },
        )
        .size_full();
        let cursor = match self.tool {
            Tool::Select => CursorStyle::Arrow,
            Tool::Box(Form::Plain) => CursorStyle::IBeam,
            _ => CursorStyle::Crosshair,
        };
        div()
            .id("cizim")
            .role(Role::Image)
            .aria_label(self.summary())
            .track_focus(&self.focus)
            .relative()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .bg(roles.field)
            .sunken(&roles)
            .cursor(cursor)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_down))
            .on_key_down(cx.listener(Self::on_key))
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                // Kaydırırken yazı kutusu yerinde kalırdı.
                let by = event.delta.pixel_delta(px(LINE));
                this.scroll([by.x.into(), by.y.into()], cx);
            }))
            .child(sheet)
            .children(self.writing_field(cx))
            .test_support()
    }

    /// Yerinde yazılan kutu.
    fn writing_field(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let writing = self.writing.as_ref()?;
        let skin = cx.skin();
        let place = self.drawing.text_place(writing.id)?;
        let corner = self.corner?;
        let (width, height) = (place.w.max(140) as f32, place.h.max(32) as f32);
        let [x, y] = place.center();
        let field = div()
            .absolute()
            .left(px(x - width / 2. - corner[0]))
            .top(px(y - height / 2. - corner[1]))
            .w(px(width))
            .h(px(height))
            .p(px(3.))
            .bg(skin.roles.field)
            .border_1()
            .border_color(skin.roles.accent_line)
            // Kutudaki tıklama tuvale geçip yazıyı bitirmesin.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                Textarea::new(&writing.input)
                    .appearance(false)
                    .aria_label("Şeklin yazısı")
                    .text_center()
                    .text_size(px(skin.font.size))
                    .h(relative(1.)),
            );
        Some(field.into_any_element())
    }

    /// Ekran okuyucuya: şemada ne var?
    fn summary(&self) -> String {
        let count = |wanted: fn(&Kind) -> bool| {
            let shapes = self.drawing.shapes.iter();
            shapes.filter(|shape| wanted(&shape.kind)).count()
        };
        format!(
            "Şema: {} kutu, {} ok, {} çizgi",
            count(|kind| matches!(kind, Kind::Box { .. })),
            count(|kind| matches!(kind, Kind::Arrow { .. })),
            count(|kind| matches!(kind, Kind::Stroke { .. })),
        )
    }
}
