//! Ayarlar: günlük hedef, mola oranı, puan oranı, ritimler, tarayıcı eklentisi
//! ve tema.

use std::{env, path::Path};

use algodit_core::{
    db::board::Edit,
    settings::{Settings, SoundChoice},
};
use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    component::input::InputState, div, prelude::FluentBuilder as _, px,
};

use crate::{
    components::{
        controls::{button, chip, group, text_field},
        dropdown::dropdown,
        title_bar::small_close,
    },
    model::{Backup, Model},
    platform::is_driven,
    screens::Shell,
    theme::{self, ActiveSkin as _, TAG_NAMES},
};

pub(super) struct SettingsForm {
    goal: Entity<InputState>,
    rest_percent: Entity<InputState>,
    points_per_minute: Entity<InputState>,
    work_min: Entity<InputState>,
    rest_min: Entity<InputState>,
    category: Entity<InputState>,
    /// Yeni kategorinin rengi.
    color: usize,
    /// Kutularda gösterilen kayıtlı ayarlar.
    shown: Option<Settings>,
    message: Option<SharedString>,
    /// Eklenti yazıldı: tarayıcıda yapılacaklar gösterilir.
    steps: bool,
    scroll: ScrollHandle,
}

impl SettingsForm {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let mut input =
            |value: &'static str| cx.new(|cx| InputState::new(window, cx).default_value(value));
        Self {
            goal: input(""),
            rest_percent: input(""),
            points_per_minute: input(""),
            work_min: input("50"),
            rest_min: input("10"),
            category: input(""),
            color: 0,
            shown: None,
            message: None,
            steps: false,
            scroll: ScrollHandle::new(),
        }
    }

    /// Kayıtlı ayar değiştiyse kutuları tazeler; yazılmakta olana dokunmaz.
    pub(super) fn sync(
        &mut self,
        model: &Entity<Model>,
        window: &mut Window,
        cx: &mut Context<Shell>,
    ) {
        let settings = model.read(cx).data.settings.clone();
        // Pencere boyutu ve ses bu ekranda yazmaz, değişince kutulara dokunulmaz.
        let shown = self.shown.replace(settings.clone()).map(|shown| Settings {
            windows: settings.windows,
            sound: settings.sound.clone(),
            ..shown
        });
        if shown.as_ref() == Some(&settings) {
            return;
        }
        for (input, value) in [
            (&self.goal, settings.daily_goal.to_string()),
            (&self.rest_percent, settings.rest_percent.to_string()),
            (
                &self.points_per_minute,
                settings.points_per_minute.to_string().replace('.', ","),
            ),
        ] {
            input.update(cx, |input, cx| input.set_value(value, window, cx));
        }
    }

    fn read(&self, cx: &Context<Shell>) -> Result<Settings, &'static str> {
        let number = |input: &Entity<InputState>| -> Option<f64> {
            input.read(cx).value().trim().replace(',', ".").parse().ok()
        };
        let goal = number(&self.goal).filter(|goal| (1.0..=999.0).contains(goal));
        let rest = number(&self.rest_percent).filter(|rest| (0.0..=100.0).contains(rest));
        let rate = number(&self.points_per_minute).filter(|rate| (0.1..=10.0).contains(rate));
        Ok(Settings {
            daily_goal: goal.ok_or("Günlük hedef 1 ile 999 arasında olmalı.")? as i32,
            rest_percent: rest.ok_or("Mola oranı 0 ile 100 arasında olmalı.")? as u32,
            points_per_minute: rate.ok_or("Dakika puanı 0,1 ile 10 arasında olmalı.")?,
            theme: cx.skin().id.to_owned(),
            windows: self.shown.as_ref().map(|s| s.windows).unwrap_or_default(),
            // Kaydeden, şimdiki sesi koyar.
            sound: SoundChoice::default(),
        })
    }

    fn read_rhythm(&self, cx: &Context<Shell>) -> Result<(i32, i32), &'static str> {
        let minutes = |input: &Entity<InputState>| {
            let value: Option<i32> = input.read(cx).value().trim().parse().ok();
            value.filter(|minutes| (1..=240).contains(minutes))
        };
        minutes(&self.work_min)
            .zip(minutes(&self.rest_min))
            .ok_or("Ritim süreleri 1 ile 240 dakika arasında olmalı.")
    }
}

