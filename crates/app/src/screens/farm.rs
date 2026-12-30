//! Tarla: her günün başağı. Her ay bir sıradır, bu ay en üsttedir.

use algodit_core::{
    day::{Place, format_place, month_name},
    farm::Farm,
    stats::Unit,
};
use gpui_kit::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Role, ScrollStrategy, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, UniformListScrollHandle, Window, div,
    prelude::FluentBuilder as _, px, uniform_list,
};
use jiff::{ToSpan as _, civil::Date};

use crate::{
    components::{bevel::Bevel as _, pixel::wheat},
    model::today,
    screens::{Shell, activity::spent},
    theme::{ActiveSkin as _, Lettering as _},
};

const MONTH_WIDTH: f32 = 92.;
/// Başak burada desenin kendi boyundadır: her piksel bir nokta.
const WHEAT: (f32, f32) = (17., 58.);
const SOIL: f32 = 2.;
const ROW: f32 = 94.;

pub(super) struct FarmState {
    /// Seçili gün. Boşsa bugündür, gece yarısı onunla birlikte ilerler.
    selected: Option<Date>,
    scroll: UniformListScrollHandle,
    /// Başaklar yerine istatistik gösteriliyor.
    pub(super) is_stats: bool,
    pub(super) unit: Unit,
    /// İstatistiği gösterilen haftanın ya da ayın bir günü. Boşsa bugündür.
    pub(super) stats_day: Option<Date>,
    pub(super) focus: FocusHandle,
}

impl FarmState {
    pub(super) fn new(focus: FocusHandle) -> Self {
        Self {
            selected: None,
            scroll: UniformListScrollHandle::new(),
            is_stats: false,
            unit: Unit::default(),
            stats_day: None,
            focus,
        }
    }

    /// Sekme her açılışta bugünü gösterir.
    pub(super) fn reset(&mut self) {
        self.selected = None;
        self.stats_day = None;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
    }
}

