//! Kasanın kapısı: kurma, açma, parola ve kurtarma kodu. İçi `records.rs` dosyasında.

use algodit_core::vault::{RESET_WORD, SHORTEST_PASSWORD, Secret, confirms_reset};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, SharedString, Styled as _, Subscription, TestSupportExt as _,
    Window,
    component::input::{Copy, Cut, InputEvent, InputState},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    components::{
        bevel::Bevel as _,
        controls::{button, dialog, text_field},
    },
    model::VaultView,
    screens::{Screen, Shell, records::RecordsState},
    theme::ActiveSkin as _,
};

const LABEL_WIDTH: f32 = 128.;

/// Kasadaki parola, kod ve onay kutuları.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    /// Şimdiki parola.
    Password,
    Code,
    New,
    Repeat,
    /// Sıfırlamayı onaylayan sözcük.
    Confirm,
}

/// Kasanın kapısında ya da içinde açılan form.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    /// Kapıda parola kutusu, içeride liste.
    Main,
    Forgot,
    /// Parola da kod da yok: kasa silinir.
    Reset,
    NewPassword,
    NewCode,
}

pub(super) struct VaultForm {
    page: Page,
    password: Entity<InputState>,
    code: Entity<InputState>,
    new: Entity<InputState>,
    repeat: Entity<InputState>,
    confirm: Entity<InputState>,
    /// Doldurulan formdaki hata; parola denenmeden önce görülür.
    problem: Option<SharedString>,
    /// Formun kurulduğu andaki hâl: görünüm ve parola deneniyor mu.
    seen: (VaultView, bool),
    _subscriptions: Vec<Subscription>,
}

impl VaultForm {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        Self::on_page(Page::Main, (VaultView::Missing, false), window, cx)
    }

    /// Kutular her seferinde yeniden kurulur: yazılan parola kutunun geri alma
    /// geçmişinde de kalmaz.
    fn on_page(
        page: Page,
        seen: (VaultView, bool),
        window: &mut Window,
        cx: &mut Context<Shell>,
    ) -> Self {
        let mut subscriptions = Vec::new();
        let mut input = |masked| {
            let input = cx.new(|cx| InputState::new(window, cx).masked(masked));
            subscriptions.push(cx.subscribe_in(
                &input,
                window,
                |this: &mut Shell, _, event, window, cx| match event {
                    InputEvent::PressEnter { .. } => this.submit_vault(window, cx),
                    InputEvent::Change => {
                        this.vault.problem = None;
                        cx.notify();
                    }
                    _ => {}
                },
            ));
            input
        };
        Self {
            page,
            password: input(true),
            code: input(false),
            new: input(true),
            repeat: input(true),
            confirm: input(false),
            problem: None,
            seen,
            _subscriptions: subscriptions,
        }
    }

    fn input(&self, line: Line) -> &Entity<InputState> {
        match line {
            Line::Password => &self.password,
            Line::Code => &self.code,
            Line::New => &self.new,
            Line::Repeat => &self.repeat,
            Line::Confirm => &self.confirm,
        }
    }

    /// Ekrandaki kutular, yukarıdan aşağıya.
    fn lines(&self, view: VaultView) -> &'static [Line] {
        match (view, self.page) {
            (VaultView::Missing, _) => &[Line::New, Line::Repeat],
            (VaultView::Locked, Page::Forgot) => &[Line::Code, Line::New, Line::Repeat],
            (VaultView::Locked, Page::Reset) => &[Line::Confirm],
            (VaultView::Locked, _) | (VaultView::Open, Page::NewCode) => &[Line::Password],
            (VaultView::Open, Page::NewPassword) => &[Line::Password, Line::New, Line::Repeat],
            (VaultView::Open | VaultView::Code, _) => &[],
        }
    }

    fn text(&self, line: Line, cx: &App) -> SharedString {
        self.input(line).read(cx).value()
    }

    fn new_password(&self, cx: &App) -> Result<Secret, SharedString> {
        let text = self.text(Line::New, cx);
        if text.chars().count() < SHORTEST_PASSWORD {
            return Err(format!("Parola en az {SHORTEST_PASSWORD} karakter olmalı.").into());
        }
        if text != self.text(Line::Repeat, cx) {
            return Err("İki parola aynı değil.".into());
        }
        Ok(Secret::password(&text))
    }
}

