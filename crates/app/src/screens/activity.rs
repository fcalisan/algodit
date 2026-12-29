//! Aktivite: seçilen programlarda geçen süre, ayrıntısı ve program seçimi.

use std::time::Duration;

use algodit_core::{
    day::format_day, db::activity::Part, editor_title::is_editor, lock::can_lock, site::is_browser,
    task::format_estimate,
};
use gpui_kit::{
    AnyElement, App, Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, Rgba,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, prelude::FluentBuilder as _, px, relative,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{Button, button, checkbox, list_heading},
        window_frame::child_window,
    },
    model::{Period, today},
    platform::{accessibility, browser, front_app},
    screens::{Shell, overlay::Kind},
    theme::{ActiveSkin as _, Lettering as _, Skin},
};

const NAME_WIDTH: f32 = 230.;
const TIME_WIDTH: f32 = 120.;
const CHECK_WIDTH: f32 = 64.;

#[derive(Default)]
pub(super) struct ActivityState {
    /// Program penceresi açılırken açık olan programlar.
    running: Vec<front_app::App>,
}

/// Programlar penceresinin satırı.
struct Choice {
    bundle_id: String,
    name: String,
    tracked: bool,
    locked: bool,
}

impl Shell {
    pub(super) fn activity_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let activity = &self.model.read(cx).activity;
        let problem = activity.problem();
        let roles = cx.skin().roles;
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(cx.skin().gap())
            .child(self.period_bar(cx))
            .child(self.app_times(cx))
            .children(self.permission_notes(cx))
            .children(
                problem.map(|problem| div().flex_none().text_color(roles.danger).child(problem)),
            )
    }

    /// Eksik izinler: neyin okunamadığı ve izin düğmesi.
    fn permission_notes(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let note = |text: String, button: Button| {
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().min_w_0().child(text))
                .child(button)
        };
        let model = self.model.read(cx);
        let editors = model.activity.is_blind().then(|| {
            note(
                "Süre sayılıyor ama proje ve dil okunamıyor: Erişilebilirlik izni kapalı.".into(),
                button("aktivite-izin", "İzin ver").on_click(cx.listener(|this, _, _, cx| {
                    this.model.read(cx).ask_accessibility();
                    // Listede zaten duran programa macOS yeniden sormaz.
                    cx.open_url(accessibility::SETTINGS);
                })),
            )
        });
        let browser = model.blocked_browser().map(|(bundle_id, name)| {
            let bundle_id = bundle_id.to_string();
            let ask = cx.listener(move |this, _, _, cx| {
                let bundle_id = bundle_id.clone();
                let asked = this
                    .model
                    .update(cx, |model, cx| model.ask_automation(bundle_id, cx));
                cx.spawn(async move |_, cx| {
                    if !asked.await {
                        cx.update(|cx| cx.open_url(browser::SETTINGS));
                    }
                })
                .detach();
            });
            note(
                format!("{name} süresi sayılıyor ama site okunamıyor: Otomasyon izni kapalı."),
                button("aktivite-site-izni", "İzin ver").on_click(ask),
            )
        });
        editors.into_iter().chain(browser).collect()
    }

    pub(super) fn activity_status(&self, cx: &App) -> Vec<SharedString> {
        let model = self.model.read(cx);
        let tracked = model.data.apps.iter().filter(|app| app.enabled).count();
        let total = model.activity.times().iter().map(|app| app.spent).sum();
        vec![
            match tracked {
                0 => "Takip kapalı".into(),
                count => format!("{count} program takip ediliyor").into(),
            },
            format!("Toplam {}", spent(total)).into(),
        ]
    }

    /// Gösterilen gün ve gün düğmeleri.
    fn period_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let period = self.model.read(cx).activity.period();
        let turn = |id: &'static str, label: &'static str, to: Option<Period>| {
            button(id, label)
                .disabled(to.is_none())
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(to) = to {
                        this.model.update(cx, |model, cx| model.show_period(to, cx));
                    }
                }))
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .strong(cx.skin())
                    .child(period_name(period)),
            )
            .child(turn("aktivite-onceki", "Önceki", Some(period.before())))
            .child(
                turn("aktivite-bugun", "Bugün", Some(Period::TODAY))
                    .pressed(period == Period::TODAY),
            )
            .child(turn("aktivite-sonraki", "Sonraki", period.after()))
            .child(
                turn("aktivite-hafta", "Son 7 gün", Some(Period::Week))
                    .pressed(period == Period::Week),
            )
            .child(
                button("aktivite-programlar", "Programlar").on_click(cx.listener(
                    |this, _, window, cx| {
                        this.activity.running = front_app::running();
                        this.open_overlay(Kind::Apps, window, cx);
                    },
                )),
            )
            .child(
                button("aktivite-siteler", "Siteler")
                    .on_click(cx.listener(|this, _, window, cx| this.open_sites(window, cx))),
            )
    }

    fn app_times(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let model = self.model.read(cx);
        let is_tracking = model.data.apps.iter().any(|app| app.enabled);
        let empty = match model.activity.period() {
            _ if !model.activity.is_read() => "",
            Period::TODAY if is_tracking => {
                "Bugün henüz süre yok. Seçtiğin bir program öne gelince saymaya başlar."
            }
            Period::TODAY => {
                "Hiçbir program takip edilmiyor. Süresi sayılacakları Programlar düğmesiyle seç."
            }
            Period::Day(_) => "O gün için kayıt yok.",
            Period::Week => "Son 7 günde kayıt yok.",
        };
        let apps = model.activity.times().to_vec();
        let longest = apps.first().map_or(Duration::ZERO, |app| app.spent);
        let rows: Vec<_> = apps
            .into_iter()
            .map(|app| {
                let id = app.app_id;
                time_row(app.name.clone().into(), app.spent, longest, roles.focus, cx)
                    .id(("aktivite", id.unsigned_abs()))
                    .role(Role::Button)
                    .aria_label(format!("{}: {}", app.name, spent(app.spent)))
                    .tab_index(0)
                    .cursor_pointer()
                    .focus_visible(|style| style.border_1().border_color(roles.accent_line))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_overlay(Kind::AppTime(id), window, cx);
                    }))
                    .test_support()
            })
            .collect();
        let skin = cx.skin().clone();
        let heading = |label| list_heading(label, &skin);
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
                    .child(heading("Program").w(px(NAME_WIDTH)))
                    .child(heading("Süre").flex_1()),
            )
            .child(
                div()
                    .id("aktivite-listesi")
                    .role(Role::List)
                    .aria_label("Programların süreleri")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .when(rows.is_empty(), |this| {
                        this.child(div().p(px(24.)).text_color(roles.ink_muted).child(empty))
                    })
                    .children(rows),
            )
    }

    // ----- Programın ayrıntısı -----

    /// `in_round` ise Aktivite'nin seçili günleri değil, son tur gösterilir.
    pub(super) fn app_time_window(
        &self,
        id: i64,
        in_round: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let skin = cx.skin();
        let (roles, gap, pad) = (skin.roles, skin.gap(), skin.pad());
        let model = self.model.read(cx);
        let app = model.data.apps.iter().find(|app| app.id == id)?;
        let name = SharedString::from(app.name.clone());
        let when = if in_round { "Bu turda" } else { "Bu günlerde" };
        let empty = if is_editor(&app.bundle_id) {
            format!("{when} proje ve dil okunamadı.")
        } else if is_browser(&app.bundle_id) {
            format!("{when} site okunamadı.")
        } else {
            "Bu programın yalnızca toplam süresi kaydediliyor.".into()
        };
        let (period, times) = if in_round {
            let report = model.activity.report();
            (
                "Son tur".into(),
                report.map_or(&[][..], |report| &report.apps),
            )
        } else {
            let period = period_name(model.activity.period());
            (period, model.activity.times())
        };
        // Pencere açıkken gün dönerse programın süresi kalmayabilir.
        let time = times.iter().find(|app| app.app_id == id);
        let total = time.map_or(Duration::ZERO, |app| app.spent);
        let parts = time.map_or(Vec::new(), |app| app.parts.clone());
        let has_details = parts.iter().any(|part| part_name(part).is_some());
        let longest = parts.first().map_or(Duration::ZERO, |part| part.spent);
        let rows: Vec<_> = parts
            .iter()
            .filter(|_| has_details)
            .map(|part| {
                let name = part_name(part).unwrap_or_else(|| "Ayrıntısız".into());
                time_row(name, part.spent, longest, roles.focus, cx)
            })
            .collect();
        let shell = cx.entity();
        let window = child_window(name, cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w(px(560.))
        .h(px(360.))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p(pad)
                .flex()
                .flex_col()
                .gap(gap)
                .child(
                    div()
                        .strong(cx.skin())
                        .child(format!("{period}: {}", spent(total))),
                )
                .child(
                    div()
                        .id("aktivite-ayrintisi")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .bg(roles.field)
                        .sunken(&roles)
                        .when(rows.is_empty(), |this| {
                            this.child(div().p(px(24.)).text_color(roles.ink_muted).child(empty))
                        })
                        .children(rows),
                )
                .child(
                    div()
                        .flex()
                        .map(|this| {
                            if in_round {
                                // Silme bütün günleri kapsar, turda yanıltırdı.
                                return this.justify_end();
                            }
                            let delete = button("aktivite-sil", "Kayıtları sil");
                            this.justify_between().child(delete.on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.open_overlay(Kind::DeleteActivity(id), window, cx);
                                },
                            )))
                        })
                        .child(button("aktivite-kapat", "Kapat").primary().on_click(
                            cx.listener(|this, _, window, cx| this.close_overlay(window, cx)),
                        )),
                ),
        );
        Some(window.into_any_element())
    }

    pub(super) fn delete_activity_window(
        &self,
        id: i64,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let app = self
            .model
            .read(cx)
            .data
            .apps
            .iter()
            .find(|app| app.id == id)?;
        let name = &app.name;
        let after = if app.enabled {
            " Program takip edilmeye devam eder."
        } else {
            ""
        };
        let message = format!(
            "“{name}” programının bütün günlerdeki kayıtları silinsin mi? Geri getirilemez.{after}"
        );
        Some(self.confirm_delete(
            "Kayıtları sil",
            message,
            move |model| model.delete_activity(id),
            cx,
        ))
    }

    // ----- Program seçimi -----

    /// Açık programlar ile daha önce seçilenler, ada göre.
    fn app_choices(&self, cx: &App) -> Vec<Choice> {
        let tracked = &self.model.read(cx).data.apps;
        let is_known = |id: &String| tracked.iter().any(|app| app.bundle_id == *id);
        let running = self.activity.running.iter();
        let mut choices: Vec<_> = tracked
            .iter()
            .map(|app| Choice {
                bundle_id: app.bundle_id.clone(),
                name: app.name.clone(),
                tracked: app.enabled,
                locked: app.locked,
            })
            .chain(
                running
                    .filter(|app| !is_known(&app.bundle_id))
                    .map(|app| Choice {
                        bundle_id: app.bundle_id.clone(),
                        name: app.name.clone(),
                        tracked: false,
                        locked: false,
                    }),
            )
            .collect();
        choices.sort_by_key(|choice| choice.name.to_lowercase());
        choices
    }

    fn app_row(&self, choice: Choice, cx: &App) -> Div {
        let Choice {
            bundle_id,
            name,
            tracked,
            locked,
        } = choice;
        let id = |column: &str| SharedString::from(format!("{column}-{bundle_id}"));
        let track = {
            let (model, bundle_id, name) = (self.model.clone(), bundle_id.clone(), name.clone());
            move |_: &mut Window, cx: &mut App| {
                model.update(cx, |model, cx| {
                    model.set_tracked(bundle_id.clone(), name.clone(), !tracked, cx);
                });
            }
        };
        let lock = {
            let (model, bundle_id, name) = (self.model.clone(), bundle_id.clone(), name.clone());
            move |_: &mut Window, cx: &mut App| {
                model.update(cx, |model, _| {
                    model.set_locked(bundle_id.clone(), name.clone(), !locked);
                });
            }
        };
        let label = |column: &str| format!("{name}: {column}");
        let cell = || div().flex_none().w(px(CHECK_WIDTH)).flex().justify_center();
        div()
            .h(px(cx.skin().shape.row))
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(10.))
                    .truncate()
                    .child(name.clone()),
            )
            .child(cell().child(checkbox(id("program"), label("süre"), tracked, cx, track)))
            .child(
                cell().children(
                    can_lock(&bundle_id)
                        .then(|| checkbox(id("kilit"), label("kilit"), locked, cx, lock)),
                ),
            )
    }

    pub(super) fn apps_window(&self, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let (roles, gap, pad) = (skin.roles, skin.gap(), skin.pad());
        let choices = self.app_choices(cx);
        let rows: Vec<_> = choices
            .into_iter()
            .map(|choice| self.app_row(choice, cx))
            .collect();
        let note = if self.model.read(cx).is_lock_on() {
            "Odak sürerken kilit eklenir, kaldırılmaz."
        } else {
            "Listede olmayan programı aç, sonra bu pencereyi yeniden aç."
        };
        let shell = cx.entity();
        child_window("Programlar", cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w(px(440.))
        .h(px(440.))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p(pad)
                .flex()
                .flex_col()
                .gap(gap)
                .child("Süre: önde geçen zaman. Kilit: odakta açılmaz.")
                .child(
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
                                .child(list_heading("Program", skin).flex_1())
                                .child(check_heading("Süre", skin))
                                .child(check_heading("Kilit", skin)),
                        )
                        .child(
                            div()
                                .id("program-listesi")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .children(rows),
                        ),
                )
                .child(div().text_color(roles.ink_muted).child(note))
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

/// Onay kutusu sütununun başlığı.
fn check_heading(label: &'static str, skin: &Skin) -> Div {
    list_heading(label, skin)
        .flex_none()
        .w(px(CHECK_WIDTH))
        .text_center()
}

/// Ad, süre ve en uzun süreye oranlı çubuk.
pub(super) fn time_row(
    name: SharedString,
    time: Duration,
    longest: Duration,
    bar: Rgba,
    cx: &App,
) -> Div {
    let skin = cx.skin();
    let share = time.as_secs_f32() / longest.as_secs_f32().max(1.);
    let cell = || div().flex_none().px(px(10.)).truncate();
    div()
        .h(px(skin.shape.row))
        .flex()
        .items_center()
        .child(cell().w(px(NAME_WIDTH)).child(name))
        .child(cell().w(px(TIME_WIDTH)).child(spent(time)))
        .child(
            div().flex_1().min_w_0().pr(px(10.)).child(
                div()
                    .h(px(12.))
                    .min_w(px(2.))
                    .w(relative(share.min(1.)))
                    .bg(bar),
            ),
        )
}

fn period_name(period: Period) -> SharedString {
    match period {
        Period::TODAY => "Bugün".into(),
        Period::Day(_) => format_day(period.days(today()).0, today()).into(),
        Period::Week => "Son 7 gün".into(),
    }
}

/// `algodit · Rust` ya da `github.com`. Ayrıntı yoksa boştur.
fn part_name(part: &Part) -> Option<SharedString> {
    let known = [&part.project, &part.language, &part.site];
    let known: Vec<_> = known.into_iter().flatten().map(String::as_str).collect();
    (!known.is_empty()).then(|| known.join(" · ").into())
}

/// Tam dakikalar yazılır; başlamış ilk dakika da görünür.
pub(super) fn spent(time: Duration) -> String {
    let minutes = time.as_secs() / 60;
    if minutes == 0 && !time.is_zero() {
        return "1 dk'dan az".into();
    }
    format_estimate(Some(Duration::from_secs(minutes * 60)))
}
