//! İstatistik: bir haftanın ya da ayın odağı, projeleri ve tahminleri.
//! Tarla sekmesinin öteki yüzüdür.

use std::time::Duration;

use algodit_core::{
    day::Place,
    day::{format_place, format_short_day, short_weekday},
    stats::{Change, Finished, Range, Source, Summary, Unit, whole_minutes},
    task::format_estimate,
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Div, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px, relative,
};
use jiff::civil::Date;

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{Half, button, list_heading},
        note_toolbar::Hint,
    },
    model::today,
    screens::{Shell, activity::spent},
    theme::{ActiveSkin as _, Lettering as _},
};

/// En uzun günün çubuğu.
const PLOT: f32 = 92.;
/// Çubuğun üstündeki süre.
const VALUE: f32 = 18.;
const BAR: f32 = 44.;
const PROJECTS: f32 = 340.;
const TIME: f32 = 92.;
const SHARE: f32 = 84.;
const NUMBER: f32 = 92.;

impl Shell {
    pub(super) fn stats_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        let gap = cx.skin().gap();
        let range = self.stats_range();
        let summary = self.stats_summary(range, cx);
        div()
            .id("istatistik")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(gap)
            .track_focus(&self.farm.focus)
            .on_key_down(cx.listener(Self::on_stats_key))
            .child(self.range_bar(range, cx))
            .children(summary.map(|summary| {
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap(gap)
                    .child(day_chart(&summary, range, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .gap(gap)
                            .child(project_panel(&summary, cx))
                            .child(estimate_panel(&summary, cx)),
                    )
            }))
            .into_any_element()
    }

    pub(super) fn stats_status(&self, cx: &App) -> Vec<SharedString> {
        let total = |unit, name| {
            let summary = self.stats_summary(Range::of(unit, today()), cx);
            let total = summary.map(|summary| spent(summary.total));
            SharedString::from(total.map_or(String::new(), |total| format!("{name} {total}")))
        };
        vec![total(Unit::Week, "Bu hafta"), total(Unit::Month, "Bu ay")]
    }

    /// Tarla ile İstatistik arasında geçiş; ikisinde de aynı yerdedir.
    pub(super) fn farm_switch(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let side = |id, label, stats, half| {
            button(id, label)
                .half(half)
                .pressed(self.farm.is_stats == stats)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.farm.is_stats = stats;
                    window.focus(&this.farm.focus, cx);
                    cx.notify();
                }))
        };
        div()
            .flex_none()
            .flex()
            .joined(&cx.skin().roles)
            .child(side("tarla-basaklar", "Tarla", false, Half::Left))
            .child(side("tarla-istatistik", "İstatistik", true, Half::Right))
    }

    fn stats_range(&self) -> Range {
        Range::of(self.farm.unit, self.farm.stats_day.unwrap_or(today()))
    }

    fn stats_summary(&self, range: Range, cx: &App) -> Option<Summary> {
        let data = &self.model.read(cx).data;
        let since = data.farm.as_ref()?.first(today());
        Some(Summary::new(data.stats.as_ref()?, range, since, today()))
    }

    fn show_range(&mut self, range: Range, cx: &mut Context<Self>) {
        let is_now = range.contains(today());
        self.farm.stats_day = (!is_now).then_some(range.first);
        cx.notify();
    }

    /// Kaydın başladığı aralıktan geriye gidilmez.
    fn earlier_range(&self, cx: &App) -> Option<Range> {
        let farm = self.model.read(cx).data.farm.as_ref()?;
        let range = self.stats_range();
        (range.first > farm.first(today())).then(|| range.before())
    }

    fn range_bar(&self, range: Range, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let switch = self.farm_switch(cx);
        let earlier = self.earlier_range(cx);
        let turn = |id, label, to: Option<Range>| {
            button(id, label)
                .disabled(to.is_none())
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(to) = to {
                        this.show_range(to, cx);
                    }
                }))
        };
        let unit = |id, label, unit, half| {
            button(id, label)
                .half(half)
                .pressed(self.farm.unit == unit)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.farm.unit = unit;
                    cx.notify();
                }))
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child(switch)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px_2()
                    .truncate()
                    .strong(cx.skin())
                    .child(range.title(today())),
            )
            .child(turn("istatistik-onceki", "Önceki", earlier))
            .child(turn("istatistik-sonraki", "Sonraki", range.after(today())))
            .child(
                div()
                    .flex()
                    .joined(&cx.skin().roles)
                    .child(unit("istatistik-hafta", "Hafta", Unit::Week, Half::Left))
                    .child(unit("istatistik-ay", "Ay", Unit::Month, Half::Right)),
            )
    }

    fn on_stats_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let to = match event.keystroke.key.as_str() {
            "left" => self.earlier_range(cx),
            "right" => self.stats_range().after(today()),
            _ => return,
        };
        cx.stop_propagation();
        if let Some(to) = to {
            self.show_range(to, cx);
        }
    }
}