impl Shell {
    /// Kasa açılınca, kilitlenince ya da deneme bitince formu yeniler.
    pub(super) fn sync_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let now = (model.vault_view(), model.vault.is_busy());
        let failed = matches!(model.vault.note, Some((_, true)));
        let before = self.vault.seen;
        if now == before {
            return;
        }
        self.vault.seen = now;
        let tried = before.1 && !now.1;
        if now.0 == before.0 && !tried {
            return;
        }
        if now.0 != VaultView::Open {
            // Süzme kutusuna yazılan da kilitlenince silinir.
            self.records = RecordsState::new(window, cx);
        }
        if tried && failed && self.vault.page == Page::Forgot {
            // Uzun kod yeniden yazılmasın, yanlış harfi düzeltilsin.
            return self.focus_vault(window, cx);
        }
        let page = if tried && failed {
            self.vault.page
        } else {
            Page::Main
        };
        self.turn_vault_page(page, window, cx);
    }

    fn turn_vault_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.vault = VaultForm::on_page(page, self.vault.seen, window, cx);
        if self.screen == Screen::Vault && self.overlay.is_none() {
            self.focus_vault(window, cx);
        }
        cx.notify();
    }

    /// Yazmaya hemen başlanabilsin; açık kasada ok tuşları listede çalışsın.
    pub(super) fn focus_vault(&self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.model.read(cx).vault_view();
        if let Some(line) = self.vault.lines(view).first() {
            let input = self.vault.input(*line).clone();
            input.update(cx, |input, cx| input.focus(window, cx));
        } else if view == VaultView::Open {
            window.focus(&self.records.focus, cx);
        }
    }

    fn submit_vault(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let form = &self.vault;
        let view = self.model.read(cx).vault_view();
        let old = Secret::password(&form.text(Line::Password, cx));
        let done = match (view, form.page) {
            (VaultView::Missing, _) => form.new_password(cx).map(|new| {
                self.model
                    .update(cx, |model, cx| model.prepare_vault(new, cx));
            }),
            (VaultView::Locked, Page::Forgot) => {
                let code = Secret::code(&form.text(Line::Code, cx));
                let code =
                    code.ok_or("Kod 32 harf ve rakamdan oluşur; eksik ya da yanlış yazılmış.");
                let both = code
                    .map_err(SharedString::from)
                    .and_then(|code| Ok((code, form.new_password(cx)?)));
                both.map(|(code, new)| {
                    self.model
                        .update(cx, |model, cx| model.recover_vault(code, new, cx));
                })
            }
            (VaultView::Locked, Page::Reset) => {
                if confirms_reset(&form.text(Line::Confirm, cx)) {
                    self.model.update(cx, |model, cx| model.reset_vault(cx));
                    Ok(())
                } else {
                    Err(format!("Onaylamak için kutuya {RESET_WORD} yaz.").into())
                }
            }
            (VaultView::Locked, _) => {
                self.model
                    .update(cx, |model, cx| model.unlock_vault(old, cx));
                Ok(())
            }
            (VaultView::Open, Page::NewPassword) => form.new_password(cx).map(|new| {
                self.model
                    .update(cx, |model, cx| model.change_vault_password(old, new, cx));
            }),
            (VaultView::Open, Page::NewCode) => {
                self.model
                    .update(cx, |model, cx| model.renew_vault_code(old, cx));
                Ok(())
            }
            (VaultView::Open | VaultView::Code, _) => Ok(()),
        };
        self.vault.problem = done.err();
        cx.notify();
    }

    pub(super) fn vault_status(&self, cx: &App) -> Vec<SharedString> {
        let model = self.model.read(cx);
        let text = match model.vault_view() {
            VaultView::Locked => "Kasa kilitli",
            VaultView::Open => return self.records_status(cx),
            // Açık kasanın kodu yenileniyor.
            VaultView::Code if model.data.vault.is_some() => "Kasa açık",
            VaultView::Missing | VaultView::Code => "Kasa henüz kurulmadı",
        };
        vec![text.into()]
    }

    pub(super) fn vault_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = self.model.read(cx).vault_view();
        let content = match (view, self.vault.page) {
            (VaultView::Code, _) => self.code_window(cx),
            (VaultView::Missing, _) => self.vault_window(
                "Kasayı kur",
                "Kasadaki her şey bu parolayla şifrelenir. Parola hiçbir yerde saklanmaz. \
                 Birkaç kelimelik bir cümle, kısa ve karışık bir paroladan daha güçlüdür.",
                &[],
                "Devam",
                cx,
            ),
            (VaultView::Locked, Page::Forgot) => self.vault_window(
                "Parolamı unuttum",
                "Kasayı kurarken kâğıda yazdığın kodu ve yeni parolanı yaz.",
                &[
                    ("kasa-kod-yok", "Kodum da yok", Page::Reset),
                    ("kasa-vazgec", "Vazgeç", Page::Main),
                ],
                "Parolayı yenile",
                cx,
            ),
            (VaultView::Locked, Page::Reset) => self.vault_window(
                "Kasayı sıfırla",
                "Kasadaki bütün kayıtlar silinir ve geri getirilemez; sonra boş bir kasa \
                 kurarsın. Parolayı ya da kodu bulma ihtimalin varsa önce Ayarlar'dan yedek \
                 al. Onaylamak için kutuya sıfırla yaz.",
                &[("kasa-vazgec", "Vazgeç", Page::Main)],
                "Sıfırla",
                cx,
            ),
            (VaultView::Locked, _) => self.vault_window(
                "Kasa kilitli",
                "",
                &[("kasa-unuttum", "Parolamı unuttum", Page::Forgot)],
                "Aç",
                cx,
            ),
            (VaultView::Open, Page::NewPassword) => self.vault_window(
                "Parolayı değiştir",
                "Kayıtların aynı kalır. Eski yedekler eski parolayla açılır.",
                &[("kasa-vazgec", "Vazgeç", Page::Main)],
                "Değiştir",
                cx,
            ),
            (VaultView::Open, Page::NewCode) => self.vault_window(
                "Yeni kurtarma kodu",
                "Yeni kodu onaylayınca eskisi geçersiz olur.",
                &[("kasa-vazgec", "Vazgeç", Page::Main)],
                "Devam",
                cx,
            ),
            (VaultView::Open, Page::Main | Page::Forgot | Page::Reset) => {
                return self.open_vault(cx);
            }
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            // Kurtarma kodu kutusu noktalı değildir; panoya düz yazılmasın.
            .capture_action(|_: &Copy, _, cx| cx.stop_propagation())
            .capture_action(|_: &Cut, _, cx| cx.stop_propagation())
            .child(content)
            .into_any_element()
    }

    /// Kutular, varsa sorun ve düğmeler.
    fn vault_window(
        &self,
        title: &'static str,
        about: &'static str,
        others: &[(&'static str, &'static str, Page)],
        submit: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let model = self.model.read(cx);
        let busy = model.vault.is_busy();
        let lines = self.vault.lines(model.vault_view()).iter().map(|line| {
            let label = match line {
                Line::Password if self.vault.page == Page::NewPassword => "Şimdiki parola",
                Line::Password => "Ana parola",
                Line::Code => "Kurtarma kodu",
                Line::New if self.vault.page == Page::Main => "Ana parola",
                Line::New => "Yeni parola",
                Line::Repeat => "Bir daha",
                Line::Confirm => "Onay",
            };
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_none().w(px(LABEL_WIDTH)).child(label))
                .child(
                    text_field(self.vault.input(*line), label, cx)
                        .flex_1()
                        .min_w_0(),
                )
        });
        let others = others.iter().map(|&(id, label, page)| {
            button(id, label)
                .disabled(busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.model.update(cx, |model, _| model.vault.note = None);
                    this.turn_vault_page(page, window, cx);
                }))
        });
        dialog(title)
            .when(!about.is_empty(), |this| this.child(about))
            .children(lines)
            .children(self.vault_note(cx))
            .child(
                div().flex().justify_end().gap_2().children(others).child(
                    button("kasa-tamam", submit)
                        .primary()
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.submit_vault(window, cx);
                            // Tıklayınca klavye düğmeye geçer; düzeltme kutuda yapılır.
                            if this.vault.problem.is_some() {
                                this.focus_vault(window, cx);
                            }
                        })),
                ),
            )
            .into_any_element()
    }

    /// Formdaki sorun, denemenin sürdüğü ya da sonucu.
    fn vault_note(&self, cx: &App) -> Option<AnyElement> {
        let roles = cx.skin().roles;
        let vault = &self.model.read(cx).vault;
        let (text, problem) = match &self.vault.problem {
            Some(problem) => (problem.clone(), true),
            None if vault.is_busy() => ("Bekle…".into(), false),
            None => vault.note.clone()?,
        };
        let color = if problem {
            roles.danger
        } else {
            roles.ink_muted
        };
        Some(div().text_color(color).child(text).into_any_element())
    }

    fn code_window(&self, cx: &mut Context<Self>) -> AnyElement {
        let skin = cx.skin();
        let roles = skin.roles;
        let code = self.model.read(cx).vault.shown_code().unwrap_or_default();
        let (first, second) = code.split_at_checked(code.len() / 2).unwrap_or((code, ""));
        let code = [first, second].map(|half| {
            let half = half.trim_matches('-').replace('-', "  ");
            div().child(SharedString::from(half))
        });
        dialog("Kurtarma kodu")
            .child(
                "Parolanı unutursan kasayı yalnızca bu kod açar. Kâğıda yaz ve sakla: \
                 bir daha gösterilmez, bulan da kasayı açabilir.",
            )
            .child(
                div()
                    .id("kurtarma-kodu")
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .bg(roles.field)
                    .sunken(&roles)
                    .font_family(skin.font.mono.clone())
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(skin.font.size_title))
                    .children(code)
                    .test_support(),
            )
            .child(
                div()
                    .text_color(roles.ink_muted)
                    .child("Kodda O, I ve L harfi yoktur: gördüğün 0 ve 1 rakamdır."),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(button("kod-vazgec", "Vazgeç").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.model
                                .update(cx, |model, cx| model.refuse_vault_code(cx));
                        },
                    )))
                    .child(
                        button("kod-yazdim", "Kâğıda yazdım")
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.model
                                    .update(cx, |model, cx| model.confirm_vault_code(cx));
                            })),
                    ),
            )
            .into_any_element()
    }

    fn open_vault(&self, cx: &mut Context<Self>) -> AnyElement {
        let picked = self.picked_record(cx);
        let on_picked = |act: fn(&mut Self, i64, &mut Window, &mut Context<Self>)| {
            cx.listener(move |this, _, window, cx| {
                if let Some(id) = this.picked_record(cx) {
                    act(this, id, window, cx);
                }
            })
        };
        let (delete, open) = (
            on_picked(Self::ask_delete_record),
            on_picked(Self::open_record),
        );
        let turn = |page| {
            cx.listener(move |this: &mut Self, _, window, cx| {
                this.model.update(cx, |model, _| model.vault.note = None);
                this.turn_vault_page(page, window, cx);
            })
        };
        let (password, code) = (turn(Page::NewPassword), turn(Page::NewCode));
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(cx.skin().gap())
            .child(self.records_bar(cx))
            .child(self.record_list(cx))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(button("kasa-parola", "Parolayı değiştir").on_click(password))
                    .child(button("kasa-kod", "Yeni kurtarma kodu").on_click(code))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px_2()
                            .children(self.vault_note(cx)),
                    )
                    .child(
                        button("kayit-sil", "Sil")
                            .disabled(picked.is_none())
                            .on_click(delete),
                    )
                    .child(
                        button("kayit-ac", "Aç")
                            .disabled(picked.is_none())
                            .on_click(open),
                    )
                    .child(
                        button("kasa-kilitle", "Kilitle")
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.model.update(cx, |model, cx| model.lock_vault(cx));
                            })),
                    ),
            )
            .into_any_element()
    }
}