impl Shell {
    pub(super) fn farm_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(cx.skin().gap())
            .child(div().flex_none().flex().child(self.farm_switch(cx)))
            .child(self.month_list(cx))
            .child(self.day_summary(cx))
    }

    pub(super) fn farm_status(&self, cx: &App) -> Vec<SharedString> {
        let Some(farm) = &self.model.read(cx).data.farm else {
            return vec!["".into()];
        };
        vec![
            format!(
                "Bu ay {} dolu başak",
                farm.full_since(today().first_of_month())
            )
            .into(),
            format!("Toplam {} dolu başak", farm.full_since(Date::MIN)).into(),
        ]
    }

    fn farm<'a>(&self, cx: &'a App) -> Option<&'a Farm> {
        self.model.read(cx).data.farm.as_ref()
    }

    fn month_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let count = self.farm(cx).map_or(0, |farm| farm.months(today()).len());
        let rows = cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
            let today = today();
            let months = this.farm(cx).map(|farm| farm.months(today));
            let months = months.unwrap_or_default();
            let shown = months.get(range).unwrap_or_default();
            shown
                .iter()
                .map(|month| this.month_row(*month, today, cx))
                .collect()
        });
        div()
            .id("tarla")
            .role(Role::ListBox)
            .aria_label("Günlerin başakları")
            .flex_1()
            .min_h_0()
            .p(px(2.))
            .bg(roles.field)
            .sunken(&roles)
            .track_focus(&self.farm.focus)
            .tab_index(0)
            .on_key_down(cx.listener(Self::on_farm_key))
            .child(
                uniform_list("tarla-aylari", count, rows)
                    .size_full()
                    .track_scroll(&self.farm.scroll),
            )
    }

    fn month_row(&self, month: Date, today: Date, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let muted = skin.roles.ink_muted;
        let small = px(skin.font.size_small);
        let name = div()
            .flex_none()
            .w(px(MONTH_WIDTH))
            .pl(px(12.))
            .pt(px(24.))
            .child(div().strong(skin).child(month_name(month)))
            .child(
                div()
                    .text_size(small)
                    .text_color(muted)
                    .child(month.year().to_string()),
            );
        // Kısa ayın sonu boş kalır: bütün aylarda aynı gün aynı hizadadır.
        let days = (1..=31).map(|day| match month.with().day(day).build() {
            Ok(day) => self.day_plot(day, today, cx),
            Err(_) => div().flex_1().into_any_element(),
        });
        div()
            .h(px(ROW))
            .w_full()
            .pt(px(8.))
            .pr(px(10.))
            .flex()
            .child(name)
            .children(days.collect::<Vec<_>>())
            .into_any_element()
    }

    /// Bir gün: başak, toprak ve günün sayısı. Puansız gün boş topraktır,
    /// yalnızca bugünün başağı baştan görünür.
    fn day_plot(&self, day: Date, today: Date, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let model = self.model.read(cx);
        let farm = self.farm(cx);
        let is_open = farm.is_some_and(|farm| (farm.first(today)..=today).contains(&day));
        let plot = farm.and_then(|farm| farm.plot(day));
        let grows = plot.filter(|plot| plot.points > 0 || day == today);
        let selected = is_open && self.farm.selected.unwrap_or(today) == day;
        let body = div()
            .id(SharedString::from(format!("tarla-{day}")))
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w(px(WHEAT.0))
                    .h(px(WHEAT.1))
                    .children(grows.map(|plot| {
                        let growing = day == today && model.active.is_some();
                        wheat(plot.grains(), growing, &roles)
                    })),
            )
            .child(div().w_full().h(px(SOIL)).bg(roles.focus_edge))
            .child(
                div()
                    .text_size(px(skin.font.size_small - 1.))
                    .text_color(if selected { roles.ink } else { roles.ink_muted })
                    .when(selected, |this| this.strong(skin))
                    .child(day.day().to_string()),
            );
        if !is_open {
            return body.into_any_element();
        }
        let label = match plot {
            Some(plot) => format!("{} puan, hedef {}", plot.points, plot.goal),
            None => "puan yok".into(),
        };
        body.role(Role::ListBoxOption)
            .aria_label(format!("{}: {label}", day_title(day, today)))
            .aria_selected(selected)
            .cursor_pointer()
            // Dolgu yeşil sapı gizlerdi; seçim çerçevedir.
            .when(selected, |this| {
                this.child(
                    div()
                        .absolute()
                        .top(px(-4.))
                        .bottom(px(4.))
                        .left_0()
                        .right_0()
                        .border_1()
                        .border_color(roles.accent_line),
                )
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.farm.selected = Some(day);
                window.focus(&this.farm.focus, cx);
                cx.notify();
            }))
            .test_support()
            .into_any_element()
    }

    /// Seçili günün özeti. Hepsi o gün yazılmış sayılardır, sonradan değişmez.
    fn day_summary(&self, cx: &App) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let today = today();
        let day = self.farm.selected.unwrap_or(today);
        let plot = self.farm(cx).and_then(|farm| farm.plot(day));
        let facts = match plot {
            Some(plot) => vec![
                format!("{} puan, hedef {}", plot.points, plot.goal),
                format!("{} odak", spent(plot.focused)),
                format!("{}/{} görev tamam", plot.challenges_done, plot.challenges),
            ],
            None if self.farm(cx).is_some() => vec!["O gün puan yok".into()],
            None => Vec::new(),
        };
        div()
            .id("tarla-ozeti")
            .flex_none()
            .h(px(28.))
            .flex()
            .items_center()
            .gap(px(28.))
            .child(div().strong(skin).child(day_title(day, today)))
            .children(facts)
    }

    /// Yan oklar günü, yukarı ve aşağı oklar ayı değiştirir.
    fn on_farm_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        // Yeni aylar yukarıdadır.
        let by = match event.keystroke.key.as_str() {
            "left" => (-1).day(),
            "right" => 1.day(),
            "up" => 1.month(),
            "down" => (-1).month(),
            _ => return,
        };
        let today = today();
        let Some(farm) = self.farm(cx) else {
            return;
        };
        let day = farm.step(self.farm.selected.unwrap_or(today), by, today);
        let row = farm
            .months(today)
            .iter()
            .position(|month| *month == day.first_of_month());
        self.farm.selected = Some(day);
        if let Some(row) = row {
            self.farm
                .scroll
                .scroll_to_item(row, ScrollStrategy::Nearest);
        }
        cx.stop_propagation();
        cx.notify();
    }
}

/// `Dün, 28 Aralık Pazartesi`. Tarlada ileri gün seçilemez.
fn day_title(day: Date, today: Date) -> String {
    format_place(Place::of(Some(day), None, today), today)
}
