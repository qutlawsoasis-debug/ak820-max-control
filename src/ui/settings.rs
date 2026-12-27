//! Hardware Settings, Factory Resets, Screen/TFT status, and App Preferences.

use eframe::egui;

use crate::device::protocol::{decode_info, decode_settings, encode_settings, reset_arg, RegionDump, POLLING_RATES};
use crate::device::transport::ConnectedDeviceMeta;
use crate::i18n::Lang;
use crate::storage::{self, AppConfig};
use crate::theme::{card_frame, pill, subtle_frame, Palette, ThemeMode};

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
) -> SettingsAction {
    let mut action = SettingsAction::None;
    let mut s = decode_settings(&dump.settings);
    let info = decode_info(&dump.info);

    ui.columns(2, |cols| {
        // Left: Device Hardware Settings
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Hardware Settings (0x11/0x21)", "Настройки клавиатуры (0x11/0x21)")).strong().size(14.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(
                        egui::RichText::new(lang.t("Apply Settings", "Записать"))
                            .color(if *settings_dirty { p.accent_text } else { p.text })
                            .strong(),
                    )
                    .fill(if *settings_dirty { p.accent } else { p.card_alt });
                    if ui.add(btn).clicked() {
                        action = SettingsAction::ApplySettings;
                    }
                });
            });
            ui.separator();

            ui.label(egui::RichText::new(lang.t("USB Polling Rate", "Частота опроса USB")).strong().size(12.5));
            ui.horizontal(|ui| {
                for &(val, label) in POLLING_RATES {
                    let active = s.polling == val;
                    let btn = egui::Button::new(
                        egui::RichText::new(label).color(if active { p.accent_text } else { p.text }),
                    )
                    .fill(if active { p.accent } else { p.card_alt });
                    if ui.add(btn).clicked() {
                        s.polling = val;
                        dump.settings = encode_settings(&dump.settings, s);
                        *settings_dirty = true;
                    }
                }
            });

            ui.add_space(6.0);
            let mut sleep = s.sleep_minutes;
            if ui.add(egui::Slider::new(&mut sleep, 0..=30).text(lang.t("Sleep timeout (min, 0 = off)", "Таймаут сна (мин, 0 = выкл)"))).changed() {
                s.sleep_minutes = sleep;
                dump.settings = encode_settings(&dump.settings, s);
                *settings_dirty = true;
            }

            let mut top_dz = s.top_dead_zone as f32 / 100.0;
            if ui.add(egui::Slider::new(&mut top_dz, 0.0..=1.0).step_by(0.01).suffix(" mm").text(lang.t("Top dead zone", "Верхняя мёртвая зона"))).changed() {
                s.top_dead_zone = (top_dz * 100.0).round() as u8;
                dump.settings = encode_settings(&dump.settings, s);
                *settings_dirty = true;
            }

            let mut bot_dz = s.bottom_dead_zone as f32 / 100.0;
            if ui.add(egui::Slider::new(&mut bot_dz, 0.0..=1.0).step_by(0.01).suffix(" mm").text(lang.t("Bottom dead zone", "Нижняя мёртвая зона"))).changed() {
                s.bottom_dead_zone = (bot_dz * 100.0).round() as u8;
                dump.settings = encode_settings(&dump.settings, s);
                *settings_dirty = true;
            }

            if ui.checkbox(&mut s.stability, lang.t("Stability mode (byte 11)", "Режим стабильности (байт 11)")).changed()
                || ui.checkbox(&mut s.adaptive_calibration, lang.t("Adaptive calibration (byte 14)", "Адаптивная калибровка (байт 14)")).changed()
                || ui.checkbox(&mut s.all_key_wake, lang.t("All-key wake from sleep (byte 15)", "Пробуждение любой клавишей (байт 15)")).changed()
            {
                dump.settings = encode_settings(&dump.settings, s);
                *settings_dirty = true;
            }

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(lang.t(
                    "Note: All fields are persisted to region 0x11/0x21. On some Sonix firmware builds, polling/sleep flags are stored but may require firmware support to take effect.",
                    "Примечание: все поля пишутся в регион 0x11/0x21. На отдельных версиях прошивки Sonix некоторые флаги сохраняются, но могут игнорироваться самой прошивкой.",
                ))
                .size(11.0)
                .color(p.text_muted),
            );

            ui.separator();
            ui.label(egui::RichText::new(lang.t("Factory & Partial Resets (0x0F)", "Сброс разделов памяти (0x0F)")).strong().size(12.5));
            ui.horizontal_wrapped(|ui| {
                for (arg, en, ru) in [
                    (reset_arg::KEYS_RT_DKS, "Keys + RT + DKS", "Клавиши + RT + DKS"),
                    (reset_arg::LED_COLORS, "LED + Colors", "Подсветка"),
                    (reset_arg::MACROS, "Macros", "Макросы"),
                    (reset_arg::CLEAR_CALIBRATION, "Calibration", "Калибровка"),
                    (reset_arg::FACTORY_ALL, "FULL FACTORY RESET", "ПОЛНЫЙ СБРОС"),
                ] {
                    let is_full = arg == reset_arg::FACTORY_ALL;
                    let btn = egui::Button::new(
                        egui::RichText::new(lang.t(en, ru)).color(if is_full { egui::Color32::WHITE } else { p.text }),
                    )
                    .fill(if is_full { p.danger } else { p.card_alt });
                    if ui.add(btn).clicked() {
                        state.pending_reset = Some((arg, lang.t(en, ru).to_string()));
                    }
                }
            });

            if let Some((arg, label)) = state.pending_reset.clone() {
                ui.add_space(6.0);
                subtle_frame(p).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{} {label}?", lang.t("Auto-backup & reset", "Создать бэкап и сбросить")))
                                .color(p.danger),
                        );
                        if ui.button(lang.t("Confirm", "Подтвердить")).clicked() {
                            state.pending_reset = None;
                            action = SettingsAction::Reset(arg);
                        }
                        if ui.button(lang.t("Cancel", "Отмена")).clicked() {
                            state.pending_reset = None;
                        }
                    });
                });
            }
        });

        // Right: App Preferences + Display/TFT Status
        cols[1].vertical(|ui| {
            card_frame(p).show(ui, |ui| {
                ui.label(egui::RichText::new(lang.t("Application Preferences", "Настройки приложения")).strong().size(14.5));
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label(lang.t("Language:", "Язык:"));
                    if ui.selectable_label(cfg.lang == Lang::En, "English").clicked() {
                        cfg.lang = Lang::En;
                        action = SettingsAction::ConfigChanged;
                    }
                    if ui.selectable_label(cfg.lang == Lang::Ru, "Русский").clicked() {
                        cfg.lang = Lang::Ru;
                        action = SettingsAction::ConfigChanged;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(lang.t("Theme:", "Тема:"));
                    if ui.selectable_label(cfg.theme == ThemeMode::Dark, lang.t("Dark", "Тёмная")).clicked() {
                        cfg.theme = ThemeMode::Dark;
                        action = SettingsAction::ConfigChanged;
                    }
                    if ui.selectable_label(cfg.theme == ThemeMode::Light, lang.t("Light", "Светлая")).clicked() {
                        cfg.theme = ThemeMode::Light;
                        action = SettingsAction::ConfigChanged;
                    }
                });

                if ui.checkbox(&mut cfg.auto_backup, lang.t("Auto-backup before resets and restores", "Автобэкап перед сбросом и восстановлением")).changed() {
                    action = SettingsAction::ConfigChanged;
                }
                if ui.checkbox(&mut cfg.close_to_tray, lang.t("Keep running in system tray on close", "Сворачивать в трей при закрытии")).changed() {
                    action = SettingsAction::ConfigChanged;
                }
                #[cfg(windows)]
                {
                    let mut auto = storage::is_autostart_enabled();
                    if ui.checkbox(&mut auto, lang.t("Start with Windows (minimized)", "Автозапуск с Windows")).changed() {
                        let _ = storage::set_autostart(auto);
                    }
                }

                ui.separator();
                let is_demo = meta.map(|m| m.is_demo).unwrap_or(false);
                if ui.button(if is_demo {
                    lang.t("Switch to Live USB Keyboard", "Подключиться к реальной клавиатуре")
                } else {
                    lang.t("Switch to Virtual Demo Mode", "Включить демо-режим (без USB)")
                }).clicked() {
                    action = SettingsAction::ToggleDemo(!is_demo);
                }
            });

            ui.add_space(6.0);

            card_frame(p).show(ui, |ui| {
                ui.label(egui::RichText::new(lang.t("TFT Screen / Bulk Channel (0xFF67)", "TFT-экран / канал 0xFF67")).strong().size(13.5));
                ui.separator();
                let has_ff67 = meta.map(|m| m.has_bulk_ff67).unwrap_or(false);
                ui.horizontal(|ui| {
                    pill(
                        ui,
                        if has_ff67 { lang.t("0xFF67 Present", "0xFF67 найден") } else { lang.t("Not Present", "Не найден") },
                        if has_ff67 { p.success } else { p.text_muted },
                    );
                    pill(
                        ui,
                        &format!("tftMaxFrames = {}", info.tft_max_frames),
                        if info.tft_max_frames > 0 { p.accent } else { p.text_muted },
                    );
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(if info.tft_max_frames == 0 {
                        lang.t(
                            "Firmware reports tftMaxFrames = 0 (no built-in TFT display detected on this AK820 MAX HE revision). The 0xFF67 bulk interface is reserved in the USB descriptor.",
                            "Прошивка сообщает tftMaxFrames = 0 (встроенный экран на данной ревизии AK820 MAX HE отсутствует; интерфейс 0xFF67 зарезервирован в USB-дескрипторе).",
                        )
                    } else {
                        lang.t(
                            "Display detected by firmware. Bulk media channel 0xFF67 is ready.",
                            "Экран обнаружен прошивкой. Канал 0xFF67 доступен.",
                        )
                    })
                    .size(11.5)
                    .color(p.text_muted),
                );
            });
        });
    });

    action
}