impl Shell {
    pub(super) fn settings_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = cx.skin().pad();
        let column = || div().flex_1().min_w_0().flex().flex_col().gap(gap);
        div()
            .id("ayarlar")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.settings.scroll)
            .flex()
            .items_start()
            .gap(gap)
            .child(
                column()
                    .child(self.score_group(cx))
                    .child(self.category_group(cx))
                    .child(self.extension_group(cx))
                    .when_some(self.settings.message.clone(), |this, message| {
                        this.child(message)
                    })
                    .children(self.model.read(cx).hotkey_problem.clone()),
            )
            .child(
                column()
                    .child(self.rhythm_group(cx))
                    .child(self.backup_group(cx))
                    .child(self.theme_group(cx)),
            )
    }

    fn score_group(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let form = &self.settings;
        let row = |label: &'static str, input: &Entity<InputState>, unit: &'static str| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().child(label))
                .child(text_field(input, label, cx).w(px(72.)))
                .child(div().w(px(48.)).child(unit))
        };
        group("Hedef ve mola", cx)
            .child(row("Günlük hedef", &form.goal, "puan"))
            .child(row("Bir dakikanın puanı", &form.points_per_minute, "puan"))
            .child(row("Kesintisiz işte mola oranı", &form.rest_percent, "%"))
            .child(
                div().flex().justify_end().child(
                    button("ayar-kaydet", "Uygula")
                        .primary()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let message = match this.settings.read(cx) {
                                Ok(settings) => {
                                    this.settings.shown = Some(settings.clone());
                                    this.model
                                        .update(cx, |model, cx| model.save_settings(settings, cx));
                                    "Ayarlar kaydedildi. Bitmiş oturumların puanı değişmez."
                                }
                                Err(problem) => problem,
                            };
                            this.settings.message = Some(message.into());
                            cx.notify();
                        })),
                ),
            )
    }

    fn category_group(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let categories = self.model.read(cx).data.categories.clone();
        let rows = categories.into_iter().map(|category| {
            let (model, id) = (self.model.clone(), category.id);
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(chip(
                    category.name.clone(),
                    Some(cx.skin().tag(category.color)),
                    cx,
                ))
                .child(small_close(
                    ("kategori-sil", id as u64),
                    format!("Sil: {}", category.name),
                    cx,
                    move |_, cx| {
                        model.update(cx, |model, _| model.edit(Edit::DeleteCategory(id)));
                    },
                ))
        });
        let shell = cx.entity();
        let colors = TAG_NAMES
            .iter()
            .enumerate()
            .map(|(index, name)| (SharedString::from(*name), cx.skin().tag(index as i16)));
        let picker = dropdown("kategori-rengi", "Renk", move |index, _, cx| {
            shell.update(cx, |this, cx| {
                this.settings.color = index;
                cx.notify();
            });
        })
        .tagged(colors)
        .selected(Some(self.settings.color));
        group("Kategoriler", cx)
            .child(div().flex().flex_wrap().gap(cx.skin().gap()).children(rows))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        text_field(&self.settings.category, "Yeni kategori", cx)
                            .flex_1()
                            .min_w_0(),
                    )
                    .child(div().w(px(140.)).child(picker))
                    .child(button("kategori-ekle", "Ekle").on_click(cx.listener(
                        |this, _, window, cx| {
                            this.add_category(window, cx);
                        },
                    ))),
            )
    }

    fn backup_group(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let backup = &self.model.read(cx).backup;
        let running = matches!(backup, Some(Backup::Running));
        let roles = cx.skin().roles;
        let result = match backup {
            Some(Backup::Taken(folder)) => {
                Some(div().child(format!("Yedek alındı: {}", short(folder))))
            }
            Some(Backup::Failed(reason)) => Some(
                div()
                    .text_color(roles.danger)
                    .child(format!("Yedek alınamadı: {reason}")),
            ),
            _ => None,
        };
        let model = self.model.clone();
        let label = if running {
            "Yedek alınıyor…"
        } else {
            "Yedek al"
        };
        group("Yedek", cx)
            .child("Veritabanı ve resimler kopyalanır. Kasa şifreli kalır.")
            .child(
                div().flex().justify_end().child(
                    button("yedek-al", label)
                        .disabled(running)
                        .on_click(move |_, _, cx| {
                            model.update(cx, |model, cx| model.take_backup(cx));
                        }),
                ),
            )
            .children(result)
    }

    fn extension_group(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let roles = cx.skin().roles;
        let model = self.model.read(cx);
        let browsers = model.browsers().into_iter().map(|(name, is_current)| {
            div().child(match is_current {
                true => format!("Bağlı: {name}"),
                false => format!("Bağlı: {name}, eklentisi eski. Tarayıcıda yenile."),
            })
        });
        let problem = model.browser_problem();
        let problem = problem.map(|problem| div().text_color(roles.danger).child(problem));
        let steps = self.settings.steps.then(|| {
            div()
                .child("1. Tarayıcıda chrome://extensions sayfasını aç.")
                .child("2. Geliştirici modunu aç, açık bırak.")
                .child("3. Finder'da açılan eklenti klasörünü o sayfaya sürükle.")
        });
        group("Tarayıcı eklentisi", cx)
            .child("Kilitli siteleri odakta kapalı tutar, sayfaları ve görselleri kaydeder.")
            .children(browsers)
            .children(problem)
            .children(steps)
            .child(
                div().flex().justify_end().child(
                    button("eklenti-kur", "Kur")
                        .on_click(cx.listener(|this, _, _, cx| this.install_extension(cx))),
                ),
            )
    }

    fn install_extension(&mut self, cx: &mut Context<Self>) {
        let installing = self
            .model
            .update(cx, |model, cx| model.install_extension(cx));
        cx.spawn(async move |this, cx| {
            let installed = installing.await;
            this.update(cx, |this, cx| {
                match installed {
                    Ok(folder) => {
                        this.settings.steps = true;
                        // Adımlar pencerenin altında kalmasın.
                        this.settings.scroll.scroll_to_bottom();
                        // Betikle sürülürken Finder öne gelmesin.
                        if !is_driven() {
                            cx.reveal_path(&folder);
                        }
                    }
                    Err(error) => {
                        this.settings.message = Some(format!("Eklenti yazılamadı: {error}").into());
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Seçilen tema hemen uygulanır; yazılmakta olan kutulara dokunulmaz.
    fn theme_group(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let shell = cx.entity();
        let picker = dropdown("tema", "Tema", move |index, _, cx| {
            shell.update(cx, |this, cx| {
                let mut settings = this.model.read(cx).data.settings.clone();
                settings.theme = theme::id_at(index).to_owned();
                this.settings.shown = Some(settings.clone());
                this.model
                    .update(cx, |model, cx| model.save_settings(settings, cx));
            });
        })
        .items(theme::names(cx))
        .selected(Some(theme::active(cx)));
        group("Tema", cx)
            .flex_row()
            .items_center()
            .child(div().flex_1().min_w_0().child(picker))
    }

    fn add_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.settings.category.clone();
        let name = input.read(cx).value().trim().to_owned();
        if name.is_empty() {
            return;
        }
        let color = self.settings.color;
        self.model.update(cx, |model, _| {
            model.edit(Edit::AddCategory {
                name,
                color: color as i16,
            });
        });
        input.update(cx, |input, cx| input.set_value("", window, cx));
        // Sıradaki kategori başka renkle başlasın.
        self.settings.color = (color + 1) % TAG_NAMES.len();
        cx.notify();
    }

    fn rhythm_group(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let rhythms = self.model.read(cx).data.rhythms.clone();
        let rows = rhythms.into_iter().map(|rhythm| {
            let model = self.model.clone();
            let id = rhythm.id;
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().w(px(64.)).child(rhythm.name.clone()))
                .child(div().flex_1().child(format!(
                    "{} dk çalış, {} dk dinlen",
                    rhythm.work_secs / 60,
                    rhythm.rest_secs / 60
                )))
                .child(
                    button(("ritim-sil", id as u64), "Sil").on_click(move |_, _, cx| {
                        model.update(cx, |model, _| model.delete_rhythm(id));
                    }),
                )
        });
        group("Ritimler", cx).children(rows).child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(text_field(&self.settings.work_min, "Çalışma dakikası", cx).w(px(56.)))
                .child("dk çalış,")
                .child(text_field(&self.settings.rest_min, "Mola dakikası", cx).w(px(56.)))
                .child(div().flex_1().child("dk dinlen"))
                .child(
                    button("ritim-ekle", "Ekle").on_click(cx.listener(|this, _, _, cx| {
                        match this.settings.read_rhythm(cx) {
                            Ok((work, rest)) => {
                                this.settings.message = None;
                                this.model
                                    .update(cx, |model, _| model.add_rhythm(work, rest));
                            }
                            Err(problem) => this.settings.message = Some(problem.into()),
                        }
                        cx.notify();
                    })),
                ),
        )
    }
}

/// Ev klasörünü `~` ile kısaltır.
fn short(path: &Path) -> String {
    match env::home_dir().and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}