/// Toplam, önceki aralıkla fark ve gün gün çubuklar.
fn day_chart(summary: &Summary, range: Range, cx: &App) -> Div {
    let skin = cx.skin();
    let roles = skin.roles;
    let longest = summary.longest();
    let mut facts = Vec::new();
    if let Some((day, time)) = longest.filter(|_| summary.active_days() > 1) {
        facts.push(format!("{} günde", summary.active_days()));
        facts.push(format!(
            "en uzunu {}, {}",
            format_short_day(day),
            spent(time)
        ));
    }
    facts.extend(
        summary
            .change
            .map(|c| change_text(c, summary.total, range.unit)),
    );
    let title = match longest {
        Some(_) => format!("{} odak", spent(summary.total)),
        None => "Odak yok".into(),
    };
    let longest = longest.map_or(Duration::ZERO, |(_, time)| time);
    let days = summary.days.iter();
    let columns = days.map(|(day, time)| day_column(*day, *time, longest, range.unit, cx));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .p(px(2.))
        .bg(roles.field)
        .sunken(&roles)
        .child(
            div()
                .h(px(skin.shape.row))
                .px(px(10.))
                .flex()
                .items_center()
                .gap(px(20.))
                .child(div().flex_none().strong(skin).child(title))
                .child(div().min_w_0().truncate().child(facts.join(" · "))),
        )
        .child(
            div()
                .id("istatistik-gunleri")
                .role(Role::List)
                .aria_label("Günlerin odağı")
                .px(px(10.))
                .pb(px(4.))
                .flex()
                .items_end()
                .children(columns.collect::<Vec<_>>()),
        )
}

/// Çubuk, taban çizgisi ve günün adı. Ayın çubuklarında süre yer bulamaz,
/// üstüne gelince yazar.
fn day_column(day: Date, time: Duration, longest: Duration, unit: Unit, cx: &App) -> AnyElement {
    let skin = cx.skin();
    let roles = skin.roles;
    let small = px(skin.font.size_small);
    let today = today();
    let share = time.as_secs_f32() / longest.as_secs_f32().max(1.);
    let name = match unit {
        Unit::Week => format!("{} {}", short_weekday(day), day.day()),
        Unit::Month => day.day().to_string(),
    };
    // Bugünden sonrası `Place::of` için bugündür.
    let place = match day > today {
        true => Place::Ahead(day),
        false => Place::of(Some(day), None, today),
    };
    let label = format!("{}: {}", format_place(place, today), spent(time));
    let value = (unit == Unit::Week && !time.is_zero()).then(|| spent(time));
    div()
        .id(SharedString::from(format!("istatistik-{day}")))
        .role(Role::ListItem)
        .aria_label(label.clone())
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .w_full()
                .h(px(PLOT + VALUE))
                .flex()
                .flex_col()
                .items_center()
                .justify_end()
                .border_b_1()
                .border_color(roles.ink_muted)
                .children(value.map(|value| {
                    div()
                        .h(px(VALUE))
                        .whitespace_nowrap()
                        .text_size(small)
                        .child(value)
                }))
                .when(!time.is_zero(), |this| {
                    this.child(
                        div()
                            .flex_none()
                            .w(relative(0.7))
                            .max_w(px(BAR))
                            .h(px((share * (PLOT - 1.)).max(2.)))
                            .bg(roles.focus),
                    )
                }),
        )
        .child(
            div()
                .pt(px(2.))
                .text_size(small)
                .whitespace_nowrap()
                .text_color(match day == today {
                    true => roles.ink,
                    false => roles.ink_muted,
                })
                .when(day == today, |this| this.strong(skin))
                .child(name),
        )
        .when(!time.is_zero(), |this| {
            this.tooltip(move |_, cx| cx.new(|_| Hint(label.clone().into())).into())
        })
        .test_support()
        .into_any_element()
}

fn panel(cx: &App) -> Div {
    let roles = cx.skin().roles;
    div()
        .min_h_0()
        .flex()
        .flex_col()
        .p(px(2.))
        .bg(roles.field)
        .sunken(&roles)
}

fn empty(text: &'static str, cx: &App) -> Div {
    div()
        .p(px(10.))
        .text_color(cx.skin().roles.ink_muted)
        .child(text)
}

