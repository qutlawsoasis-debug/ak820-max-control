//! Actuation Point & Rapid Trigger panel with live animated switch cross-section visualizer.

use std::collections::{BTreeSet, HashMap};

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::device::catalog::RtLimits;
use crate::device::layout;
use crate::device::protocol::{
    decode_rt, set_rt, KeyRt, RegionDump, SensorSample, RT_FLAG_BOTTOM_OPT, RT_FLAG_CONTINUOUS,
    RT_FLAG_RAMPAGE,
};
use crate::device::worker::StreamMode;
use crate::i18n::Lang;
use crate::theme::{card_frame, pill, Palette};

pub struct PerformanceState {
    pub link_rt_sens: bool,
}

impl Default for PerformanceState {
    fn default() -> Self {
        Self { link_rt_sens: true }
    }
}

pub enum PerfAction {
    None,
    ApplyRt,
    ToggleLiveStream(StreamMode),
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut PerformanceState,
    dump: &mut RegionDump,
    limits: RtLimits,
    selected: &BTreeSet<u8>,
    sensors: &HashMap<u8, SensorSample>,
    stream_mode: StreamMode,
    rt_dirty: &mut bool,
) -> PerfAction {
    let mut action = PerfAction::None;
    let ids: Vec<u8> = if selected.is_empty() {
        layout::all_ids()
    } else {
        selected.iter().copied().collect()
    };
    let primary_id = ids.first().copied().unwrap_or(34);
    let mut cur = decode_rt(&dump.rt, primary_id, limits);

    // Quick presets strip
    card_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(lang.t("Quick Presets:", "Быстрые пресеты:"))
                    .strong()
                    .size(13.0),
            );
            let presets: &[(&str, &str, u16, u16, u16, u8)] = &[
                ("Ultra FPS", "Ультра FPS", 10, 8, 8, RT_FLAG_CONTINUOUS),
                ("Valorant / CS2", "Valorant / CS2", 30, 12, 12, RT_FLAG_CONTINUOUS),
                ("Balanced", "Баланс", 120, 20, 20, RT_FLAG_CONTINUOUS),
                ("Typing", "Печать", 180, 0, 0, 0),
                ("Deep Safe", "Безопасный", 240, 0, 0, 0),
            ];
            for &(en, ru, act, pr, rel, fl) in presets {
                if ui.button(lang.t(en, ru)).clicked() {
                    let target = if selected.is_empty() {
                        layout::all_ids()
                    } else {
                        selected.iter().copied().collect()
                    };
                    for id in target {
                        let existing = decode_rt(&dump.rt, id, limits);
                        set_rt(
                            &mut dump.rt,
                            id,
                            KeyRt {
                                switch_type: existing.switch_type,
                                flags: fl,
                                actuation: act,
                                press: pr,
                                release: rel,
                            },
                            limits,
                        );
                    }
                    *rt_dirty = true;
                    cur = decode_rt(&dump.rt, primary_id, limits);
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let apply_btn = egui::Button::new(
                    egui::RichText::new(lang.t("Apply to Keyboard", "Записать в клавиатуру"))
                        .color(if *rt_dirty { p.accent_text } else { p.text })
                        .strong(),
                )
                .fill(if *rt_dirty { p.accent } else { p.card_alt });
                if ui.add(apply_btn).clicked() {
                    action = PerfAction::ApplyRt;
                }
                if *rt_dirty {
                    pill(ui, lang.t("Unsaved", "Не сохранено"), p.warning);
                }
            });
        });
    });

    ui.add_space(6.0);

    ui.columns(2, |cols| {
        // Left: Actuation & Rapid Trigger Controls
        card_frame(p).show(&mut cols[0], |ui| {
            let scope_text = if selected.is_empty() {
                lang.t("All 82 keys", "Все 82 клавиши").to_string()
            } else if selected.len() == 1 {
                format!("{} (id {})", layout::key_label(primary_id), primary_id)
            } else {
                format!("{} {}", selected.len(), lang.t("keys selected", "клавиш выбрано"))
            };
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(lang.t("Actuation & Rapid Trigger", "Срабатывание и Rapid Trigger"))
                        .strong()
                        .size(14.5),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pill(ui, &scope_text, p.accent);
                });
            });
            ui.add_space(8.0);

            // Actuation slider
            let mut act_mm = cur.actuation as f32 / 100.0;
            let act_min = limits.actuation_min as f32 / 100.0;
            let act_max = limits.actuation_max as f32 / 100.0;
            ui.horizontal(|ui| {
                ui.label(lang.t("Actuation Point", "Точка срабатывания"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{act_mm:.2} mm")).monospace().strong().color(p.accent));
                });
            });
            if ui.add(egui::Slider::new(&mut act_mm, act_min..=act_max).step_by(0.01).show_value(false)).changed() {
                cur.actuation = (act_mm * 100.0).round() as u16;
                apply_rt_patch(&mut dump.rt, &ids, |k| k.actuation = cur.actuation, limits);
                *rt_dirty = true;
            }

            ui.separator();

            // RT Toggle
            let mut rt_on = cur.rt_enabled();
            ui.horizontal(|ui| {
                if ui.checkbox(&mut rt_on, egui::RichText::new(lang.t("Enable Rapid Trigger", "Включить Rapid Trigger")).strong()).changed() {
                    let (pr, rel) = if rt_on {
                        (limits.sens_default, limits.sens_default)
                    } else {
                        (0, 0)
                    };
                    apply_rt_patch(
                        &mut dump.rt,
                        &ids,
                        |k| {
                            k.press = pr;
                            k.release = rel;
                        },
                        limits,
                    );
                    cur.press = pr;
                    cur.release = rel;
                    *rt_dirty = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut state.link_rt_sens, lang.t("Link press/release", "Связать нажатие/отпускание"));
                });
            });

            let sens_min = limits.sens_min as f32 / 100.0;
            let sens_max = limits.sens_max as f32 / 100.0;

            ui.add_enabled_ui(rt_on, |ui| {
                let mut press_mm = (cur.press.max(limits.sens_min)) as f32 / 100.0;
                ui.horizontal(|ui| {
                    ui.label(lang.t("Press Sensitivity (down)", "Чувствительность нажатия"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(format!("{press_mm:.2} mm")).monospace().color(p.accent));
                    });
                });
                if ui.add(egui::Slider::new(&mut press_mm, sens_min..=sens_max).step_by(0.01).show_value(false)).changed() {
                    let val = (press_mm * 100.0).round() as u16;
                    apply_rt_patch(
                        &mut dump.rt,
                        &ids,
                        |k| {
                            k.press = val;
                            if state.link_rt_sens {
                                k.release = val;
                            }
                        },
                        limits,
                    );
                    *rt_dirty = true;
                }

                let mut rel_mm = (cur.release.max(limits.sens_min)) as f32 / 100.0;
                ui.horizontal(|ui| {
                    ui.label(lang.t("Release Sensitivity (up)", "Чувствительность отпускания"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(format!("{rel_mm:.2} mm")).monospace().color(p.success));
                    });
                });
                if ui.add(egui::Slider::new(&mut rel_mm, sens_min..=sens_max).step_by(0.01).show_value(false)).changed() {
                    let val = (rel_mm * 100.0).round() as u16;
                    apply_rt_patch(
                        &mut dump.rt,
                        &ids,
                        |k| {
                            k.release = val;
                            if state.link_rt_sens {
                                k.press = val;
                            }
                        },
                        limits,
                    );
                    *rt_dirty = true;
                }
            });

            ui.separator();

            // Hardware RT flags
            ui.label(egui::RichText::new(lang.t("Switch Engine Flags", "Флаги магнитного движка")).strong().size(12.5));
            let mut continuous = cur.continuous();
            if ui.checkbox(&mut continuous, lang.t("Continuous Rapid Trigger (full travel)", "Непрерывный RT (полный ход)")).changed() {
                apply_rt_patch(
                    &mut dump.rt,
                    &ids,
                    |k| {
                        if continuous { k.flags |= RT_FLAG_CONTINUOUS } else { k.flags &= !RT_FLAG_CONTINUOUS }
                    },
                    limits,
                );
                *rt_dirty = true;
            }
            let mut bottom_opt = cur.bottom_opt();
            if ui.checkbox(&mut bottom_opt, lang.t("Bottom-out optimization", "Оптимизация нижнего упора")).changed() {
                apply_rt_patch(
                    &mut dump.rt,
                    &ids,
                    |k| {
                        if bottom_opt { k.flags |= RT_FLAG_BOTTOM_OPT } else { k.flags &= !RT_FLAG_BOTTOM_OPT }
                    },
                    limits,
                );
                *rt_dirty = true;
            }
            let mut rampage = cur.rampage();
            if ui.checkbox(&mut rampage, lang.t("Rampage / fast-scan flag", "Режим Rampage (быстрый опрос)")).changed() {
                apply_rt_patch(
                    &mut dump.rt,
                    &ids,
                    |k| {
                        if rampage { k.flags |= RT_FLAG_RAMPAGE } else { k.flags &= !RT_FLAG_RAMPAGE }
                    },
                    limits,
                );
                *rt_dirty = true;
            }

            ui.horizontal(|ui| {
                ui.label(lang.t("Switch profile ID:", "ID профиля свитча:"));
                let mut sw = cur.switch_type;
                if ui.add(egui::DragValue::new(&mut sw).range(0..=15)).changed() {
                    apply_rt_patch(&mut dump.rt, &ids, |k| k.switch_type = sw, limits);
                    *rt_dirty = true;
                }
            });
        });

        // Right: Live Hall-Effect Switch Cross-Section Visualizer
        card_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(lang.t("Live Switch Travel Monitor", "Монитор хода свитча"))
                        .strong()
                        .size(14.5),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let streaming = stream_mode == StreamMode::Simulation;
                    let btn_lbl = if streaming {
                        lang.t("Stop Live Test", "Стоп тест")
                    } else {
                        lang.t("Start Live Test", "Запустить тест")
                    };
                    let btn = egui::Button::new(btn_lbl)
                        .fill(if streaming { p.danger } else { p.card_alt });
                    if ui.add(btn).clicked() {
                        action = PerfAction::ToggleLiveStream(if streaming {
                            StreamMode::Off
                        } else {
                            StreamMode::Simulation
                        });
                    }
                });
            });
            ui.label(
                egui::RichText::new(lang.t(
                    "Uses firmware simulation stream (0x66/0x67). Press any key to inspect depth in real time.",
                    "Использует поток симуляции (0x66/0x67). Нажимайте клавиши для контроля глубины в реальном времени.",
                ))
                .size(11.5)
                .color(p.text_muted),
            );
            ui.add_space(6.0);

            let live_sample = sensors.get(&primary_id).copied();
            let travel_mm = live_sample.map(|s| s.travel_mm()).unwrap_or(0.0);
            let max_mm = limits.travel as f32 / 100.0;

            let (viz_rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 156.0),
                Sense::hover(),
            );
            draw_switch_gauge(ui, p, viz_rect, layout::key_label(primary_id), &cur, travel_mm, max_mm, live_sample);

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {}   {}: {:.2} mm   {}: {}",
                        lang.t("Key", "Клавиша"),
                        layout::key_label(primary_id),
                        lang.t("Travel", "Ход"),
                        travel_mm,
                        "ADC",
                        live_sample.map(|s| s.live_adc.to_string()).unwrap_or_else(|| "—".into())
                    ))
                    .monospace()
                    .size(12.0),
                );
            });
        });
    });

    action
}

