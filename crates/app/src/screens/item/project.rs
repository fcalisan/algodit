//! Proje özellikleri penceresi: ad, sütunlar ve özel alanlar.

use algodit_core::{
    db::board::{Board, Edit},
    fields::{Field, FieldKind, format_number},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use super::{
    Doomed, ItemWindow,
    lines::{KINDS, Slot, option_names},
};
use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, text_field},
        dropdown::dropdown,
        title_bar::small_close,
    },
    theme::{ActiveSkin as _, Lettering as _},
};

impl ItemWindow {
    pub(super) fn sync_project(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        let board = self.model.read(cx).open_project(id)?.clone();
        let title = format!("Proje özellikleri: {}", board.project.name);
        self.line(
            Slot::ProjectName,
            board.project.name,
            "Projenin adı",
            window,
            cx,
        );
        self.line(Slot::NewColumn, String::new(), "Yeni sütun", window, cx);
        self.line(Slot::NewField, String::new(), "Alanın adı", window, cx);
        self.line(Slot::NewFieldExtra, String::new(), "", window, cx);
        for column in board.columns {
            self.line(
                Slot::Column(column.id),
                column.name,
                "Sütunun adı",
                window,
                cx,
            );
        }
        for field in board.fields.iter().filter(|field| field.kind.has_options()) {
            self.line(Slot::Options(field.id), option_names(field), "", window, cx);
        }
        Some(title.into())
    }

    pub(super) fn project_content(
        &self,
        id: i64,
        cx: &mut Context<Self>,
    ) -> Option<Vec<AnyElement>> {
        let board = self.model.read(cx).open_project(id)?.clone();
        let pad = cx.skin().pad();
        let content = div()
            .flex_1()
            .min_h_0()
            .p(pad)
            .flex()
            .gap(pad)
            .child(self.project_columns(&board, cx))
            .child(self.project_fields(&board, cx));
        let buttons = self.project_buttons(&board, cx);
        Some(vec![content.into_any_element(), buttons.into_any_element()])
    }

    fn line_field(
        &self,
        slot: Slot,
        label: impl Into<SharedString>,
        cx: &Context<Self>,
    ) -> Option<gpui_kit::Div> {
        let input = self.input(slot)?;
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
            .child(div().strong(cx.skin()).child("Ad"))
            .children(self.line_field(Slot::ProjectName, "Projenin adı", cx))
            .child(div().strong(cx.skin()).child("Sütunlar"))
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
        let new_kind = self.new_kind;
        let kind = KINDS[new_kind];
        let rows: Vec<_> = board
            .fields
            .iter()
            .map(|field| self.field_row(field, cx))
            .collect();
        let this = cx.entity();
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
            .child(div().strong(cx.skin()).child("Özel alanlar"))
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
                                        this.update(cx, |this, cx| {
                                            this.new_kind = index;
                                            this.problem = None;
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
        let this = cx.entity();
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
                        move |window, cx| {
                            this.update(cx, |this, cx| {
                                this.set_doomed(Some(Doomed::Field(id)), window, cx);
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
        let doomed = self.doomed;
        let deletable = self.model.read(cx).can_delete_project(id);
        let message = match doomed {
            Some(Doomed::Item) => {
                Some("Proje, bütün işleri ve notlarıyla silinir. Puanların kalır.".into())
            }
            Some(Doomed::Field(_)) => Some("Alan, işlerdeki değerleriyle birlikte silinir.".into()),
            None => self.shown_problem(cx),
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
                        .on_click(cx.listener(|this, _, window, cx| this.ask_delete(window, cx))),
                )
                .child(message)
                .child(
                    button("proje-kapat", "Kapat")
                        .primary()
                        .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                );
        };
        row.child(message)
            .child(
                button("silme-vazgec", "Vazgeç")
                    .on_click(cx.listener(|this, _, window, cx| this.set_doomed(None, window, cx))),
            )
            .child(button("silme-onay", "Sil").primary().on_click(cx.listener(
                move |this, _, window, cx| match doomed {
                    Doomed::Item => this.delete(window, cx),
                    Doomed::Field(field) => {
                        this.set_doomed(None, window, cx);
                        this.model
                            .update(cx, |model, _| model.edit(Edit::DeleteField(field)));
                    }
                },
            )))
    }
}
