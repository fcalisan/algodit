//! Pencerenin içeriği: sekmeler ve seçili ekran.

mod activity;
mod board;
mod capture;
mod connection;
mod drawing;
mod farm;
mod focus;
mod ideas;
mod image_place;
mod item;
mod links;
mod menus;
mod notes;
mod overlay;
mod player;
mod records;
mod report;
mod search;
mod settings;
mod sites;
mod sound;
mod stats;
mod today;
mod unlock;
mod vault;

use algodit_core::{day::format_day, focus::Phase, vault::Template};
use gpui_kit::{
    Action, AnyElement, App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, KeyBinding, MouseDownEvent, ParentElement as _, Render, ScrollEvent, ScrollHandle,
    SharedString, Styled as _, Subscription, Window, actions, canvas,
    component::{
        input::{InputEvent, InputState},
        slider::SliderState,
    },
};

use crate::{
    components::{
        dropdown,
        menu::{self, Menu},
        window_frame::{status_bar, tab, tab_page, window_frame},
    },
    model::{Connection, Model, today},
    platform::{
        drawing_window::put_drawings_away,
        window::{in_main_window, open_capture_window, put_items_away},
    },
    screens::{
        activity::ActivityState, board::BoardState, farm::FarmState, ideas::IdeasState,
        overlay::Overlay, records::RecordsState, settings::SettingsForm, vault::VaultForm,
    },
};

pub use capture::Capture;
pub use drawing::DrawingWindow;
pub use image_place::ImagePlace;
pub use item::ItemWindow;
pub use player::Player;
pub use unlock::Unlock;

actions!(
    algodit,
    [
        Quit,
        CloseWindow,
        NewTask,
        CaptureIdea,
        ShowToday,
        ShowBoard,
        ShowFocus,
        ShowIdeas,
        ShowVault,
        ShowActivity,
        ShowFarm,
        ShowSettings,
        ShowDetail,
        OpenSearch,
        CloseOverlay
    ]
);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Today,
    Board,
    Focus,
    Ideas,
    Vault,
    Activity,
    Farm,
    Settings,
}

