//! Aktivite: seçilen programlarda geçen süre ve program seçimi.

use std::time::Duration;

use algodit_core::{db::activity::AppTime, task::format_estimate};
use gpui_kit::{
    AnyElement, App, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, checkbox},
        window_frame::child_window,
    },
    platform::front_app,
    screens::{Shell, overlay::Kind},
    theme::ActiveSkin as _,
};

const TIME_WIDTH: f32 = 140.;

#[derive(Default)]
pub(super) struct ActivityState {
    /// Program penceresi açılırken açık olan programlar.
    running: Vec<front_app::App>,
}

impl Shell {
    pub(super) fn activity_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let activity = &self.model.read(cx).activity;
        let problem = activity.problem.clone();
        let roles = cx.skin().roles;
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(cx.skin().gap())
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(FontWeight::BOLD)
                            .child("Bugün"),
                    )
                    .child(
                        button("aktivite-programlar", "Programlar").on_click(cx.listener(
                            |this, _, window, cx| {
                                this.activity.running = front_app::running();
                                this.open_overlay(Kind::Apps, window, cx);
                            },
                        )),
                    ),
            )
            .child(self.app_times(cx))
            .children(
                problem.map(|problem| div().flex_none().text_color(roles.danger).child(problem)),
            )
    }

    pub(super) fn activity_status(&self, cx: &App) -> Vec<SharedString> {
        let model = self.model.read(cx);
        let tracked = model.data.apps.iter().filter(|app| app.enabled).count();
        let total = model.activity.today.iter().map(AppTime::spent).sum();
        vec![
            match tracked {
                0 => "Takip kapalı".into(),
                count => format!("{count} program takip ediliyor").into(),
            },
            format!("Bugün {}", spent(total)).into(),
        ]
    }

    fn app_times(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let (roles, row_height) = (skin.roles, skin.shape.row);
        let model = self.model.read(cx);
        let empty = if model.data.apps.iter().any(|app| app.enabled) {
            "Bugün henüz süre yok. Seçtiğin bir program öne gelince saymaya başlar."
        } else {
            "Hiçbir program takip edilmiyor. Süresi sayılacakları Programlar düğmesiyle seç."
        };
        let heading = |label: &'static str| {
            div()
                .px(px(10.))
                .py(px(6.))
                .bg(roles.surface)
                .raised(&roles)
                .child(label)
        };
        let rows: Vec<_> = model
            .activity
            .today
            .iter()
            .map(|app| {
                let cell = || div().px(px(10.)).truncate();
                div()
                    .id(("aktivite", app.app_id.unsigned_abs()))
                    .role(Role::ListItem)
                    .aria_label(format!("{}: {}", app.name, spent(app.spent())))
                    .h(px(row_height))
                    .flex()
                    .items_center()
                    .child(cell().flex_1().min_w_0().child(app.name.clone()))
                    .child(
                        cell()
                            .flex_none()
                            .w(px(TIME_WIDTH))
                            .child(spent(app.spent())),
                    )
                    .test_support()
            })
            .collect();
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .p(px(2.))
            .bg(roles.field)
            .sunken(&roles)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .child(heading("Program").flex_1())
                    .child(heading("Süre").w(px(TIME_WIDTH))),
            )
            .child(
                div()
                    .id("aktivite-listesi")
                    .role(Role::List)
                    .aria_label("Bugünün süreleri")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .when(rows.is_empty(), |this| {
                        this.child(div().p(px(24.)).text_color(roles.ink_muted).child(empty))
                    })
                    .children(rows),
            )
    }

    // ----- Program seçimi -----

    /// Açık programlar ile daha önce seçilenler, ada göre: kimlik, ad, seçili mi.
    fn app_choices(&self, cx: &App) -> Vec<(String, String, bool)> {
        let tracked = &self.model.read(cx).data.apps;
        let is_known = |id: &String| tracked.iter().any(|app| app.bundle_id == *id);
        let running = self.activity.running.iter();
        let mut choices: Vec<_> = tracked
            .iter()
            .map(|app| (app.bundle_id.clone(), app.name.clone(), app.enabled))
            .chain(
                running
                    .filter(|app| !is_known(&app.bundle_id))
                    .map(|app| (app.bundle_id.clone(), app.name.clone(), false)),
            )
            .collect();
        choices.sort_by_key(|(_, name, _)| name.to_lowercase());
        choices
    }

    pub(super) fn apps_window(&self, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let (roles, gap, pad, row_height) = (skin.roles, skin.gap(), skin.pad(), skin.shape.row);
        let rows: Vec<_> = self
            .app_choices(cx)
            .into_iter()
            .map(|(bundle_id, name, enabled)| {
                let model = self.model.clone();
                let label = SharedString::from(name.clone());
                let id = SharedString::from(format!("program-{bundle_id}"));
                let turn = move |_: &mut Window, cx: &mut App| {
                    model.update(cx, |model, _| {
                        model.set_tracked(bundle_id.clone(), name.clone(), !enabled);
                    });
                };
                div()
                    .h(px(row_height))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(checkbox(id, label.clone(), enabled, cx, turn))
                    .child(div().min_w_0().truncate().child(label))
            })
            .collect();
        let shell = cx.entity();
        child_window("Takip edilen programlar", cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w(px(440.))
        .h(px(420.))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p(pad)
                .flex()
                .flex_col()
                .gap(gap)
                .child("Yalnızca seçtiklerinin süresi sayılır.")
                .child(
                    div()
                        .id("program-listesi")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .bg(roles.field)
                        .sunken(&roles)
                        .children(rows),
                )
                .child(
                    div()
                        .text_color(roles.ink_muted)
                        .child("Listede olmayan programı aç, sonra bu pencereyi yeniden aç."),
                )
                .child(
                    div().flex().justify_end().child(
                        button("programlar-kapat", "Kapat")
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close_overlay(window, cx);
                            })),
                    ),
                ),
        )
        .into_any_element()
    }
}

/// Tam dakikalar yazılır; başlamış ilk dakika da görünür.
fn spent(time: Duration) -> String {
    let minutes = time.as_secs() / 60;
    if minutes == 0 && !time.is_zero() {
        return "1 dk'dan az".into();
    }
    format_estimate(Some(Duration::from_secs(minutes * 60)))
}
