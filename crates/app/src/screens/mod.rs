//! Pencerenin içeriği: sekmeler ve seçili ekran.

mod connection;
mod focus;
mod settings;
mod today;

use algodit_core::focus::Phase;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, IntoElement, KeyBinding,
    ParentElement as _, Render, ScrollHandle, SharedString, Subscription, Window, actions,
    component::input::{InputEvent, InputState},
};

use crate::{
    components::window_frame::{status_bar, tab, tab_page, window_frame},
    model::{Connection, Model},
    platform::window::in_main_window,
    screens::settings::SettingsForm,
};

actions!(
    algodit,
    [
        Quit,
        CloseWindow,
        NewTask,
        ShowToday,
        ShowFocus,
        ShowSettings
    ]
);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Today,
    Focus,
    Settings,
}

pub struct Shell {
    model: Entity<Model>,
    screen: Screen,
    /// Bugün listesinde seçili iş.
    selected: Option<i64>,
    list_focus: FocusHandle,
    list_scroll: ScrollHandle,
    quick_add: Entity<InputState>,
    extra_minutes: Entity<InputState>,
    settings: SettingsForm,
    last_phase: Option<Phase>,
    _subscriptions: Vec<Subscription>,
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("cmd-n", NewTask, None),
        KeyBinding::new("cmd-1", ShowToday, None),
        KeyBinding::new("cmd-2", ShowFocus, None),
        KeyBinding::new("cmd-3", ShowSettings, None),
    ]);
    // Odaktaki öğe ekrandan kalksa da çalışsınlar diye uygulama genelindedir.
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &CloseWindow, cx| in_main_window(cx, |_, window, _| window.remove_window()));
    cx.on_action(|_: &ShowToday, cx| {
        in_main_window(cx, |shell, window, cx| {
            shell.show(Screen::Today, window, cx)
        });
    });
    cx.on_action(|_: &ShowFocus, cx| {
        in_main_window(cx, |shell, window, cx| {
            shell.show(Screen::Focus, window, cx)
        });
    });
    cx.on_action(|_: &ShowSettings, cx| {
        in_main_window(cx, |shell, window, cx| {
            shell.show(Screen::Settings, window, cx)
        });
    });
    cx.on_action(|_: &NewTask, cx| {
        in_main_window(cx, |shell, window, cx| {
            shell.show(Screen::Today, window, cx);
            shell
                .quick_add
                .update(cx, |input, cx| input.focus(window, cx));
        });
    });
}

impl Shell {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let quick_add = cx.new(|cx| InputState::new(window, cx).placeholder("Rapor yaz 40dk"));
        let extra_minutes = cx.new(|cx| InputState::new(window, cx).default_value("15"));
        let settings = SettingsForm::new(window, cx);