pub struct Shell {
    model: Entity<Model>,
    screen: Screen,
    /// Bugün listesinde seçili iş.
    selected: Option<i64>,
    list_focus: FocusHandle,
    list_scroll: ScrollHandle,
    /// Bugün ekranı bütün işleri mi gösteriyor?
    all_days: bool,
    /// İleri bir güne eklenen iş. Bugün'de görünmediği için, başka bir şey
    /// yapılana kadar durum çubuğu söyler.
    added: Option<SharedString>,
    quick_add: Entity<InputState>,
    board: BoardState,
    ideas: IdeasState,
    vault: VaultForm,
    records: RecordsState,
    activity: ActivityState,
    farm: FarmState,
    overlay: Option<Overlay>,
    /// Sağ tık menüsü.
    menu: Option<Entity<Menu>>,
    overlay_focus: FocusHandle,
    extra_minutes: Entity<InputState>,
    /// Odak sesinin düzeyi.
    volume: Entity<SliderState>,
    settings: SettingsForm,
    last_phase: Option<Phase>,
    _subscriptions: Vec<Subscription>,
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("cmd-n", NewTask, None),
        // Program öndeyken sistem kısayolu kurulamamışsa da çalışır.
        KeyBinding::new("ctrl-alt-f", CaptureIdea, None),
        KeyBinding::new("cmd-1", ShowToday, None),
        KeyBinding::new("cmd-2", ShowBoard, None),
        KeyBinding::new("cmd-3", ShowFocus, None),
        KeyBinding::new("cmd-4", ShowIdeas, None),
        KeyBinding::new("cmd-5", ShowVault, None),
        KeyBinding::new("cmd-6", ShowActivity, None),
        KeyBinding::new("cmd-7", ShowFarm, None),
        KeyBinding::new("cmd-8", ShowSettings, None),
        KeyBinding::new("cmd-i", ShowDetail, None),
        KeyBinding::new("cmd-o", OpenSearch, None),
        KeyBinding::new("escape", CloseOverlay, None),
    ]);
    dropdown::bind_keys(cx);
    menu::bind_keys(cx);
    // Odaktaki öğe ekrandan kalksa da çalışsınlar diye uygulama genelindedir.
    cx.on_action(|_: &Quit, cx| cx.quit());
    // Kutularda kalan yazı, model son kaydını yapmadan önce ona geçmelidir.
    cx.on_app_quit(|cx| {
        put_items_away(cx);
        put_drawings_away(cx);
        std::future::ready(())
    })
    .detach();
    cx.on_action(|_: &CloseWindow, cx| in_main_window(cx, |_, window, _| window.remove_window()));
    cx.on_action(|_: &CaptureIdea, cx| {
        in_main_window(cx, |shell, _, cx| open_capture_window(&shell.model, cx));
    });
    cx.on_action(|_: &ShowToday, cx| show_screen(Screen::Today, cx));
    cx.on_action(|_: &ShowBoard, cx| show_screen(Screen::Board, cx));
    cx.on_action(|_: &ShowFocus, cx| show_screen(Screen::Focus, cx));
    cx.on_action(|_: &ShowIdeas, cx| show_screen(Screen::Ideas, cx));
    cx.on_action(|_: &ShowVault, cx| show_screen(Screen::Vault, cx));
    cx.on_action(|_: &ShowActivity, cx| show_screen(Screen::Activity, cx));
    cx.on_action(|_: &ShowFarm, cx| show_screen(Screen::Farm, cx));
    cx.on_action(|_: &ShowSettings, cx| show_screen(Screen::Settings, cx));
    // Odak silinen bir düğmede kalmış olsa da Escape en üstteki pencereyi kapatır.
    cx.on_action(|_: &CloseOverlay, cx| {
        in_main_window(cx, |shell, window, cx| {
            shell.close_overlay(window, cx);
        });
    });
    cx.on_action(|_: &OpenSearch, cx| {
        in_main_window(cx, |shell, window, cx| shell.open_search(window, cx));
    });
    cx.on_action(|_: &ShowDetail, cx| {
        in_main_window(cx, |shell, window, cx| {
            if shell.overlay.is_some() {
                return;
            }
            match shell.screen {
                Screen::Today if let Some(id) = shell.selected => shell.open_task(id, window, cx),
                Screen::Board if let Some(id) = shell.board.selected => {
                    shell.open_task(id, window, cx);
                }
                Screen::Ideas if let Some(id) = shell.ideas.selected => {
                    shell.open_idea(id, window, cx);
                }
                Screen::Vault if let Some(id) = shell.picked_record(cx) => {
                    shell.open_record(id, window, cx);
                }
                _ => {}
            }
        });
    });
    cx.on_action(|_: &NewTask, cx| {
        in_main_window(cx, |shell, window, cx| {
            if shell.screen == Screen::Vault {
                return shell.new_record(Template::Login, window, cx);
            }
            let on_board = shell.screen == Screen::Board && shell.model.read(cx).board().is_some();
            let (screen, input) = if shell.screen == Screen::Ideas {
                (Screen::Ideas, shell.ideas.add.clone())
            } else if on_board {
                (Screen::Board, shell.board.add.clone())
            } else {
                (Screen::Today, shell.quick_add.clone())
            };
            shell.show(screen, window, cx);
            input.update(cx, |input, cx| input.focus(window, cx));
        });
    });
}

fn show_screen(screen: Screen, cx: &mut App) {
    in_main_window(cx, move |shell, window, cx| shell.show(screen, window, cx));
}

/// Ana pencerenin kısayolları. Öteki pencereler yakalamazsa arkadaki ana
/// pencere değişirdi.
fn on_main_keys<E: InteractiveElement>(
    element: E,
    act: impl Fn(Box<dyn Action>, &mut Window, &mut App) + Clone + 'static,
) -> E {
    macro_rules! catch {
        ($element:ident, $($action:ty),+) => {{
            $(let $element = {
                let act = act.clone();
                $element.on_action(move |action: &$action, window, cx| {
                    act(action.boxed_clone(), window, cx);
                })
            };)+
            $element
        }};
    }
    catch!(
        element,
        NewTask,
        OpenSearch,
        ShowToday,
        ShowBoard,
        ShowFocus,
        ShowIdeas,
        ShowVault,
        ShowActivity,
        ShowFarm,
        ShowSettings
    )
}

