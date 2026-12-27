//! Hardware settings, resets, and application preferences.

use eframe::egui;

use crate::device::protocol::{decode_info, decode_settings, encode_settings, reset_arg, RegionDump, POLLING_RATES};
use crate::device::transport::ConnectedDeviceMeta;
use crate::i18n::Lang;
use crate::storage::{self, AppConfig};
use crate::theme::{section_frame, Palette, ThemeMode};
use crate::ui::widgets::{chip, divider, filled_slider, heading, primary_button, status_dot, toggle_switch};
use crate::updater::{self, ReleaseInfo};

#[derive(Debug, Clone)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading { version: String, downloaded: u64, total: u64 },
    Restarting,
    Error(String),
}

pub struct SettingsState {
    pub pending_reset: Option<(u8, String)>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self { pending_reset: None }
    }
}

pub enum SettingsAction {
    None,
    ApplySettings,
    Reset(u8),
    ConfigChanged,
    ToggleDemo(bool),
    CheckUpdates,
    InstallUpdate(ReleaseInfo),
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut SettingsState,
    dump: &mut RegionDump,
    meta: Option<&ConnectedDeviceMeta>,
    cfg: &mut AppConfig,
    settings_dirty: &mut bool,
    update_status: &UpdateStatus,
) -> SettingsAction {
    let mut action = SettingsAction::None;
    let mut s = decode_settings(&dump.settings);
    let info = decode_info(&dump.info);

    ui.columns(2, |cols| {
        section_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Hardware settings", "Параметры клавиатуры"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if *settings_dirty { lang.t("Save", "Сохранить") } else { lang.t("Saved", "Сохранено") };
                    if primary_button(ui, p, lbl, *settings_dirty).clicked() {
                        action = SettingsAction::ApplySettings;
                    }
                });
            });
            divider(ui, p);

            ui.label(egui::RichText::new(lang.t("Polling rate", "Частота опроса")).size(12.0).color(p.text_secondary));
            ui.horizontal(|ui| {
                for &(val, label) in POLLING_RATES {
                    if chip(ui, p, label, s.polling == val).clicked() {
                        s.polling = val;
                        dump.settings = encode_settings(&dump.settings, s);
                        *settings_dirty = true;
                    }
                }
            });

            ui.add_space(6.0);
            let mut sleep_f = s.sleep_minutes as f32;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Sleep timeout", "Таймаут сна")).size(12.0).color(p.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(if s.sleep_minutes == 0 { lang.t("Off", "Выкл").into() } else { format!("{} min", s.sleep_minutes) }).font(egui::FontId::monospace(12.0)));
                });
            });
            if filled_slider(ui, p, &mut sleep_f, 0.0..=30.0, 1.0, p.accent, true) {
                s.sleep_minutes = sleep_f.round() as u8;
                dump.settings = encode_settings(&dump.settings, s);
                *settings_dirty = true;
            }

            let mut top_dz = s.top_dead_zone as f32 / 100.0;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Top dead zone", "Верхняя мёртвая зона")).size(12.0).color(p.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{top_dz:.2} mm")).font(egui::FontId::monospace(12.0)));
                });
            });
            if filled_slider(ui, p, &mut top_dz, 0.0..=1.0, 0.01, p.accent, true) {
                s.top_dead_zone = (top_dz * 100.0).round() as u8;
                dump.settings = encode_settings(&dump.settings, s);
                *settings_dirty = true;
            }

            let mut bot_dz = s.bottom_dead_zone as f32 / 100.0;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Bottom dead zone", "Нижняя мёртвая зона")).size(12.0).color(p.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{bot_dz:.2} mm")).font(egui::FontId::monospace(12.0)));
                });
            });
            if filled_slider(ui, p, &mut bot_dz, 0.0..=1.0, 0.01, p.accent, true) {
                s.bottom_dead_zone = (bot_dz * 100.0).round() as u8;
                dump.settings = encode_settings(&dump.settings, s);
                *settings_dirty = true;
            }

            ui.add_space(4.0);
            if toggle_switch(ui, p, &mut s.stability, lang.t("Stability mode", "Режим стабильности"))
                || toggle_switch(ui, p, &mut s.adaptive_calibration, lang.t("Adaptive calibration", "Адаптивная калибровка"))
                || toggle_switch(ui, p, &mut s.all_key_wake, lang.t("All-key wake", "Пробуждение любой клавишей"))
            {
                dump.settings = encode_settings(&dump.settings, s);
                *settings_dirty = true;
            }

            divider(ui, p);
            heading(ui, p, lang.t("Reset memory (0x0F)", "Сброс памяти (0x0F)"));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (arg, en, ru) in [
                    (reset_arg::KEYS_RT_DKS, "Keys / RT / DKS", "Клавиши / RT / DKS"),
                    (reset_arg::LED_COLORS, "RGB", "Подсветка"),
                    (reset_arg::MACROS, "Macros", "Макросы"),
                    (reset_arg::CLEAR_CALIBRATION, "Calibration", "Калибровка"),
                ] {
                    if chip(ui, p, lang.t(en, ru), false).clicked() {
                        state.pending_reset = Some((arg, lang.t(en, ru).to_string()));
                    }
                }
                let btn = egui::Button::new(egui::RichText::new(lang.t("Factory reset", "Полный сброс")).color(egui::Color32::WHITE))
                    .fill(p.red)
                    .corner_radius(egui::CornerRadius::same(5));
                if ui.add(btn).clicked() {
                    state.pending_reset = Some((reset_arg::FACTORY_ALL, lang.t("Factory reset", "Полный сброс").to_string()));
                }
            });

            if let Some((arg, label)) = state.pending_reset.clone() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("{} {label}?", lang.t("Backup & reset", "Создать бэкап и сбросить"))).color(p.red));
                    if chip(ui, p, lang.t("Confirm", "Да"), true).clicked() {
                        state.pending_reset = None;
                        action = SettingsAction::Reset(arg);
                    }
                    if chip(ui, p, lang.t("Cancel", "Отмена"), false).clicked() {
                        state.pending_reset = None;
                    }
                });
            }
        });

        cols[1].vertical(|ui| {
            section_frame(p).show(ui, |ui| {
                heading(ui, p, lang.t("Application", "Приложение"));
                divider(ui, p);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(lang.t("Language", "Язык")).color(p.text_secondary));
                    if chip(ui, p, "English", cfg.lang == Lang::En).clicked() {
                        cfg.lang = Lang::En;
                        action = SettingsAction::ConfigChanged;
                    }
                    if chip(ui, p, "Русский", cfg.lang == Lang::Ru).clicked() {
                        cfg.lang = Lang::Ru;
                        action = SettingsAction::ConfigChanged;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(lang.t("Theme", "Тема")).color(p.text_secondary));
                    if chip(ui, p, lang.t("Dark", "Тёмная"), cfg.theme == ThemeMode::Dark).clicked() {
                        cfg.theme = ThemeMode::Dark;
                        action = SettingsAction::ConfigChanged;
                    }
                    if chip(ui, p, lang.t("Light", "Светлая"), cfg.theme == ThemeMode::Light).clicked() {
                        cfg.theme = ThemeMode::Light;
                        action = SettingsAction::ConfigChanged;
                    }
                });

                ui.add_space(4.0);
                if toggle_switch(ui, p, &mut cfg.auto_backup, lang.t("Auto-backup before resets/restores", "Автобэкап перед сбросами")) {
                    action = SettingsAction::ConfigChanged;
                }
                if toggle_switch(ui, p, &mut cfg.close_to_tray, lang.t("Minimize to tray on close", "Сворачивать в трей")) {
                    action = SettingsAction::ConfigChanged;
                }
                #[cfg(windows)]
                {
                    let mut auto = storage::is_autostart_enabled();
                    if toggle_switch(ui, p, &mut auto, lang.t("Start with Windows", "Автозапуск с Windows")) {
                        let _ = storage::set_autostart(auto);
                    }
                }

                divider(ui, p);
                let is_demo = meta.map(|m| m.is_demo).unwrap_or(false);
                if chip(ui, p, if is_demo { lang.t("Connect real keyboard", "Подключить клавиатуру") } else { lang.t("Switch to demo mode", "Демо-режим") }, false).clicked() {
                    action = SettingsAction::ToggleDemo(!is_demo);
                }
            });

            ui.add_space(8.0);

            section_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    heading(ui, p, lang.t("Updates", "Обновления"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("v{}", updater::CURRENT_VERSION))
                                .font(egui::FontId::monospace(11.5))
                                .color(p.text_muted),
                        );
                    });
                });
                divider(ui, p);

                if toggle_switch(ui, p, &mut cfg.check_updates, lang.t("Check GitHub releases automatically", "Проверять обновления автоматически")) {
                    action = SettingsAction::ConfigChanged;
                }
                ui.add_space(6.0);

                match update_status {
                    UpdateStatus::Idle => {
                        if chip(ui, p, lang.t("Check now", "Проверить сейчас"), false).clicked() {
                            action = SettingsAction::CheckUpdates;
                        }
                    }
                    UpdateStatus::Checking => {
                        ui.horizontal(|ui| {
                            status_dot(ui, p.accent, 6.0);
                            ui.label(egui::RichText::new(lang.t("Checking GitHub...", "Проверяем GitHub...")).size(12.0).color(p.text_secondary));
                        });
                    }
                    UpdateStatus::UpToDate => {
                        ui.horizontal(|ui| {
                            status_dot(ui, p.green, 6.0);
                            ui.label(egui::RichText::new(lang.t("Up to date", "Установлена последняя версия")).size(12.0).color(p.green));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if chip(ui, p, lang.t("Check again", "Проверить"), false).clicked() {
                                    action = SettingsAction::CheckUpdates;
                                }
                            });
                        });
                    }
                    UpdateStatus::Available(info) => {
                        ui.horizontal(|ui| {
                            status_dot(ui, p.accent, 7.0);
                            ui.label(egui::RichText::new(format!("{} v{}", lang.t("Available:", "Доступно:"), info.version)).color(p.text));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if primary_button(ui, p, lang.t("Install & restart", "Обновить и перезапустить"), true).clicked() {
                                    action = SettingsAction::InstallUpdate(info.clone());
                                }
                                ui.hyperlink_to(lang.t("Notes", "Изменения"), &info.html_url);
                            });
                        });
                    }
                    UpdateStatus::Downloading { version, downloaded, total } => {
                        let frac = if *total > 0 { (*downloaded as f32 / *total as f32).clamp(0.0, 1.0) } else { 0.0 };
                        ui.label(egui::RichText::new(format!("{} v{version}… {:.1} / {:.1} MB", lang.t("Downloading", "Загрузка"), *downloaded as f64 / 1_048_576.0, *total as f64 / 1_048_576.0)).size(11.5).color(p.text_secondary));
                        let (bar, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
                        ui.painter().rect_filled(bar, egui::CornerRadius::same(3), p.surface_raised);
                        ui.painter().rect_filled(egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * frac, 6.0)), egui::CornerRadius::same(3), p.accent);
                    }
                    UpdateStatus::Restarting => {
                        ui.label(egui::RichText::new(lang.t("Verified SHA-256. Restarting...", "SHA-256 проверен. Перезапуск...")).color(p.green).size(12.0));
                    }
                    UpdateStatus::Error(err) => {
                        ui.label(egui::RichText::new(err).color(p.red).size(11.5));
                        if chip(ui, p, lang.t("Retry", "Повторить"), false).clicked() {
                            action = SettingsAction::CheckUpdates;
                        }
                    }
                }
            });

            ui.add_space(8.0);

            section_frame(p).show(ui, |ui| {
                heading(ui, p, lang.t("Display channel (0xFF67)", "Канал экрана (0xFF67)"));
                divider(ui, p);
                let has_ff67 = meta.map(|m| m.has_bulk_ff67).unwrap_or(false);
                ui.horizontal(|ui| {
                    status_dot(ui, if has_ff67 { p.green } else { p.text_muted }, 7.0);
                    ui.label(format!("0xFF67: {}   ·   tftMaxFrames = {}", if has_ff67 { lang.t("present", "есть") } else { lang.t("absent", "нет") }, info.tft_max_frames));
                });
                ui.label(
                    egui::RichText::new(if info.tft_max_frames == 0 {
                        lang.t("No built-in display reported by this firmware.", "Прошивка сообщает об отсутствии встроенного экрана.")
                    } else {
                        lang.t("TFT display channel detected.", "Обнаружен встроенный TFT-экран.")
                    })
                    .size(11.5)
                    .color(p.text_muted),
                );
            });
        });
    });

    action
}