fn project_panel(summary: &Summary, cx: &App) -> Div {
    let skin = cx.skin();
    let roles = skin.roles;
    let times = summary.sources.iter().map(|(_, time)| *time);
    let longest = times.max().unwrap_or_default().as_secs_f32().max(1.);
    let rows = summary.sources.iter().map(|(source, time)| {
        let is_project = matches!(source, Source::Project { .. });
        let (bar, ink) = match is_project {
            true => (roles.focus, roles.ink),
            false => (roles.ink_muted, roles.ink_muted),
        };
        div()
            .flex_none()
            .h(px(skin.shape.row))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(10.))
            .text_color(ink)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(source.name().to_owned()),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(TIME))
                    .text_right()
                    .child(spent(*time)),
            )
            .child(
                div().flex_none().w(px(SHARE)).child(
                    div()
                        .h(px(12.))
                        .min_w(px(2.))
                        .w(relative(time.as_secs_f32() / longest))
                        .bg(bar),
                ),
            )
    });
    panel(cx)
        .flex_none()
        .w(px(PROJECTS))
        .child(list_heading("Proje", skin).flex_none())
        .child(
            div()
                .id("istatistik-projeleri")
                .role(Role::List)
                .aria_label("Projelerin odağı")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(rows)
                .when(summary.sources.is_empty(), |this| {
                    this.child(empty("Odak süresi projelere burada dağılır.", cx))
                }),
        )
}

fn estimate_panel(summary: &Summary, cx: &App) -> Div {
    let skin = cx.skin();
    let roles = skin.roles;
    let number = |text: String| {
        let cell = div().flex_none().w(px(NUMBER)).text_right();
        cell.whitespace_nowrap().child(text)
    };
    let rows = summary.finished.iter().map(|finished| {
        div()
            .flex_none()
            .h(px(skin.shape.row))
            .px(px(10.))
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(finished.title.clone()),
            )
            .child(number(format_estimate(Some(finished.estimate))))
            .child(number(spent(finished.worked)))
            .child(number(difference(finished)))
    });
    let heading = |label| {
        list_heading(label, skin)
            .flex_none()
            .w(px(NUMBER))
            .text_right()
    };
    let note = (summary.unfocused > 0)
        .then(|| format!("{} iş odaksız bitti, sayılmadı.", summary.unfocused));
    panel(cx)
        .flex_1()
        .min_w_0()
        .child(
            div()
                .flex_none()
                .flex()
                .child(list_heading("Biten iş", skin).flex_1())
                .child(heading("Tahmin"))
                .child(heading("Odak"))
                .child(heading("Fark")),
        )
        .child(
            div()
                .id("istatistik-tahminleri")
                .role(Role::List)
                .aria_label("Biten işlerin tahmini ve odağı")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(rows)
                .when(summary.finished.is_empty(), |this| {
                    this.child(empty(
                        "Süre yazdığın işi odakla bitirince burada görünür.",
                        cx,
                    ))
                })
                .children(note.map(|note| {
                    div()
                        .px(px(10.))
                        .py(px(4.))
                        .text_color(roles.ink_muted)
                        .child(note)
                })),
        )
        .children((!summary.finished.is_empty()).then(|| {
            div()
                .flex_none()
                .h(px(skin.shape.row))
                .px(px(10.))
                .flex()
                .items_center()
                .border_t_1()
                .border_color(roles.ink_muted)
                .child(div().truncate().strong(skin).child(estimate_text(summary)))
        }))
}

/// `geçen haftanın aynı günlerinden 20 dk fazla`
fn change_text(change: Change, total: Duration, unit: Unit) -> String {
    let (than, equal) = match (unit, change.is_partial) {
        (Unit::Week, true) => (
            "geçen haftanın aynı günlerinden",
            "geçen haftanın aynı günleriyle",
        ),
        (Unit::Month, true) => ("geçen ayın aynı günlerinden", "geçen ayın aynı günleriyle"),
        (Unit::Week, false) => ("önceki haftadan", "önceki haftayla"),
        (Unit::Month, false) => ("önceki aydan", "önceki ayla"),
    };
    let gap = spent(total.abs_diff(change.earlier));
    match total.cmp(&change.earlier) {
        std::cmp::Ordering::Greater => format!("{than} {gap} fazla"),
        std::cmp::Ordering::Less => format!("{than} {gap} az"),
        std::cmp::Ordering::Equal => format!("{equal} eşit"),
    }
}

fn difference(finished: &Finished) -> String {
    let worked = whole_minutes(finished.worked);
    let gap = spent(worked.abs_diff(finished.estimate));
    match worked.cmp(&finished.estimate) {
        std::cmp::Ordering::Greater => format!("+{gap}"),
        std::cmp::Ordering::Less => format!("-{gap}"),
        std::cmp::Ordering::Equal => gap,
    }
}

/// `4 iş: tahmin 2 sa, odak 2 sa 30 dk, %25 fazla`
fn estimate_text(summary: &Summary) -> String {
    let (estimate, worked) = summary.estimated();
    let ratio = worked.as_secs_f64() / estimate.as_secs_f64().max(1.);
    let percent = ((ratio - 1.) * 100.).round() as i64;
    let gap = match percent {
        0 => "tahmin tuttu".into(),
        1.. => format!("%{percent} fazla"),
        _ => format!("%{} az", -percent),
    };
    format!(
        "{} iş: tahmin {}, odak {}, {gap}",
        summary.finished.len(),
        format_estimate(Some(estimate)),
        spent(worked),
    )
}