        let subscriptions = vec![
            cx.observe_in(&model, window, Self::on_model_changed),
            cx.subscribe_in(&quick_add, window, |this, _, event, window, cx| {
                match event {
                    InputEvent::PressEnter { .. } => this.add_task(window, cx),
                    // Durum çubuğu yazılanın nasıl anlaşıldığını gösterir.
                    InputEvent::Change => cx.notify(),
                    _ => {}
                }
            }),
            cx.subscribe_in(&extra_minutes, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.answer_not_done(window, cx);
                }
            }),
            cx.observe_window_activation(window, |this, _, cx| {
                this.model
                    .update(cx, |model, _| model.reload_if_day_changed());
            }),
        ];

        let mut shell = Self {
            model,
            screen: Screen::Today,
            selected: None,
            list_focus: cx.focus_handle(),
            list_scroll: ScrollHandle::new(),
            quick_add,
            extra_minutes,
            settings,
            last_phase: None,
            _subscriptions: subscriptions,
        };
        shell.on_model_changed(shell.model.clone(), window, cx);
        shell
            .quick_add
            .update(cx, |input, cx| input.focus(window, cx));
        shell
    }

    fn on_model_changed(&mut self, _: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let phase = model.active.as_ref().map(|active| active.focus.phase());
        // Yarım kalan iş ya da sorulacak soru varsa Odak ekranı öne gelir.
        let asks = matches!(phase, Some(Phase::AskDone | Phase::Ready));
        let began = self.last_phase.is_none() && phase.is_some();
        if began || (asks && self.last_phase != phase) {
            self.screen = Screen::Focus;
        }
        self.last_phase = phase;

        let gone = |id| {
            !model
                .data
                .tasks
                .iter()
                .any(|task| task.id == id && !task.done)
        };
        if self.selected.is_none_or(gone) {
            self.select_next_open(cx);
        }
        self.settings.sync(&self.model, window, cx);
        cx.notify();
    }

    /// Sıradaki açık işi seçer; biten işler listede yukarıda kalır.
    fn select_next_open(&mut self, cx: &App) {
        let tasks = &self.model.read(cx).data.tasks;
        let next = tasks.iter().position(|task| !task.done);
        self.selected = next.map(|index| tasks[index].id);
        if let Some(index) = next {
            self.list_scroll.scroll_to_top_of_item(index);
        }
    }

    /// İşi seçer ve listede görünür yapar.
    fn select(&mut self, id: i64, cx: &App) {
        self.selected = Some(id);
        let tasks = &self.model.read(cx).data.tasks;
        if let Some(index) = tasks.iter().position(|task| task.id == id) {
            self.list_scroll.scroll_to_item(index);
        }
    }

    fn show(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        self.screen = screen;
        if screen == Screen::Today {
            // Ok tuşları ve Enter hemen çalışsın.
            window.focus(&self.list_focus, cx);
        }
        cx.notify();
    }

    fn tabs(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        [
            ("sekme-bugun", "Bugün", Screen::Today),
            ("sekme-odak", "Odak", Screen::Focus),
            ("sekme-ayarlar", "Ayarlar", Screen::Settings),
        ]
        .into_iter()
        .map(|(id, label, screen)| {
            let shell = cx.entity();
            tab(id, label, self.screen == screen, cx, move |window, cx| {
                shell.update(cx, |this, cx| this.show(screen, window, cx));
            })
        })
        .collect()
    }

    fn status(&self, cx: &App) -> (Vec<SharedString>, bool) {
        let model = self.model.read(cx);
        if let Some(error) = &model.error {
            return (vec![format!("Kaydedilemedi: {error}").into()], true);
        }
        let mut cells = match self.screen {
            Screen::Focus => self.focus_status(cx),
            _ => self.today_status(cx),
        };
        cells.push(date_label(&jiff::ZonedDateTime::now()).into());
        (cells, false)
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = window_frame(cx);
        if !matches!(self.model.read(cx).connection, Connection::Ready) {
            return frame.child(self.connection_screen(cx));
        }
        let content = match self.screen {
            Screen::Today => self.today_screen(cx).into_any_element(),
            Screen::Focus => self.focus_screen(window, cx).into_any_element(),
            Screen::Settings => self.settings_screen(cx).into_any_element(),
        };
        let tabs = self.tabs(cx);
        let (cells, failed) = self.status(cx);
        frame
            .child(tab_page(tabs, content, cx))
            .child(status_bar(cells, failed, cx))
    }
}

/// `28 Aralık Pazartesi`
fn date_label(now: &jiff::ZonedDateTime) -> String {
    const MONTHS: [&str; 12] = [
        "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
        "Kasım", "Aralık",
    ];
    const DAYS: [&str; 7] = [
        "Pazartesi",
        "Salı",
        "Çarşamba",
        "Perşembe",
        "Cuma",
        "Cumartesi",
        "Pazar",
    ];
    let month = MONTHS[now.month() as usize - 1];
    let day = DAYS[now.weekday().to_monday_zero_offset() as usize];
    format!("{} {month} {day}", now.day())
}
