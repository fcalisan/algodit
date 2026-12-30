//! Odak: dakika alanı, sayaç, "bitti mi?" sorusu ve mola.

use std::time::{Duration, SystemTime};

use algodit_core::{
    focus::Phase,
    scoring,
    task::{format_clock, format_estimate},
};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{Button, button, dialog, text_field},
        display::display,
        minute_field::minute_field,
        pixel::{logo, wheat},
    },
    model::{Active, Model},
    screens::{Screen, Shell},
    theme::{ActiveSkin as _, Lettering as _},
};

const MAX_EXTRA_MINUTES: u64 = 24 * 60;
/// Pencere yüksekliğinin alan ve ses satırı dışında kalan kısmı: başlık, sekme,
/// sayaç, düğmeler.
const CHROME_HEIGHT: f32 = 370.;

impl Shell {
    pub(super) fn focus_screen(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let view = window.viewport_size();
        let skin = cx.skin();
        let sound_row = skin.shape.control + f32::from(skin.pad());
        let height = (f32::from(view.height) - CHROME_HEIGHT - sound_row).max(120.);
        let report = self.round_report(height, cx);
        let model = self.model.read(cx);
        let Some(active) = &model.active else {
            return self.empty_focus(report, cx);
        };
        let phase = active.focus.phase();
        let field = report.unwrap_or_else(|| {
            minute_field(
                &active.focus.track(SystemTime::now()),
                f32::from(view.width) - 120.,
                height,
                &cx.skin().roles,
            )
        });
        let screen = div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center();
        let board = self.board(active, model, field, cx);
        if phase == Phase::AskDone {
            let question = self.done_question(cx);
            return screen
                .child(board)
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(question),
                )
                .into_any_element();
        }
        let buttons = self.focus_buttons(phase, cx);
        screen
            .gap(cx.skin().pad())
            .child(board)
            .child(div().flex().gap_2().children(buttons))
            .child(self.sound_row(cx))
            .into_any_element()
    }

    pub(super) fn focus_status(&self, cx: &App) -> Vec<SharedString> {
        let model = self.model.read(cx);
        let Some(active) = &model.active else {
            let mut cells = vec!["Sayaç boşta".into()];
            cells.extend(model.sound_status());
            return cells;
        };
        let focus = &active.focus;
        let rate = model.data.settings.points_per_minute;
        let next_break = focus
            .track(SystemTime::now())
            .into_iter()
            .find(|part| part.is_break && part.passed.is_zero());
        let first = match focus.phase() {
            Phase::Focus => match next_break {
                Some(part) => format!("Sırada {} mola", format_estimate(Some(part.length))),
                None => "Son tur".to_owned(),
            },
            Phase::Paused => "Duraklatıldı".to_owned(),
            Phase::AskDone => "Yanıt bekleniyor".to_owned(),
            Phase::Break { .. } => "Mola".to_owned(),
            Phase::Ready => "Mola bitti".to_owned(),
            Phase::Idle => "Sayaç boşta".to_owned(),
        };
        let points = scoring::points(focus.planned(), rate);
        let mut cells = vec![first.into(), format!("Bu tur {points} puan").into()];
        cells.extend(lock_status(model));
        cells.extend(model.sound_status());
        cells
    }

    /// Mayın Tarlası gövdesi: üstte göstergeler, altta dakika alanı.
    fn board(&self, active: &Active, model: &Model, field: AnyElement, cx: &App) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let now = SystemTime::now();
        let clock = format_clock(active.focus.time_left(now));
        let points = model.data.points;
        let toggle = self.model.clone();
        let subtitle = match active.focus.phase() {
            Phase::Break { .. } if active.focus.task_done() => "İş bitti, mola".to_owned(),
            Phase::Break { .. } => "Mola".to_owned(),
            Phase::Ready => "Mola bitti".to_owned(),
            Phase::Paused => "Duraklatıldı".to_owned(),
            _ => format!("Bu tur {}", format_estimate(Some(active.focus.planned()))),
        };
        div()
            .flex()
            .flex_col()
            .gap(skin.pad())
            .max_w_full()
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(skin.pad())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(skin.font.size_title))
                            .strong(cx.skin())
                            .child(active.title.clone()),
                    )
                    .child(div().flex_none().child(subtitle)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(14.))
                    .p(px(14.))
                    .raised(&roles)
                    .child(
                        div()
                            .w_full()
                            .min_w(px(420.))
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(12.))
                            .py(px(10.))
                            .sunken(&roles)
                            .child(display(
                                "puan",
                                format!("{points:03}"),
                                format!("{points} puan"),
                                50.,
                                &roles,
                            ))
                            .child(
                                div()
                                    .id("basak-dugmesi")
                                    .role(Role::Button)
                                    .aria_label("Duraklat ya da devam et")
                                    .size(px(62.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(roles.surface)
                                    .raised(&roles)
                                    .active(move |style| style.pushed(&roles))
                                    .cursor_pointer()
                                    .on_click(move |_, _, cx| {
                                        toggle.update(cx, |model, cx| model.toggle_pause(cx));
                                    })
                                    .child(logo(48., roles.accent, roles.growth, &roles))
                                    .test_support(),
                            )
                            .child(display(
                                "sayac",
                                clock.clone(),
                                format!("Kalan süre {clock}"),
                                50.,
                                &roles,
                            )),
                    )
                    .child(field),
            )
            .into_any_element()
    }

    fn focus_buttons(&self, phase: Phase, cx: &mut Context<Self>) -> Vec<Button> {
        let act = |button: Button, action: fn(&mut Model, &mut Context<Model>)| {
            let model = self.model.clone();
            button.on_click(move |_, _, cx| model.update(cx, action))
        };
        let done = self
            .model
            .read(cx)
            .active
            .as_ref()
            .is_some_and(|a| a.focus.task_done());
        let mut buttons = Vec::new();
        match phase {
            Phase::Focus | Phase::Paused => {
                let label = if phase == Phase::Focus {
                    "Duraklat"
                } else {
                    "Devam et"
                };
                buttons.push(act(button("bitir", "Bitir"), Model::stop));
                buttons.push(act(
                    button("duraklat", label).primary(),
                    Model::toggle_pause,
                ));
            }
            Phase::Break { .. } => {
                if !done {
                    buttons.push(act(button("birak", "Şimdilik bırak"), Model::leave));
                }
                buttons.push(act(button("kisalt", "-5 dk"), |m, cx| {
                    m.change_break(-5, cx)
                }));
                buttons.push(act(button("uzat", "+5 dk"), |m, cx| m.change_break(5, cx)));
                buttons.push(act(
                    button("mola-atla", "Molayı atla").primary(),
                    Model::skip_break,
                ));
            }
            Phase::Ready => {
                buttons.push(act(button("birak", "Şimdilik bırak"), Model::leave));
                buttons.push(act(
                    button("devam", "Devam et").primary(),
                    Model::toggle_pause,
                ));
            }
            Phase::AskDone | Phase::Idle => {}
        }
        buttons
    }

    fn done_question(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let model = self.model.clone();
        dialog("İş bitti mi?")
            .child("Bittiyse iş kapanır. Bitmediyse ek süre yaz, moladan sonra devam edersin.")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child("Ek süre:")
                    .child(text_field(&self.extra_minutes, "Ek süre", cx).w(px(64.)))
                    .child("dk"),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(button("bitmedi", "Hayır, süre ekle").on_click(
                        cx.listener(|this, _, window, cx| this.answer_not_done(window, cx)),
                    ))
                    .child(
                        button("bitti", "Evet, bitti")
                            .primary()
                            .on_click(move |_, _, cx| {
                                model.update(cx, |model, cx| model.confirm_done(cx));
                            }),
                    ),
            )
    }

    pub(super) fn answer_not_done(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.extra_minutes.read(cx).value();
        let minutes = typed
            .trim()
            .parse::<u64>()
            .unwrap_or(0)
            .min(MAX_EXTRA_MINUTES);
        let extra = Duration::from_secs(minutes * 60);
        let accepted = self.model.update(cx, |model, cx| model.not_done(extra, cx));
        if !accepted {
            // Süre gerekli: kutuya geri dön.
            self.extra_minutes.update(cx, |input, cx| {
                input.set_value("15", window, cx);
                input.focus(window, cx);
            });
        }
    }

    fn empty_focus(&self, report: Option<AnyElement>, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let picture = report.unwrap_or_else(|| {
            div()
                .w(px(80.))
                .h(px(180.))
                .child(wheat(0, false, &skin.roles))
                .into_any_element()
        });
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(skin.pad())
            .child(picture)
            .child("Çalışan iş yok. Bugün listesinden birini seçip Başla'ya bas.")
            .child(
                button("bugune-don", "Bugün listesi").primary().on_click(
                    cx.listener(|this, _, window, cx| this.show(Screen::Today, window, cx)),
                ),
            )
            .child(self.sound_row(cx))
            .into_any_element()
    }
}

/// Süren izinler, yoksa kaç programın kilitli olduğu.
fn lock_status(model: &Model) -> Option<SharedString> {
    let (apps, sites) = (model.locked_apps().count(), model.locked_sites().len());
    if apps + sites == 0 || !model.is_lock_on() {
        return None;
    }
    let open: Vec<_> = model
        .permits()
        .map(|(name, left)| match left {
            Some(_) => format!("{name} {}", format_estimate(left)),
            None => format!("{name} iş bitene kadar"),
        })
        .collect();
    Some(match open.is_empty() {
        true if sites == 0 => format!("{apps} program kilitli").into(),
        true if apps == 0 => format!("{sites} site kilitli").into(),
        true => format!("{apps} program, {sites} site kilitli").into(),
        false => format!("Açık: {}", open.join(", ")).into(),
    })
}
