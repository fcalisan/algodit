//! Odak karnesi: biten turun süresi hangi programlarda geçti?

use algodit_core::focus::Phase;
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    components::bevel::Bevel as _,
    screens::{
        Shell,
        activity::{spent, time_row},
        overlay::Kind,
    },
    theme::{ActiveSkin as _, Lettering as _},
};

const WIDTH: f32 = 588.;

impl Shell {
    /// Molada ve sayaç boştayken biten turun karnesi. `height`'tan uzun olmaz,
    /// sığmayan programlar kaydırılır.
    pub(super) fn round_report(&self, height: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let model = self.model.read(cx);
        let phase = model.active.as_ref().map(|active| active.focus.phase());
        if !matches!(phase, None | Some(Phase::Break { .. } | Phase::Ready)) {
            return None;
        }
        let report = model.activity.report()?.clone();
        let is_tracking = model.data.apps.iter().any(|app| app.enabled);
        let skin = cx.skin();
        let roles = skin.roles;
        let row = px(skin.shape.row);
        let empty = if is_tracking {
            "Bu turda seçtiğin programlardan hiçbiri öne gelmedi."
        } else {
            "Karne için Aktivite sekmesindeki Programlar düğmesiyle program seç."
        };
        let longest = report.apps.first().map_or(report.rest, |app| app.spent);
        let longest = longest.max(report.rest);
        let rows: Vec<_> = report
            .apps
            .iter()
            .map(|app| {
                let id = app.app_id;
                time_row(app.name.clone().into(), app.spent, longest, roles.focus, cx)
                    .flex_none()
                    .id(("karne", id.unsigned_abs()))
                    .role(Role::Button)
                    .aria_label(format!("{}: {}", app.name, spent(app.spent)))
                    .tab_index(0)
                    .cursor_pointer()
                    .focus_visible(|style| style.border_1().border_color(roles.accent_line))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_overlay(Kind::ReportApp(id), window, cx);
                    }))
                    .test_support()
            })
            .collect();
        let has_rest = !rows.is_empty() && !report.rest.is_zero();
        let mut title = format!("Son tur: {} odak", spent(report.focused));
        if !rows.is_empty() {
            title += &format!(", {} seçtiğin programlarda", spent(report.tracked()));
        }
        let table = div()
            .w(px(WIDTH))
            .max_w_full()
            .max_h(px(height))
            .flex()
            .flex_col()
            .p(px(2.))
            .bg(roles.field)
            .sunken(&roles)
            .child(
                div()
                    .flex_none()
                    .h(row)
                    .flex()
                    .items_center()
                    .px(px(10.))
                    .strong(cx.skin())
                    .child(title),
            )
            .child(
                div()
                    .id("karne")
                    .role(Role::List)
                    .aria_label("Son turun programları")
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .when(rows.is_empty(), |this| {
                        this.child(
                            div()
                                .px(px(10.))
                                .pb(px(10.))
                                .text_color(roles.ink_muted)
                                .child(empty),
                        )
                    })
                    .children(rows),
            )
            // Program çoksa da görünür.
            .when(has_rest, |this| {
                let rest = time_row(
                    "Sayılmayan".into(),
                    report.rest,
                    longest,
                    roles.ink_muted,
                    cx,
                );
                this.child(rest.flex_none().text_color(roles.ink_muted))
            });
        Some(table.into_any_element())
    }
}