impl Shell {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let quick_add = cx.new(|cx| InputState::new(window, cx).placeholder("Rapor yaz 40dk"));
        let add_card = cx.new(|cx| InputState::new(window, cx).placeholder("Rapor yaz 40dk"));
        let add_idea = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Aklına ne geldi? Başka programdayken: ⌃⌥F")
        });
        let extra_minutes = cx.new(|cx| InputState::new(window, cx).default_value("15"));
        let settings = SettingsForm::new(window, cx);
        let vault = VaultForm::new(window, cx);
        let records = RecordsState::new(window, cx);

        let (volume, on_volume) = sound::volume_slider(window, cx);

        let (shell, main_window) = (cx.weak_entity(), window.window_handle());
        let subscriptions = vec![
            on_volume,
            cx.observe_in(&model, window, Self::on_model_changed),
            cx.subscribe_in(&quick_add, window, |this, _, event, window, cx| {
                match event {
                    InputEvent::PressEnter { .. } => this.add_task(window, cx),
                    // Durum çubuğu yazılanın nasıl anlaşıldığını gösterir.
                    InputEvent::Change => {
                        this.added = None;
                        cx.notify();
                    }
                    _ => {}
                }
            }),
            cx.subscribe_in(
                &add_card,
                window,
                |this, _, event, window, cx| match event {
                    InputEvent::PressEnter { .. } => this.add_card(window, cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            ),
            cx.subscribe_in(&add_idea, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_idea(window, cx);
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
            cx.intercept_keystrokes(move |_, window, cx| {
                if window.window_handle() == main_window {
                    shell.update(cx, Self::on_touched).ok();
                }
            }),
        ];

        let mut shell = Self {
            model,
            screen: Screen::Today,
            selected: None,
            list_focus: cx.focus_handle(),
            list_scroll: ScrollHandle::new(),
            all_days: false,
            added: None,
            quick_add,
            board: BoardState::new(add_card, cx.focus_handle()),
            ideas: IdeasState::new(add_idea, cx.focus_handle()),
            vault,
            records,
            activity: ActivityState::default(),
            farm: FarmState::new(cx.focus_handle()),
            overlay: None,
            menu: None,
            overlay_focus: cx.focus_handle(),
            extra_minutes,
            volume,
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

    /// Kasa ekranındaki her tuş, tıklama ve kaydırma kilidi 5 dakika öteler.
    fn on_touched(&mut self, cx: &mut Context<Self>) {
        if self.screen == Screen::Vault {
            self.model.update(cx, |model, _| model.touch_vault());
        }
    }

    /// Fareyi pencerenin her yerinde dinler: açılan pencere alttakileri örter,
    /// onların kendi dinleyicisi tıklamayı görmez.
    fn mouse_watch(cx: &Context<Self>) -> impl IntoElement + use<> {
        let shell = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let on_click = shell.clone();
                window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                    if phase.capture() {
                        on_click.update(cx, Self::on_touched).ok();
                    }
                });
                window.on_mouse_event(move |_: &ScrollEvent, phase, _, cx| {
                    if phase.capture() {
                        shell.update(cx, Self::on_touched).ok();
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }

    fn on_model_changed(&mut self, _: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let phase = model.active.as_ref().map(|active| active.focus.phase());
        // Yarım kalan iş ya da sorulacak soru varsa Odak ekranı öne gelir.
        let asks = matches!(phase, Some(Phase::AskDone | Phase::Ready));
        let began = self.last_phase.is_none() && phase.is_some();
        if began || (asks && self.last_phase != phase) {
            self.turn_to(Screen::Focus, cx);
        }
        if self.last_phase != phase && self.screen == Screen::Focus && phase.is_some() {
            // Sorulan soru açık bir pencerenin altında kalmasın.
            self.close_overlay(window, cx);
        }
        self.last_phase = phase;

        let model = self.model.read(cx);
        self.board.sync(model.board());
        self.ideas.sync(&model.data.ideas);
        if self
            .selected
            .is_none_or(|id| !self.open_tasks(cx).contains(&id))
        {
            self.select_next_open(cx);
        }
        self.settings.sync(&self.model, window, cx);
        self.sync_volume(window, cx);
        self.sync_vault(window, cx);
        self.sync_records(cx);
        self.sync_overlay(window, cx);
        cx.notify();
    }

    /// Sıradaki açık işi seçer; biten işler listede yukarıda kalır.
    fn select_next_open(&mut self, cx: &App) {
        self.selected = self.open_tasks(cx).first().copied();
        if let Some(index) = self.selected.and_then(|id| self.line_of(id, cx)) {
            self.list_scroll.scroll_to_top_of_item(index);
        }
    }

    /// İşi seçer ve listede görünür yapar.
    fn select(&mut self, id: i64, cx: &App) {
        self.selected = Some(id);
        self.added = None;
        if let Some(index) = self.line_of(id, cx) {
            self.list_scroll.scroll_to_item(index);
        }
    }

    /// Aktivitenin süreleri ve Tarla yalnızca sekmesi açıkken okunur.
    fn turn_to(&mut self, screen: Screen, cx: &mut Context<Self>) {
        if (self.screen == Screen::Activity) != (screen == Screen::Activity) {
            let shown = screen == Screen::Activity;
            self.model
                .update(cx, |model, cx| model.show_activity(shown, cx));
        }
        if (self.screen == Screen::Focus) != (screen == Screen::Focus) {
            let shown = screen == Screen::Focus;
            self.model
                .update(cx, |model, cx| model.show_report(shown, cx));
        }
        if (self.screen == Screen::Farm) != (screen == Screen::Farm) {
            let shown = screen == Screen::Farm;
            self.model.update(cx, |model, _| model.show_farm(shown));
            self.farm.reset();
        }
        self.screen = screen;
        self.added = None;
        self.menu = None;
    }

    fn show(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        self.turn_to(screen, cx);
        self.close_overlay(window, cx);
        self.focus_screen_keys(window, cx);
        cx.notify();
    }

    /// Ok tuşları ve Enter hemen çalışsın.
    fn focus_screen_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        match self.screen {
            Screen::Today => window.focus(&self.list_focus, cx),
            Screen::Board => window.focus(&self.board.focus, cx),
            Screen::Ideas => window.focus(&self.ideas.focus, cx),
            Screen::Vault => self.focus_vault(window, cx),
            Screen::Farm => window.focus(&self.farm.focus, cx),
            _ => {}
        }
    }

    /// İşi başlatıp Odak ekranını açar; başka iş sürüyorsa yalnızca ekranı açar.
    pub(super) fn start_task(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        if model.active.is_none() {
            if model.task(id).is_none_or(|task| task.done) {
                return;
            }
            self.model.update(cx, |model, cx| model.start(id, cx));
        }
        self.show(Screen::Focus, window, cx);
    }

    fn tabs(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        [
            ("sekme-bugun", "Bugün", Screen::Today),
            ("sekme-board", "Board", Screen::Board),
            ("sekme-odak", "Odak", Screen::Focus),
            ("sekme-fikirler", "Fikirler", Screen::Ideas),
            ("sekme-kasa", "Kasa", Screen::Vault),
            ("sekme-aktivite", "Aktivite", Screen::Activity),
            ("sekme-tarla", "Tarla", Screen::Farm),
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
            Screen::Board => self.board_status(cx),
            Screen::Ideas => self.ideas_status(cx),
            Screen::Vault => self.vault_status(cx),
            Screen::Activity => self.activity_status(cx),
            Screen::Farm if self.farm.is_stats => self.stats_status(cx),
            Screen::Farm => self.farm_status(cx),
            _ => self.today_status(cx),
        };
        cells.push(format_day(today(), today()).into());
        (cells, false)
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = window_frame(None, cx, |window, _| window.remove_window());
        if !matches!(self.model.read(cx).connection, Connection::Ready) {
            return frame.child(self.connection_screen(cx));
        }
        let content = match self.screen {
            Screen::Today => self.today_screen(cx).into_any_element(),
            Screen::Board => self.board_screen(cx),
            Screen::Focus => self.focus_screen(window, cx).into_any_element(),
            Screen::Ideas => self.ideas_screen(cx).into_any_element(),
            Screen::Vault => self.vault_screen(cx),
            Screen::Activity => self.activity_screen(cx).into_any_element(),
            Screen::Farm if self.farm.is_stats => self.stats_screen(cx),
            Screen::Farm => self.farm_screen(cx).into_any_element(),
            Screen::Settings => self.settings_screen(cx).into_any_element(),
        };
        let tabs = self.tabs(cx);
        let (cells, failed) = self.status(cx);
        let overlay = self.overlay_layer(window, cx);
        frame
            .child(Self::mouse_watch(cx))
            .child(tab_page(tabs, content, cx))
            .child(status_bar(cells, failed, cx))
            .children(overlay)
            .children(self.menu.clone())
    }
}