fn apply_rt_patch(rt: &mut [u8], ids: &[u8], f: impl Fn(&mut KeyRt), limits: RtLimits) {
    for &id in ids {
        let mut k = decode_rt(rt, id, limits);
        f(&mut k);
        set_rt(rt, id, k, limits);
    }
}

use eframe::egui::Sense;

#[allow(clippy::too_many_arguments)]
fn draw_switch_gauge(
    ui: &egui::Ui,
    p: &Palette,
    rect: Rect,
    key_label: &str,
    rt: &KeyRt,
    travel_mm: f32,
    max_mm: f32,
    sample: Option<SensorSample>,
) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(10), p.board_inner);
    painter.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, p.border), StrokeKind::Inside);

    // Draw vertical travel shaft on the left
    let shaft = Rect::from_min_max(
        Pos2::new(rect.left() + 48.0, rect.top() + 20.0),
        Pos2::new(rect.left() + 110.0, rect.bottom() - 22.0),
    );
    painter.rect_filled(shaft, CornerRadius::same(6), Color32::from_rgb(20, 26, 36));
    painter.rect_stroke(shaft, CornerRadius::same(6), Stroke::new(1.0_f32, p.border), StrokeKind::Inside);

    // Depth scale ticks
    for step in 0..=4 {
        let mm = max_mm * (step as f32 / 4.0);
        let y = shaft.top() + shaft.height() * (step as f32 / 4.0);
        painter.line_segment(
            [Pos2::new(shaft.left() - 6.0, y), Pos2::new(shaft.left(), y)],
            Stroke::new(1.0_f32, p.text_muted),
        );
        painter.text(
            Pos2::new(shaft.left() - 10.0, y),
            Align2::RIGHT_CENTER,
            format!("{mm:.1}"),
            FontId::monospace(10.0),
            p.text_muted,
        );
    }

    // Current depth fill
    let frac = (travel_mm / max_mm.max(0.01)).clamp(0.0, 1.0);
    let plunger_y = shaft.top() + shaft.height() * frac;
    let fill_rect = Rect::from_min_max(shaft.min, Pos2::new(shaft.right(), plunger_y));
    painter.rect_filled(
        fill_rect,
        CornerRadius::same(4),
        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 150),
    );
    painter.line_segment(
        [Pos2::new(shaft.left() - 4.0, plunger_y), Pos2::new(shaft.right() + 4.0, plunger_y)],
        Stroke::new(2.5_f32, Color32::WHITE),
    );

    // Actuation threshold line
    let act_frac = (rt.actuation as f32 / 100.0 / max_mm.max(0.01)).clamp(0.0, 1.0);
    let act_y = shaft.top() + shaft.height() * act_frac;
    painter.line_segment(
        [Pos2::new(shaft.left() - 2.0, act_y), Pos2::new(shaft.right() + 26.0, act_y)],
        Stroke::new(2.0_f32, p.warning),
    );
    painter.text(
        Pos2::new(shaft.right() + 30.0, act_y),
        Align2::LEFT_CENTER,
        format!("ACT {:.2} mm", rt.actuation as f32 / 100.0),
        FontId::monospace(11.0),
        p.warning,
    );

    // RT band preview below shaft indicator
    if rt.rt_enabled() {
        let press_h = ((rt.press as f32 / 100.0) / max_mm.max(0.01)) * shaft.height();
        let rel_h = ((rt.release as f32 / 100.0) / max_mm.max(0.01)) * shaft.height();
        let band_top = (plunger_y - rel_h).max(shaft.top());
        let band_bot = (plunger_y + press_h).min(shaft.bottom());
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(shaft.right() + 6.0, band_top), Pos2::new(shaft.right() + 14.0, band_bot)),
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(p.success.r(), p.success.g(), p.success.b(), 150),
        );
    }

    // Readout card on right
    let info_x = shaft.right() + 135.0;
    if info_x < rect.right() - 60.0 {
        painter.text(
            Pos2::new(info_x, rect.top() + 38.0),
            Align2::LEFT_CENTER,
            format!("KEY  {key_label}"),
            FontId::proportional(18.0),
            p.text,
        );
        let status = if let Some(s) = sample {
            if s.calibrated { "CALIBRATED" } else { "UNCALIBRATED" }
        } else {
            "IDLE"
        };
        let status_col = if sample.map(|s| s.calibrated).unwrap_or(false) {
            p.success
        } else if sample.is_some() {
            p.warning
        } else {
            p.text_muted
        };
        painter.text(
            Pos2::new(info_x, rect.top() + 62.0),
            Align2::LEFT_CENTER,
            status,
            FontId::monospace(11.0),
            status_col,
        );
        painter.text(
            Pos2::new(info_x, rect.top() + 82.0),
            Align2::LEFT_CENTER,
            format!("RT ↓ {:.2} mm", rt.press as f32 / 100.0),
            FontId::monospace(12.0),
            p.accent,
        );
        painter.text(
            Pos2::new(info_x, rect.top() + 100.0),
            Align2::LEFT_CENTER,
            format!("RT ↑ {:.2} mm", rt.release as f32 / 100.0),
            FontId::monospace(12.0),
            p.success,
        );
        if let Some(s) = sample {
        painter.text(
            Pos2::new(info_x, rect.top() + 124.0),
            Align2::LEFT_CENTER,
            format!("Rest {}  Bot {}", s.rest_adc, s.bottom_adc),
            FontId::monospace(10.5),
            p.text_muted,
        );
        painter.text(
            Pos2::new(info_x, rect.top() + 142.0),
            Align2::LEFT_CENTER,
            format!("Live {}  Drift {:+}", s.live_adc, s.drift_counts()),
            FontId::monospace(10.5),
            p.text_muted,
        );
        }
    }
}
