//! Yazıdan şema: yazı kutusu ve yazım kılavuzu.

use algodit_core::drawing::{Drawing, Rect};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, base::FocusTrapElement as _, div, px,
};

use super::DrawingWindow;
use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, text_area},
        sketch::sketch,
        window_frame::child_window,
    },
    theme::{ActiveSkin as _, Lettering as _},
};

struct Lesson {
    title: &'static str,
    text: &'static str,
    about: &'static str,
}

const LESSONS: [Lesson; 6] = [
    Lesson {
        title: "Kutular ve oklar",
        text: "Sipariş -> Ödeme -> Kargo",
        about: "Her ad bir kutudur, -> ok çizer. Zincir istediğin kadar uzar.",
    },
    Lesson {
        title: "Dallanma",
        text: "Ödeme -> Onaylandı\nÖdeme -> Reddedildi",
        about: "Her satır ayrı okunur. Aynı ad aynı kutudur, ikinci kez çizilmez.",
    },
    Lesson {
        title: "Okun yazısı",
        text: "Ödeme -> Kargo: onay gelince",
        about: "İki nokta ve boşluktan sonrası, satırdaki son okun üstüne yazılır.",
    },
    Lesson {
        title: "Elips",
        text: "(Başla) -> Form doldur\nForm doldur -> (Bitti)",
        about: "Parantez içindeki ad elips olur. Sonraki satırlarda parantezsiz de yazılabilir.",
    },
    Lesson {
        title: "Ucu olmayan çizgi",
        text: "Müşteri -- Adres\nMüşteri -- Fatura",
        about: "İki çizgi, kutuları ok ucu olmadan bağlar.",
    },
    Lesson {
        title: "Özel işaretli adlar",
        text: "[Not: acil] -> Ekip\nYedek kutu",
        about: "İçinde : ya da -> geçen adı köşeli paranteze al. Tek başına yazılan ad, oksuz bir kutudur.",
    },
];

