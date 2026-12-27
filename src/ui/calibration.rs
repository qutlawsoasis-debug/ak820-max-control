//! Magnetic sensor calibration & telemetry (`0x64` / `0x65` / `0x0F 0x05`).

use std::collections::{BTreeSet, HashMap};

use eframe::egui;

use crate::device::layout;
use crate::device::protocol::SensorSample;
use crate::device::worker::StreamMode;
use crate::i18n::Lang;
use crate::theme::{section_frame, Palette};
use crate::ui::widgets::{chip, divider, heading, primary_button, status_dot};

pub struct CalibrationState {
    pub confirm_clear: bool,
    pub total_packets: u64,
}

impl Default for CalibrationState {
    fn default() -> Self {
        Self { confirm_clear: false, total_packets: 0 }
    }
}

pub enum CalibAction {
    None,
    StartCalibration,
    SaveAndStop,
    ClearCalibration,
}

pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut CalibrationState,
    sensors: &HashMap<u8, SensorSample>,
    selected: &BTreeSet<u8>,
    stream_mode: StreamMode,
) -> CalibAction {
    let mut action = CalibAction::None;
    let calibrating = stream_mode == StreamMode::Calibration;
    let cal_count = layout::KEYS.iter().filter(|k| sensors.get(&k.id).map(|s| s.calibrated).unwrap_or(false)).count();
    let drift_count = layout::KEYS.iter().filter(|k| sensors.get(&k.id).map(|s| s.calibrated && s.travel == 0 && s.drift_counts().abs() > 12).unwrap_or(false)).count();

    section_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            heading(ui, p, lang.t("Sensor calibration", "Калибровка датчиков"));
            ui.add_space(10.0);
            status_dot(ui, if cal_count == 82 { p.green } else if cal_count > 0 { p.amber } else { p.text_muted }, 7.0);
            ui.label(egui::RichText::new(format!("{cal_count}/82")).font(egui::FontId::monospace(12.0)).color(p.text_secondary));
            if drift_count > 0 {
                status_dot(ui, p.red, 7.0);
                ui.label(egui::RichText::new(format!("{drift_count} drift")).size(11.5).color(p.red));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if calibrating {
                    if primary_button(ui, p, lang.t("Save & finish", "Сохранить и выйти"), true).clicked() {
                        action = CalibAction::SaveAndStop;
                    }
                } else {
                    if primary_button(ui, p, lang.t("Start calibration", "Начать калибровку"), true).clicked() {
                        action = CalibAction::StartCalibration;
                    }
                    if chip(ui, p, lang.t("Clear", "Сбросить"), false).clicked() {
                        state.confirm_clear = true;
                    }
                }
            });
        });

        let msg = if calibrating {
            (lang.t("Typing is paused. Press every key fully down and release, then click Save & finish.",
                    "Ввод временно отключён. Нажмите каждую клавишу до упора и отпустите, затем сохраните."), p.amber)
        } else {
            (lang.t("Press Start to read all 82 magnetic sensors live (rest ADC, bottom ADC, drift).",
                    "Нажмите «Начать калибровку» для живого опроса всех 82 датчиков (покой, низ, дрейф)."), p.text_muted)
        };
        ui.label(egui::RichText::new(msg.0).size(11.5).color(msg.1));

        if state.confirm_clear {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Clear calibration for all keys? Backup is created first.", "Сбросить калибровку всех клавиш? Сначала создастся бэкап.")).color(p.red));
                if primary_button(ui, p, lang.t("Confirm", "Подтвердить"), true).clicked() {
                    state.confirm_clear = false;
                    action = CalibAction::ClearCalibration;
                }
                if chip(ui, p, lang.t("Cancel", "Отмена"), false).clicked() {
                    state.confirm_clear = false;
                }
            });
        }
    });

    ui.add_space(8.0);

    ui.columns(2, |cols| {
        section_frame(p).show(&mut cols[0], |ui| {
            let key_id = selected.iter().next().copied().unwrap_or(34);
            heading(ui, p, &format!("{} — {} (id {key_id})", lang.t("Key telemetry", "Телеметрия"), layout::key_label(key_id)));
            divider(ui, p);
            if let Some(s) = sensors.get(&key_id) {
                egui::Grid::new("cal_grid_v2").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                    ui.label(egui::RichText::new(lang.t("Status", "Статус")).color(p.text_muted));
                    ui.label(egui::RichText::new(if s.calibrated { lang.t("Calibrated", "Откалибрована") } else { lang.t("Default", "Не откалибр.") }).color(if s.calibrated { p.green } else { p.amber }));
                    ui.end_row();
                    ui.label(egui::RichText::new("Rest ADC").color(p.text_muted));
                    ui.label(egui::RichText::new(s.rest_adc.to_string()).font(egui::FontId::monospace(12.0)));
                    ui.end_row();
                    ui.label(egui::RichText::new("Bottom ADC").color(p.text_muted));
                    ui.label(egui::RichText::new(format!("{} (flag {})", s.bottom_adc, u8::from(s.bottom_flag))).font(egui::FontId::monospace(12.0)));
                    ui.end_row();
                    ui.label(egui::RichText::new("Live ADC").color(p.text_muted));
                    ui.label(egui::RichText::new(s.live_adc.to_string()).font(egui::FontId::monospace(12.0)).color(p.accent));
                    ui.end_row();
                    ui.label(egui::RichText::new(lang.t("Travel", "Ход")).color(p.text_muted));
                    ui.label(egui::RichText::new(format!("{:.2} / {:.1} mm", s.travel_mm(), s.stroke_mm())).font(egui::FontId::monospace(12.0)));
                    ui.end_row();
                    ui.label(egui::RichText::new(lang.t("Rest drift", "Дрейф")).color(p.text_muted));
                    let d = s.drift_counts();
                    ui.label(egui::RichText::new(format!("{d:+} counts")).font(egui::FontId::monospace(12.0)).color(if d.abs() > 12 && s.travel == 0 { p.red } else { p.green }));
                    ui.end_row();
                });
            } else {
                ui.label(egui::RichText::new(lang.t("No samples yet.", "Поток не запущен.")).color(p.text_muted));
            }
        });

        section_frame(p).show(&mut cols[1], |ui| {
            heading(ui, p, lang.t("Status legend", "Обозначения"));
            divider(ui, p);
            ui.horizontal(|ui| { status_dot(ui, p.green, 8.0); ui.label(lang.t("Calibrated and stable", "Откалибрована и стабильна")); });
            ui.horizontal(|ui| { status_dot(ui, p.amber, 8.0); ui.label(lang.t("Uncalibrated (default range)", "Не откалибрована")); });
            ui.horizontal(|ui| { status_dot(ui, p.red, 8.0); ui.label(lang.t("Drift > 12 ADC at rest", "Дрейф > 12 ADC в покое")); });
            divider(ui, p);
            ui.label(egui::RichText::new(format!("{}: {}  ·  {}/82", lang.t("Packets", "Пакеты"), state.total_packets, sensors.len())).font(egui::FontId::monospace(11.5)).color(p.text_muted));
        });
    });

    action
}
