//! Calibration & Hall-Effect Sensor Diagnostics (`0x64` / `0x65` / `0x0F 0x05`).

use std::collections::{BTreeSet, HashMap};

use eframe::egui;

use crate::device::layout;
use crate::device::protocol::SensorSample;
use crate::device::worker::StreamMode;
use crate::i18n::Lang;
use crate::theme::{card_frame, pill, subtle_frame, Palette};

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

#[allow(clippy::too_many_arguments)]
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

    let calibrated_count = layout::KEYS
        .iter()
        .filter(|k| sensors.get(&k.id).map(|s| s.calibrated).unwrap_or(false))
        .count();
    let drifting_count = layout::KEYS
        .iter()
        .filter(|k| {
            sensors
                .get(&k.id)
                .map(|s| s.calibrated && s.travel == 0 && s.drift_counts().abs() > 12)
                .unwrap_or(false)
        })
        .count();

    card_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(lang.t("Magnetic Sensor Calibration", "Калибровка магнитных датчиков"))
                    .strong()
                    .size(14.5),
            );
            pill(ui, &format!("{calibrated_count}/82 {}", lang.t("Calibrated", "Откалибр.")), if calibrated_count == 82 { p.success } else { p.warning });
            if drifting_count > 0 {
                pill(ui, &format!("{drifting_count} {}", lang.t("Drift > 12", "Дрейф > 12")), p.danger);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if calibrating {
                    if ui.add(egui::Button::new(egui::RichText::new(lang.t("Save & Exit Calibration", "Сохранить и выйти")).color(p.accent_text).strong()).fill(p.success)).clicked() {
                        action = CalibAction::SaveAndStop;
                    }
                } else {
                    if ui.add(egui::Button::new(egui::RichText::new(lang.t("Start Calibration (0x64)", "Начать калибровку (0x64)")).color(p.accent_text).strong()).fill(p.accent)).clicked() {
                        action = CalibAction::StartCalibration;
                    }
                    if ui.add(egui::Button::new(lang.t("Clear Calibration", "Сбросить калибровку")).fill(p.card_alt)).clicked() {
                        state.confirm_clear = true;
                    }
                }
            });
        });

        ui.add_space(6.0);
        if calibrating {
            ui.label(
                egui::RichText::new(lang.t(
                    "CALIBRATION ACTIVE — Normal typing is paused. Press every key fully down to the bottom and release, then click Save & Exit Calibration.",
                    "КАЛИБРОВКА АКТИВНА — обычный ввод временно отключён. Нажмите каждую клавишу полностью до упора и отпустите, затем нажмите «Сохранить и выйти».",
                ))
                .color(p.warning)
                .size(12.0),
            );
        } else {
            ui.label(
                egui::RichText::new(lang.t(
                    "Tip: If keys actuate too early or show rest drift (> 8 ADC counts), run calibration or clear old calibration first.",
                    "Совет: если клавиши срабатывают слишком рано или виден дрейф в покое (> 8 отсчётов ADC), выполните перекалибровку.",
                ))
                .color(p.text_muted)
                .size(11.5),
            );
        }

        if state.confirm_clear {
            ui.add_space(6.0);
            subtle_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(lang.t(
                            "Clear stored rest/bottom calibration for all keys? An automatic backup is saved first.",
                            "Сбросить сохранённую калибровку всех клавиш? Сначала будет создана резервная копия.",
                        ))
                        .color(p.danger),
                    );
                    if ui.button(lang.t("Confirm Clear", "Подтвердить сброс")).clicked() {
                        state.confirm_clear = false;
                        action = CalibAction::ClearCalibration;
                    }
                    if ui.button(lang.t("Cancel", "Отмена")).clicked() {
                        state.confirm_clear = false;
                    }
                });
            });
        }
    });

    ui.add_space(6.0);

    ui.columns(2, |cols| {
        // Selected key telemetry
        card_frame(p).show(&mut cols[0], |ui| {
            let key_id = selected.iter().next().copied().unwrap_or(34);
            ui.label(
                egui::RichText::new(format!("{} — {} (id {key_id})", lang.t("Selected Key Telemetry", "Телеметрия клавиши"), layout::key_label(key_id)))
                    .strong()
                    .size(13.5),
            );
            ui.separator();
            if let Some(s) = sensors.get(&key_id) {
                let span = s.rest_adc as i32 - s.bottom_adc as i32;
                egui::Grid::new("cal_grid").num_columns(2).spacing([18.0, 6.0]).show(ui, |ui| {
                    ui.label(lang.t("Status:", "Статус:"));
                    ui.label(egui::RichText::new(if s.calibrated { "Calibrated (1)" } else { "Default / Uncalibrated (0)" }).color(if s.calibrated { p.success } else { p.warning }).strong());
                    ui.end_row();
                    ui.label(lang.t("Rest ADC:", "Покой ADC:"));
                    ui.label(egui::RichText::new(s.rest_adc.to_string()).monospace());
                    ui.end_row();
                    ui.label(lang.t("Bottom ADC:", "Низ ADC:"));
                    ui.label(egui::RichText::new(format!("{} (flag={})", s.bottom_adc, u8::from(s.bottom_flag))).monospace());
                    ui.end_row();
                    ui.label(lang.t("Live ADC:", "Текущий ADC:"));
                    ui.label(egui::RichText::new(s.live_adc.to_string()).monospace().color(p.accent));
                    ui.end_row();
                    ui.label(lang.t("ADC Span:", "Диапазон ADC:"));
                    ui.label(egui::RichText::new(format!("{span} counts")).monospace());
                    ui.end_row();
                    ui.label(lang.t("Travel:", "Ход:"));
                    ui.label(egui::RichText::new(format!("{:.2} mm / {:.1} mm", s.travel_mm(), s.stroke_mm())).monospace());
                    ui.end_row();
                    ui.label(lang.t("Drift from Rest:", "Дрейф от покоя:"));
                    let d = s.drift_counts();
                    ui.label(egui::RichText::new(format!("{d:+} counts")).monospace().color(if d.abs() > 12 && s.travel == 0 { p.danger } else { p.success }));
                    ui.end_row();
                });
            } else {
                ui.label(egui::RichText::new(lang.t("Start calibration to stream live sensor values.", "Запустите калибровку для получения живых значений датчиков.")).color(p.text_muted));
            }
        });

        // Legend & Stream info
        card_frame(p).show(&mut cols[1], |ui| {
            ui.label(egui::RichText::new(lang.t("Legend & Stream Stats", "Легенда и статистика")).strong().size(13.5));
            ui.separator();
            ui.horizontal(|ui| { pill(ui, lang.t("Green", "Зелёный"), p.success); ui.label(lang.t("Calibrated & stable at rest", "Откалибрована, стабильна")); });
            ui.horizontal(|ui| { pill(ui, lang.t("Amber", "Жёлтый"), p.warning); ui.label(lang.t("Not calibrated yet (uses default range)", "Не откалибрована")); });
            ui.horizontal(|ui| { pill(ui, lang.t("Red", "Красный"), p.danger); ui.label(lang.t("Rest drift > 12 ADC counts (recalibrate)", "Дрейф > 12 ADC (перекалибруйте)")); });
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(format!("{}: {}", lang.t("Packets received", "Получено пакетов"), state.total_packets))
                    .monospace()
                    .size(12.0)
                    .color(p.text_muted),
            );
            ui.label(
                egui::RichText::new(format!("{}: {}/82", lang.t("Keys reported", "Клавиш в потоке"), sensors.len()))
                    .monospace()
                    .size(12.0)
                    .color(p.text_muted),
            );
        });
    });

    action
}