impl DrawingWindow {
    pub(super) fn show_text(&mut self, show: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_writing(window, cx);
        self.text_open = show;
        if show {
            self.text.update(cx, |text, cx| text.focus(window, cx));
        } else {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    pub(super) fn show_guide(&mut self, show: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.guide_open = show;
        if show {
            window.focus(&self.layer_focus, cx);
        } else {
            self.text.update(cx, |text, cx| text.focus(window, cx));
        }
        cx.notify();
    }

    /// Kutudaki yazı şemayla birlikte saklanır.
    pub(super) fn keep_text(&mut self, cx: &mut Context<Self>) {
        let text = self.text.read(cx).value();
        if self.ready && self.drawing.text != *text {
            self.drawing.text = text.to_string();
            self.text_result = None;
            self.save(cx);
        }
    }

    /// Kutudaki yazıyı şemaya ekler.
    pub(super) fn add_text(&mut self, cx: &mut Context<Self>) {
        if !self.ready {
            return;
        }
        let before = self.drawing.shapes.clone();
        let text = self.drawing.text.clone();
        let result = match self.drawing.add_text(&text) {
            Ok(added) if added.boxes.is_empty() && added.arrows.is_empty() => {
                let all = match text.trim().is_empty() {
                    true => "Önce bir satır yaz.",
                    false => "Yazdıklarının hepsi şemada var.",
                };
                (all.into(), false)
            }
            Ok(added) => {
                let (boxes, arrows) = (added.boxes.len(), added.arrows.len());
                let new = added
                    .boxes
                    .iter()
                    .filter_map(|id| self.drawing.text_place(*id));
                let new = new.reduce(Rect::union);
                self.selected = added.boxes;
                self.show(new);
                (format!("{boxes} kutu, {arrows} ok eklendi.").into(), false)
            }
            Err(problem) => (problem.into(), true),
        };
        self.text_result = Some(result);
        self.changed(before, cx);
    }

    pub(super) fn text_panel(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let roles = skin.roles;
        let result = self.text_result.clone().map(|(text, failed)| {
            div()
                .text_color(if failed { roles.danger } else { roles.ink })
                .child(text)
        });
        div()
            .flex_none()
            .w(px(250.))
            .flex()
            .flex_col()
            .gap_2()
            .child(div().strong(skin).child("Yazıdan şema"))
            .child("Her satıra bir bağlantı yaz. Ekle, kutuları ve okları çizer.")
            .child(
                text_area(&self.text, "Yazıdan şema", cx)
                    .flex_1()
                    .min_h_0()
                    .font_family(skin.font.mono.clone()),
            )
            .children(result)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap_2()
                    .child(button("kilavuz", "Nasıl yazılır?").on_click(
                        cx.listener(|this, _, window, cx| this.show_guide(true, window, cx)),
                    ))
                    .child(
                        button("yaziyi-ekle", "Ekle")
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_text(cx);
                                // Yazmaya kaldığı yerden devam edilir.
                                this.text.update(cx, |text, cx| text.focus(window, cx));
                            })),
                    ),
            )
    }

    /// Örneği kutunun sonuna ekler ve kılavuzu kapatır.
    fn use_lesson(&mut self, text: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let now = self.text.read(cx).value();
        let all = match now.trim().is_empty() {
            true => text.to_owned(),
            false => format!("{}\n{text}", now.trim_end()),
        };
        self.text
            .update(cx, |input, cx| input.set_value(all, window, cx));
        self.keep_text(cx);
        self.show_guide(false, window, cx);
    }

    /// Yazım kılavuzu: her kuralın yazısı ve çizdiği şema yan yana.
    pub(super) fn guide(&self, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let lessons: Vec<AnyElement> = LESSONS
            .iter()
            .enumerate()
            .map(|(index, lesson)| {
                let mut drawing = Drawing::default();
                // Örnekler sınanmıştır; hatalı olsa boş çizilirdi.
                drawing.add_text(lesson.text).ok();
                // Örnek kendi boyunda durur.
                let height = drawing.bounds().unwrap_or_default().h as f32 + 24.;
                let words =
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(div().strong(skin).child(lesson.title))
                        .child(lesson.about)
                        .child(
                            div()
                                .p(px(6.))
                                .bg(roles.field)
                                .sunken(&roles)
                                .font_family(skin.font.mono.clone())
                                .text_size(px(skin.font.size_small))
                                .children(lesson.text.lines()),
                        )
                        .child(div().flex().child(
                            button(("ornek", index), "Kutuya yaz").on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.use_lesson(lesson.text, window, cx);
                                },
                            )),
                        ));
                let picture = div()
                    .flex_none()
                    .w(px(280.))
                    .h(px(height))
                    .p(px(10.))
                    .bg(roles.field)
                    .sunken(&roles)
                    .child(sketch(&drawing));
                div()
                    .flex_none()
                    .flex()
                    .gap(px(16.))
                    .child(words)
                    .child(picture)
                    .into_any_element()
            })
            .collect();
        let this = cx.weak_entity();
        child_window("Nasıl yazılır?", cx, move |window, cx| {
            this.update(cx, |this, cx| this.show_guide(false, window, cx))
                .ok();
        })
        .absolute()
        .inset_0()
        .occlude()
        .child(
            div()
                .id("kilavuz-icerigi")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p(px(16.))
                .flex()
                .flex_col()
                .gap(px(20.))
                .child(
                    "Yazdıkların şemaya kutu ve ok olarak girer; sonra fareyle taşır, \
                     boyar, yazısını değiştirirsin. Aynı yazıyı yeniden eklersen yalnızca \
                     yeni satırlar gelir. ⌘Enter da ekler.",
                )
                .children(lessons),
        )
        .focus_trap("kilavuz", &self.layer_focus)
        .into_any_element()
    }
}
