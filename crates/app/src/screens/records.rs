//! Kasanın içi: süzme, liste ve kayıt penceresi.

use std::rc::Rc;

use algodit_core::vault::{Line, Record, Template, Text};
use algodit_editor::{EditorEvent, EditorView};
use gpui_kit::{
    AnyElement, App, AppContext as _, ClickEvent, Context, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _,
    Window,
    component::input::{Copy, Cut, InputEvent, InputState},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, list_heading, text_field},
        note_toolbar::note_toolbar,
        table_menu::OpenMenu,
        title_bar::small_close,
        window_frame::child_window,
    },
    model::VaultView,
    screens::{
        Shell,
        notes::{is_web_link, note_field, note_view, title_field},
        overlay::Kind,
    },
    theme::ActiveSkin as _,
};

const TITLE_WIDTH: f32 = 340.;
const NAME_WIDTH: f32 = 150.;
const COPIED: &str = "Kopyalandı. 30 saniye sonra panodan silinir.";
/// Beş satır; fazlası kaydırılır, nota yer kalsın.
const LINES_HEIGHT: f32 = 180.;
type Add = fn(&(), &mut Window, &mut App);
const NO_IMAGES: Option<(Add, Add)> = None;

pub(super) struct RecordsState {
    pub(super) focus: FocusHandle,
    selected: Option<i64>,
    filter: Entity<InputState>,
    scroll: ScrollHandle,
    _subscription: Subscription,
}

impl RecordsState {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let filter =
            cx.new(|cx| InputState::new(window, cx).placeholder("Başlık, bilgi ya da not"));
        let subscription = cx.subscribe_in(
            &filter,
            window,
            |this: &mut Shell, _, event, window, cx| match event {
                InputEvent::Change => {
                    this.sync_records(cx);
                    this.scroll_to_picked(cx);
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    if let Some(id) = this.picked_record(cx) {
                        this.open_record(id, window, cx);
                    }
                }
                _ => {}
            },
        );
        Self {
            focus: cx.focus_handle(),
            selected: None,
            filter,
            scroll: ScrollHandle::new(),
            _subscription: subscription,
        }
    }
}

/// Kayıt penceresindeki bir satırın kutuları. Pencere açılırken bir kez kurulur.
pub(super) struct RecordLine {
    name: Entity<InputState>,
    value: Entity<InputState>,
    secret: bool,
    /// Gizli değer şu an görünüyor.
    shown: bool,
    _subscriptions: [Subscription; 2],
}

impl RecordLine {
    fn read(&self, cx: &App) -> Line {
        let text = |input: &Entity<InputState>| Text::new(input.read(cx).value().to_string());
        Line {
            name: text(&self.name),
            value: text(&self.value),
            secret: self.secret,
        }
    }
}

impl Shell {
    // ----- Liste -----

