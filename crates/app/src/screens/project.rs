//! Proje pencereleri: yeni proje ve proje özellikleri.

use algodit_core::{
    db::board::{Board, Edit},
    fields::{Field, FieldKind, format_number},
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, text_field},
        dropdown::dropdown,
        title_bar::small_close,
        window_frame::child_window,
    },
    screens::{
        Shell,
        overlay::{Doomed, KINDS, Slot},
    },
    theme::ActiveSkin as _,
};

impl Shell {
    pub(super) fn new_project_window(&self, cx: &mut Context<Self>) -> AnyElement {
        let pad = cx.skin().pad();
        let input = self
            .overlay
            .as_ref()
            .and_then(|overlay| overlay.input(Slot::ProjectName));
        let shell = cx.entity();
        child_window("Yeni proje", cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w(px(440.))
        .child(
            div()
                .p(px(20.))
                .flex()
                .flex_col()
                .gap(pad)
                .children(input.map(|input| text_field(input, "Projenin adı", cx)))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(button("vazgec", "Vazgeç").on_click(
                            cx.listener(|this, _, window, cx| this.close_overlay(window, cx)),
                        ))
                        .child(
                            button("proje-olustur", "Oluştur")
                                .primary()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.add_from(Slot::ProjectName, window, cx);
                                })),
                        ),
                ),
        )
        .into_any_element()
    }

    pub(super) fn project_window(
        &self,
        id: i64,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let board = self.model.read(cx).board()?.clone();
        if board.project.id != id {
            return None;
        }
        let pad = cx.skin().pad();
        let view = window.viewport_size();
        let shell = cx.entity();
        let content = child_window("Proje özellikleri", cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w((view.width - px(48.)).min(px(860.)))
        .h((view.height - px(48.)).min(px(620.)))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p(pad)
                .flex()
                .gap(pad)
                .child(self.project_columns(&board, cx))
                .child(self.project_fields(&board, cx)),
        )
        .child(self.project_buttons(&board, cx));
        Some(content.into_any_element())
    }

    fn line_field(
        &self,
        slot: Slot,
        label: impl Into<gpui_kit::SharedString>,
        cx: &Context<Self>,
    ) -> Option<gpui_kit::Div> {
        let input = self.overlay.as_ref()?.input(slot)?;
        Some(text_field(input, label, cx).min_w_0())
    }

    fn project_columns(&self, board: &Board, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let gap = cx.skin().gap();
        let muted = cx.skin().roles.ink_muted;
        let last = board.columns.len() == 1;
        let rows: Vec<_> = board
            .columns
            .iter()
            .enumerate()
            .map(|(index, column)| {
                let id = column.id;
                let edit = |edit: Edit| {
                    let model = self.model.clone();
                    move |_: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut gpui_kit::App| {
                        model.update(cx, |model, _| model.edit(edit.clone()));
                    }
                };
                div()
                    .flex()
                    .gap_2()
                    .children(
                        self.line_field(Slot::Column(id), "Sütunun adı", cx)
                            .map(gpui_kit::Styled::flex_1),
                    )
                    .child(
                        button(("sutun-sola", id as u64), "Yukarı")
                            .disabled(index == 0)
                            .on_click(edit(Edit::MoveColumnLeft(id))),
                    )
                    .child(
                        button(("sutun-sil", id as u64), "Sil")
                            .disabled(last)
                            .on_click(edit(Edit::DeleteColumn(id))),
                    )
            })
            .collect();
        div()
            .id("sutunlar")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(gap)
            .child(div().font_weight(FontWeight::BOLD).child("Ad"))
            .children(self.line_field(Slot::ProjectName, "Projenin adı", cx))
            .child(div().font_weight(FontWeight::BOLD).child("Sütunlar"))
            .children(rows)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .children(
                        self.line_field(Slot::NewColumn, "Yeni sütun", cx)
                            .map(gpui_kit::Styled::flex_1),
                    )
                    .child(button("sutun-ekle", "Ekle").on_click(cx.listener(
                        |this, _, window, cx| this.add_from(Slot::NewColumn, window, cx),
                    ))),
            )
            .child(
                div().text_color(muted).child(
                    "Silinen sütunun işleri ilk sütuna geçer. Bitti sütunu her projede vardır.",
                ),
            )
    }

    fn project_fields(&self, board: &Board, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let (gap, roles) = (skin.gap(), skin.roles);
        let new_kind = self.overlay.as_ref().map_or(0, |overlay| overlay.new_kind);
        let kind = KINDS[new_kind];
        let rows: Vec<_> = board
            .fields
            .iter()
            .map(|field| self.field_row(field, cx))
            .collect();
        let shell = cx.entity();
        let extra = match kind {
            FieldKind::Range { .. } => Some("Aralık, örneğin 1-10"),
            _ if kind.has_options() => Some("Seçenekler, virgülle: Düşük, Orta, Yüksek"),
            _ => None,
        };
        div()
            .id("alanlar")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(gap)
            .child(div().font_weight(FontWeight::BOLD).child("Özel alanlar"))
            .when(rows.is_empty(), |this| {
                this.child(
                    div()
                        .text_color(roles.ink_muted)
                        .child("Alan eklersen bu projenin her işinde doldurulabilir."),
                )
            })
            .children(rows)
            .child(
                div()
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .grooved(&roles)
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .children(
                                self.line_field(Slot::NewField, "Alanın adı", cx)
                                    .map(gpui_kit::Styled::flex_1),
                            )
                            .child(
                                div().w(px(140.)).child(
                                    dropdown("alan-turu", "Alanın türü", move |index, _, cx| {
                                        shell.update(cx, |this, cx| {
                                            if let Some(overlay) = &mut this.overlay {
                                                overlay.new_kind = index;
                                                overlay.problem = None;
                                            }
                                            cx.notify();
                                        });
                                    })
                                    .items(KINDS.map(FieldKind::label))
                                    .selected(Some(new_kind)),
                                ),
                            ),
                    )
                    .when_some(extra, |this, hint| {
                        this.child(div().text_color(roles.ink_muted).child(hint))
                            .children(self.line_field(Slot::NewFieldExtra, hint, cx))
                    })
                    .child(div().flex().justify_end().child(
                        button("alan-ekle", "Alan ekle").on_click(cx.listener(
                            |this, _, window, cx| this.add_from(Slot::NewField, window, cx),
                        )),
                    )),
            )
    }

    fn field_row(&self, field: &Field, cx: &Context<Self>) -> impl IntoElement + use<> {
        let id = field.id;
        let shell = cx.entity();
        let muted = cx.skin().roles.ink_muted;
        let about = match field.kind {
            FieldKind::Range { min, max } => {
                format!("Aralık {}-{}", format_number(min), format_number(max))
            }
            kind => kind.label().to_owned(),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().min_w_0().truncate().child(field.name.clone()))
                    .child(div().flex_none().text_color(muted).child(about))
                    .child(div().flex_1())
                    .child(small_close(
                        ("alan-sil", id as u64),
                        format!("Alanı sil: {}", field.name),
                        cx,
                        move |_, cx| {
                            shell.update(cx, |this, cx| {
                                this.set_doomed(Some(Doomed::Field(id)), cx);
                            });
                        },
                    )),
            )
            .when(field.kind.has_options(), |this| {
                this.children(self.line_field(
                    Slot::Options(id),
                    format!("Seçenekler: {}", field.name),
                    cx,
                ))
            })
    }

    fn project_buttons(&self, board: &Board, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let (pad, danger, muted) = (skin.pad(), skin.roles.danger, skin.roles.ink_muted);
        let id = board.project.id;
        let overlay = self.overlay.as_ref();
        let doomed = overlay.and_then(|overlay| overlay.doomed);
        let deletable = self.model.read(cx).can_delete_project(id);
        let message = match doomed {
            Some(Doomed::Project) => {
                Some("Proje, bütün işleri ve notlarıyla silinir. Puanların kalır.".into())
            }
            Some(Doomed::Field(_)) => Some("Alan, işlerdeki değerleriyle birlikte silinir.".into()),
            None => overlay.and_then(|overlay| overlay.problem.clone()),
        };
        let blocked = (message.is_none() && !deletable)
            .then(|| "Süren iş bu projede; o bitmeden proje silinemez.".into());
        let color = if blocked.is_some() { muted } else { danger };
        let row = div()
            .flex_none()
            .px(pad)
            .pb(pad)
            .flex()
            .items_center()
            .gap_2();
        let message = div()
            .flex_1()
            .min_w_0()
            .text_color(color)
            .children(message.or(blocked));
        let Some(doomed) = doomed else {
            return row
                .child(
                    button("proje-sil", "Projeyi sil")
                        .disabled(!deletable)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_doomed(Some(Doomed::Project), cx);
                        })),
                )
                .child(message)
                .child(
                    button("proje-kapat", "Kapat").primary().on_click(
                        cx.listener(|this, _, window, cx| this.close_overlay(window, cx)),
                    ),
                );
        };
        row.child(message)
            .child(
                button("silme-vazgec", "Vazgeç")
                    .on_click(cx.listener(|this, _, _, cx| this.set_doomed(None, cx))),
            )
            .child(button("silme-onay", "Sil").primary().on_click(cx.listener(
                move |this, _, window, cx| {
                    let edit = match doomed {
                        Doomed::Project => {
                            this.close_overlay(window, cx);
                            Edit::DeleteProject(id)
                        }
                        Doomed::Field(field) => {
                            this.set_doomed(None, cx);
                            Edit::DeleteField(field)
                        }
                    };
                    this.model.update(cx, |model, _| model.edit(edit));
                },
            )))
    }

    fn set_doomed(&mut self, doomed: Option<Doomed>, cx: &mut Context<Self>) {
        if let Some(overlay) = &mut self.overlay {
            overlay.doomed = doomed;
        }
        cx.notify();
    }
}