    /// Süzmeye uyan kayıtlar, ada göre.
    fn shown_records<'a>(&self, cx: &'a App) -> Vec<&'a (i64, Record)> {
        let wanted = self.records.filter.read(cx).value();
        let all = self.model.read(cx).records().iter();
        all.filter(|(_, record)| record.matches(&wanted)).collect()
    }

    /// Listede görünen seçili kayıt.
    pub(super) fn picked_record(&self, cx: &App) -> Option<i64> {
        let selected = self.records.selected?;
        let mut shown = self.shown_records(cx).into_iter();
        shown.any(|(id, _)| *id == selected).then_some(selected)
    }

    /// Seçili kayıt silindiyse ya da süzüldüyse ilkini seçer.
    pub(super) fn sync_records(&mut self, cx: &App) {
        if self.picked_record(cx).is_none() {
            self.records.selected = self.shown_records(cx).first().map(|(id, _)| *id);
            self.records.scroll.scroll_to_item(0);
        }
    }

    /// Süzme değişince seçili kayıt listenin görünmeyen yerinde kalmasın.
    fn scroll_to_picked(&self, cx: &App) {
        let shown = self.shown_records(cx);
        let place = shown
            .iter()
            .position(|(id, _)| Some(*id) == self.records.selected);
        if let Some(place) = place {
            self.records.scroll.scroll_to_item(place);
        }
    }

    pub(super) fn records_status(&self, cx: &App) -> Vec<SharedString> {
        let model = self.model.read(cx);
        let mut cells = vec![
            "Kasa açık".into(),
            format!("{} kayıt", model.records().len()).into(),
        ];
        let unreadable = model.unreadable_records();
        if unreadable > 0 {
            cells.push(format!("{unreadable} kayıt açılamadı").into());
        }
        cells
    }

    /// Süzme kutusu ve yeni kayıt düğmeleri.
    pub(super) fn records_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let add = |id, label, template| {
            button(id, label).on_click(
                cx.listener(move |this, _, window, cx| this.new_record(template, window, cx)),
            )
        };
        let buttons = [
            add("yeni-giris", "Yeni giriş", Template::Login),
            add("yeni-kisi", "Yeni kişi", Template::Person),
            add("yeni-not", "Yeni not", Template::Note),
        ];
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child("Süz:")
            .child(
                text_field(&self.records.filter, "Kayıtları süz", cx)
                    .flex_1()
                    .min_w_0(),
            )
            .children(buttons)
    }

    pub(super) fn record_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let skin = cx.skin().clone();
        let heading = |label| list_heading(label, &skin);
        let empty = if self.model.read(cx).records().is_empty() {
            "Kasa boş. Yukarıdaki düğmelerle ilk kaydını ekle."
        } else {
            "Uyan kayıt yok. Gizli satırların içinde aranmaz."
        };
        let shown: Vec<_> = self
            .shown_records(cx)
            .into_iter()
            .map(|(id, record)| (*id, shown_title(record), record.summary().into()))
            .collect();
        let rows: Vec<_> = shown
            .into_iter()
            .map(|(id, title, summary)| self.record_row(id, title, summary, cx))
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
                    .child(heading("Kayıt").w(px(TITLE_WIDTH)))
                    .child(heading("Bilgi").flex_1()),
            )
            .child(
                div()
                    .id("kasa-listesi")
                    .role(Role::ListBox)
                    .aria_label("Kasadaki kayıtlar")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.records.scroll)
                    .track_focus(&self.records.focus)
                    .tab_index(0)
                    .on_key_down(cx.listener(Self::on_record_key))
                    .when(rows.is_empty(), |this| {
                        this.child(div().p(px(24.)).text_color(roles.ink_muted).child(empty))
                    })
                    .children(rows),
            )
    }

    fn record_row(
        &self,
        id: i64,
        title: SharedString,
        summary: SharedString,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let selected = self.records.selected == Some(id);
        let cell = || div().px(px(10.)).truncate();
        div()
            .id(("kasa-kaydi", id.unsigned_abs()))
            .role(Role::ListBoxOption)
            .aria_label(title.clone())
            .aria_selected(selected)
            .h(px(skin.shape.row))
            .flex()
            .items_center()
            .when(selected, |this| {
                this.bg(roles.selection).text_color(roles.selection_ink)
            })
            .child(cell().flex_none().w(px(TITLE_WIDTH)).child(title))
            .child(cell().flex_1().min_w_0().child(summary))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.records.selected = Some(id);
                window.focus(&this.records.focus, cx);
                if event.click_count() == 2 {
                    this.open_record(id, window, cx);
                }
                cx.notify();
            }))
            .test_support()
            .into_any_element()
    }

    /// Ok tuşları seçimi taşır, Enter kaydı açar.
    fn on_record_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let shown: Vec<i64> = self.shown_records(cx).iter().map(|(id, _)| *id).collect();
        let Some(current) = shown
            .iter()
            .position(|id| Some(*id) == self.records.selected)
        else {
            return;
        };
        let next = match event.keystroke.key.as_str() {
            "down" => current + 1,
            "up" => current.saturating_sub(1),
            "enter" => {
                cx.stop_propagation();
                return self.open_record(shown[current], window, cx);
            }
            _ => return,
        };
        if let Some(id) = shown.get(next) {
            self.records.selected = Some(*id);
            self.records.scroll.scroll_to_item(next);
        }
        cx.stop_propagation();
        cx.notify();
    }

    // ----- Kayıt penceresi -----

    pub(super) fn open_record(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.records.selected = Some(id);
        self.open_overlay(Kind::Secret(id), window, cx);
    }

    /// Yeni kaydın penceresini açar. Hiçbir şey yazılmazsa kapanınca unutulur.
    pub(super) fn new_record(
        &mut self,
        template: Template,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model.read(cx).vault_view() != VaultView::Open {
            return;
        }
        // Açık bir kayıt varsa önce o kaydedilip kapanır.
        self.close_overlay(window, cx);
        let id = self.model.update(cx, |model, _| model.new_record(template));
        let Some(id) = id else {
            return;
        };
        self.open_record(id, window, cx);
        let title = self.overlay.as_ref().and_then(|o| o.name.as_ref());
        if let Some(title) = title.cloned() {
            title.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    pub(super) fn ask_delete_record(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Hiç yazılmamış kayıt pencereyle birlikte gider, sorulacak bir şey kalmaz.
        self.close_overlay(window, cx);
        if self.model.read(cx).record(id).is_some() {
            self.open_overlay(Kind::DeleteSecret(id), window, cx);
        }
    }

    /// Kutuları bir kez kurar; sonra yazılan kutulardan belleğe gider. Kasa
    /// kilitlendiyse ya da kayıt silindiyse pencereyi kapatır.
    pub(super) fn sync_record(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(record) = self.model.read(cx).record(id).cloned() else {
            return self.close_overlay(window, cx);
        };
        let ready =
            |overlay: &super::Overlay| overlay.body.is_some() || overlay.kind != Kind::Secret(id);
        if self.overlay.as_ref().is_none_or(ready) {
            return;
        }
        let title = record.title.to_string();
        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Başlık")
                .default_value(title)
        });
        let on_title = cx.subscribe(&title, move |this, _, event, cx| {
            this.on_record_title(id, event, cx);
        });
        for line in &record.lines {
            self.push_record_line(line, window, cx);
        }
        let body = note_view(&record.note, None, cx);
        let model = self.model.downgrade();
        body.update(cx, |body, _| {
            body.set_clipboard_writer(move |item, cx| {
                let text = Text::new(item.text().unwrap_or_default());
                model
                    .update(cx, |model, cx| model.copy_secret(&text, cx))
                    .ok();
            });
        });
        let subscription = cx.subscribe(&body, move |this, body, event, cx| {
            this.on_record_note(id, &body, event, cx);
        });
        if let Some(overlay) = &mut self.overlay {
            overlay.name = Some(title);
            overlay.body = Some(body);
            overlay.subscriptions.extend([on_title, subscription]);
        }
    }

    fn push_record_line(
        &mut self,
        line: &Line,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let mut input = |text: &Text, hint: &'static str, masked| {
            let input = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .masked(masked)
                    .default_value(text.to_string())
            });
            let subscription = cx.subscribe(&input, |this: &mut Self, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    this.save_record_lines(cx);
                }
            });
            (input, subscription)
        };
        let (name, on_name) = input(&line.name, "Ad", false);
        let (value, on_value) = input(&line.value, "", line.secret);
        if let Some(overlay) = &mut self.overlay {
            overlay.record_lines.push(RecordLine {
                name: name.clone(),
                value,
                secret: line.secret,
                shown: false,
                _subscriptions: [on_name, on_value],
            });
        }
        name
    }

    /// Satırları kutulardan okuyup kayda yazar.
    fn save_record_lines(&mut self, cx: &mut Context<Self>) {
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        let Kind::Secret(id) = overlay.kind else {
            return;
        };
        overlay.problem = None;
        let lines: Vec<Line> = overlay
            .record_lines
            .iter()
            .map(|line| line.read(cx))
            .collect();
        self.model.update(cx, |model, cx| {
            model.change_record(id, |record| record.lines = lines, cx);
        });
        cx.notify();
    }

    fn on_record_title(&mut self, id: i64, event: &InputEvent, cx: &mut Context<Self>) {
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        if let (InputEvent::Change, Some(input)) = (event, &overlay.name) {
            let title = Text::new(input.read(cx).value().trim().to_owned());
            overlay.problem = None;
            self.model.update(cx, |model, cx| {
                model.change_record(id, |record| record.title = title, cx);
            });
        }
    }

    /// Resim hiçbir yoldan girmez: `images::store` onu şifresiz klasöre yazardı.
    fn on_record_note(
        &mut self,
        id: i64,
        body: &Entity<EditorView>,
        event: &EditorEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            EditorEvent::Changed => {
                let note = Text::new(body.read(cx).doc().to_markdown());
                if let Some(overlay) = &mut self.overlay {
                    overlay.problem = None;
                }
                self.model.update(cx, |model, cx| {
                    model.change_record(id, |record| record.note = note, cx);
                });
            }
            EditorEvent::LinkClicked(url) if is_web_link(url) => cx.open_url(url),
            EditorEvent::ImageWanted | EditorEvent::DrawingWanted | EditorEvent::ImagesGiven(_) => {
                self.report("Kasaya resim eklenemez.", cx);
            }
            _ => {}
        }
    }

    fn add_record_line(&mut self, secret: bool, window: &mut Window, cx: &mut Context<Self>) {
        let line = Line {
            secret,
            ..Line::default()
        };
        let name = self.push_record_line(&line, window, cx);
        name.update(cx, |input, cx| input.focus(window, cx));
        self.save_record_lines(cx);
    }

    fn remove_record_line(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(overlay) = &mut self.overlay
            && index < overlay.record_lines.len()
        {
            overlay.record_lines.remove(index);
            self.save_record_lines(cx);
        }
    }

    /// Gizli değeri gösterir ya da yeniden noktalar.
    fn reveal_record_line(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let line = self
            .overlay
            .as_mut()
            .and_then(|o| o.record_lines.get_mut(index));
        if let Some(line) = line {
            line.shown = !line.shown;
            let masked = !line.shown;
            line.value
                .update(cx, |input, cx| input.set_masked(masked, window, cx));
            cx.notify();
        }
    }

    fn copy_record_line(&self, index: usize, cx: &mut Context<Self>) {
        let line = self
            .overlay
            .as_ref()
            .and_then(|o| o.record_lines.get(index));
        if let Some(line) = line {
            let value = line.value.read(cx).value();
            self.model
                .update(cx, |model, cx| model.copy_secret(&value, cx));
        }
    }

    /// Kutudan `⌘C`, `⌘X` ya da sağ tıkla kopyalanan da korumalı yazılır. Kutunun
    /// kendi eylemi durdurulmazsa panoya bir de düz yazardı.
    fn copy_from_input(&mut self, cut: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(overlay) = &self.overlay else {
            return;
        };
        let lines = overlay.record_lines.iter();
        let input = lines
            .flat_map(|line| [&line.name, &line.value])
            .chain(&overlay.name)
            .find(|input| input.focus_handle(cx).is_focused(window))
            .cloned();
        // Nottaysa editör kendi yazıcısını kullanır.
        let Some(input) = input else {
            return;
        };
        cx.stop_propagation();
        // Noktalı satır kopyalanmaz.
        if !input.read(cx).is_copyable() {
            return;
        }
        let text = Text::new(input.read(cx).selected_value().to_string());
        self.model
            .update(cx, |model, cx| model.copy_secret(&text, cx));
        if cut {
            input.update(cx, |input, cx| input.replace("", window, cx));
        }
    }

    pub(super) fn record_window(
        &self,
        id: i64,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let title = shown_title(self.model.read(cx).record(id)?);
        let skin = cx.skin();
        let (gap, pad) = (skin.gap(), skin.pad());
        let view = window.viewport_size();
        let shell = cx.entity();
        let overlay = self.overlay.as_ref()?;
        let name = overlay.name.as_ref().map(|name| title_field(name, cx));
        let menu_shell = cx.weak_entity();
        let open_menu: OpenMenu = Rc::new(move |entries, at, window, cx| {
            menu_shell
                .update(cx, |this, cx| this.open_menu(at, entries, window, cx))
                .ok();
        });
        let note = overlay.body.as_ref().map(|editor| {
            let toolbar = note_toolbar(editor, NO_IMAGES, open_menu.clone(), cx);
            note_field(editor, toolbar, open_menu, cx)
        });
        let content = child_window(title, cx, move |window, cx| {
            shell.update(cx, |this, cx| this.close_overlay(window, cx));
        })
        .w((view.width - px(48.)).min(px(720.)))
        .h((view.height - px(48.)).min(px(640.)))
        .capture_action(cx.listener(|this, _: &Copy, window, cx| {
            this.copy_from_input(false, window, cx);
        }))
        .capture_action(cx.listener(|this, _: &Cut, window, cx| {
            this.copy_from_input(true, window, cx);
        }))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p(pad)
                .flex()
                .flex_col()
                .gap(gap)
                .children(name)
                .child(self.record_lines(cx))
                .children(note),
        )
        .child(self.record_buttons(id, cx));
        Some(content.into_any_element())
    }

    fn record_lines(&self, cx: &mut Context<Self>) -> AnyElement {
        let lines = self.overlay.iter().flat_map(|o| &o.record_lines);
        let rows: Vec<_> = lines
            .enumerate()
            .map(|(index, line)| self.record_line(index, line, cx))
            .collect();
        let add = |id, label, secret| {
            button(id, label).on_click(
                cx.listener(move |this, _, window, cx| this.add_record_line(secret, window, cx)),
            )
        };
        let buttons = [
            add("satir-ekle", "Satır ekle", false),
            add("gizli-satir-ekle", "Gizli satır ekle", true),
        ];
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .when(!rows.is_empty(), |this| {
                this.child(
                    div()
                        .id("kayit-satirlari")
                        .max_h(px(LINES_HEIGHT))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .children(rows),
                )
            })
            .child(div().flex().gap_2().children(buttons))
            .into_any_element()
    }

    /// Ad, değer ve düğmeleri.
    fn record_line(&self, index: usize, line: &RecordLine, cx: &mut Context<Self>) -> AnyElement {
        let name = line.name.read(cx).value();
        let empty = line.value.read(cx).value().is_empty();
        let shell = cx.entity();
        let reveal = line.secret.then(|| {
            button(("satir-goster", index), "Göster")
                .pressed(line.shown)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.reveal_record_line(index, window, cx);
                }))
        });
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child(
                text_field(&line.name, "Satırın adı", cx)
                    .flex_none()
                    .w(px(NAME_WIDTH)),
            )
            .child(text_field(&line.value, name.clone(), cx).flex_1().min_w_0())
            .children(reveal)
            .child(
                button(("satir-kopyala", index), "Kopyala")
                    .disabled(empty)
                    .on_click(cx.listener(move |this, _, _, cx| this.copy_record_line(index, cx))),
            )
            .child(small_close(
                ("satir-sil", index),
                format!("Satırı sil: {name}"),
                cx,
                move |_, cx| {
                    shell.update(cx, |this, cx| this.remove_record_line(index, cx));
                },
            ))
            .into_any_element()
    }

    fn record_buttons(&self, id: i64, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let skin = cx.skin();
        let (pad, roles) = (skin.pad(), skin.roles);
        let model = self.model.read(cx);
        let refused = self.overlay.as_ref().and_then(|o| o.problem.clone());
        let lost = match &model.vault.note {
            Some((note, true)) => Some(note.clone()),
            _ => None,
        };
        let copied = model
            .has_copied_secret()
            .then(|| COPIED.into())
            .map(|note| (note, roles.ink_muted));
        let note = refused.or(lost).map(|note| (note, roles.danger));
        div()
            .flex_none()
            .px(pad)
            .pb(pad)
            .flex()
            .items_center()
            .gap_2()
            .child(button("kayit-penceresi-sil", "Sil").on_click(
                cx.listener(move |this, _, window, cx| this.ask_delete_record(id, window, cx)),
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px_2()
                    .truncate()
                    .when_some(note.or(copied), |this, (note, color)| {
                        this.text_color(color).child(note)
                    }),
            )
            .child(
                button("kayit-kapat", "Kapat")
                    .primary()
                    .on_click(cx.listener(|this, _, window, cx| this.close_overlay(window, cx))),
            )
    }

    pub(super) fn delete_record_window(
        &self,
        id: i64,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let title = shown_title(self.model.read(cx).record(id)?);
        let message = format!("“{title}” silinsin mi? Geri getirilemez.");
        Some(self.confirm_delete(
            "Kaydı sil",
            message,
            move |model| model.delete_record(id),
            cx,
        ))
    }
}

fn shown_title(record: &Record) -> SharedString {
    if record.title.is_empty() {
        "Adsız".into()
    } else {
        record.title.to_string().into()
    }
}
