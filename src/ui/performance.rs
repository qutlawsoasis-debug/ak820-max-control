//! Actuation & Rapid Trigger panel — clean industrial layout with custom filled precision sliders.

use std::collections::{BTreeSet, HashMap};

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::device::catalog::RtLimits;
use crate::device::layout;
use crate::device::protocol::{
    decode_rt, set_rt, KeyRt, RegionDump, SensorSample, RT_FLAG_BOTTOM_OPT, RT_FLAG_CONTINUOUS,
    RT_FLAG_RAMPAGE,
};
use crate::device::worker::StreamMode;
use crate::i18n::Lang;
use crate::theme::{section_frame, semibold_font, Palette};
use crate::ui::widgets::{chip, divider, filled_slider, heading, primary_button, status_dot, toggle_switch};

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

    ui.columns(2, |cols| {
        // Left: Actuation & Rapid Trigger Controls
        section_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Actuation & Rapid Trigger", "Срабатывание и Rapid Trigger"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if *rt_dirty {
                        lang.t("Save changes", "Сохранить")
                    } else {
                        lang.t("Saved", "Сохранено")
                    };
                    if primary_button(ui, p, lbl, *rt_dirty).clicked() {
                        action = PerfAction::ApplyRt;
                    }
                });
            });

            // Presets inline — clean, compact, no extra card eating height
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for &(en, ru, act, pr, rel, fl) in &[
                    ("FPS 0.1", "FPS 0.1", 10u16, 8u16, 8u16, RT_FLAG_CONTINUOUS),
                    ("CS2 / Val", "CS2 / Val", 30, 12, 12, RT_FLAG_CONTINUOUS),
                    ("Balanced", "Баланс", 120, 20, 20, RT_FLAG_CONTINUOUS),
                    ("Typing", "Печать", 180, 0, 0, 0),
                    ("Deep", "Глубокий", 240, 0, 0, 0),
                ] {
                    if chip(ui, p, lang.t(en, ru), false).clicked() {
                        for &id in &ids {
                            let existing = decode_rt(&dump.rt, id, limits);
                            set_rt(&mut dump.rt, id, KeyRt { switch_type: existing.switch_type, flags: fl, actuation: act, press: pr, release: rel }, limits);
                        }
                        *rt_dirty = true;
                        cur = decode_rt(&dump.rt, primary_id, limits);
                    }
                }
            });

            divider(ui, p);

            // Actuation Point
            let mut act_mm = cur.actuation as f32 / 100.0;
            let act_min = limits.actuation_min as f32 / 100.0;
            let act_max = limits.actuation_max as f32 / 100.0;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Actuation point", "Точка срабатывания")).size(12.5).color(p.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{act_mm:.2} mm")).font(FontId::monospace(12.5)).color(p.text));
                });
            });
            if filled_slider(ui, p, &mut act_mm, act_min..=act_max, 0.01, p.accent, true) {
                cur.actuation = (act_mm * 100.0).round() as u16;
                apply_rt_patch(&mut dump.rt, &ids, |k| k.actuation = cur.actuation, limits);
                *rt_dirty = true;
            }

            divider(ui, p);

            let mut rt_on = cur.rt_enabled();
            ui.horizontal(|ui| {
                if toggle_switch(ui, p, &mut rt_on, lang.t("Rapid Trigger", "Rapid Trigger")) {
                    let (pr, rel) = if rt_on { (limits.sens_default, limits.sens_default) } else { (0, 0) };
                    apply_rt_patch(&mut dump.rt, &ids, |k| { k.press = pr; k.release = rel; }, limits);
                    cur.press = pr;
                    cur.release = rel;
                    *rt_dirty = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut state.link_rt_sens, egui::RichText::new(lang.t("Link ↓/↑", "Связать ↓/↑")).size(11.5).color(p.text_muted));
                });
            });
            ui.add_space(4.0);

            let sens_min = limits.sens_min as f32 / 100.0;
            let sens_max = limits.sens_max as f32 / 100.0;

            let mut press_mm = cur.press.max(limits.sens_min) as f32 / 100.0;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Press sensitivity", "Нажатие (↓)")).size(12.0).color(if rt_on { p.text_secondary } else { p.text_muted }));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{press_mm:.2} mm")).font(FontId::monospace(12.0)).color(if rt_on { p.text } else { p.text_muted }));
                });
            });
            if filled_slider(ui, p, &mut press_mm, sens_min..=sens_max, 0.01, p.accent, rt_on) {
                let val = (press_mm * 100.0).round() as u16;
                apply_rt_patch(&mut dump.rt, &ids, |k| { k.press = val; if state.link_rt_sens { k.release = val; } }, limits);
                *rt_dirty = true;
            }

            let mut rel_mm = cur.release.max(limits.sens_min) as f32 / 100.0;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Release sensitivity", "Отпускание (↑)")).size(12.0).color(if rt_on { p.text_secondary } else { p.text_muted }));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{rel_mm:.2} mm")).font(FontId::monospace(12.0)).color(if rt_on { p.text } else { p.text_muted }));
                });
            });
            if filled_slider(ui, p, &mut rel_mm, sens_min..=sens_max, 0.01, p.green, rt_on) {
                let val = (rel_mm * 100.0).round() as u16;
                apply_rt_patch(&mut dump.rt, &ids, |k| { k.release = val; if state.link_rt_sens { k.press = val; } }, limits);
                *rt_dirty = true;
            }

            divider(ui, p);

            ui.horizontal_wrapped(|ui| {
                let mut continuous = cur.continuous();
                if ui.checkbox(&mut continuous, egui::RichText::new(lang.t("Continuous RT", "Непрерывный RT")).size(11.5)).changed() {
                    apply_rt_patch(&mut dump.rt, &ids, |k| { if continuous { k.flags |= RT_FLAG_CONTINUOUS } else { k.flags &= !RT_FLAG_CONTINUOUS } }, limits);
                    *rt_dirty = true;
                }
                let mut bottom_opt = cur.bottom_opt();
                if ui.checkbox(&mut bottom_opt, egui::RichText::new(lang.t("Bottom damp", "Сглаживание дна")).size(11.5)).changed() {
                    apply_rt_patch(&mut dump.rt, &ids, |k| { if bottom_opt { k.flags |= RT_FLAG_BOTTOM_OPT } else { k.flags &= !RT_FLAG_BOTTOM_OPT } }, limits);
                    *rt_dirty = true;
                }
                let mut rampage = cur.rampage();
                if ui.checkbox(&mut rampage, egui::RichText::new("Rampage").size(11.5)).changed() {
                    apply_rt_patch(&mut dump.rt, &ids, |k| { if rampage { k.flags |= RT_FLAG_RAMPAGE } else { k.flags &= !RT_FLAG_RAMPAGE } }, limits);
                    *rt_dirty = true;
                }
                let mut sw = cur.switch_type;
                ui.label(egui::RichText::new(lang.t("SW:", "Свитч:")).size(11.5).color(p.text_muted));
                if ui.add(egui::DragValue::new(&mut sw).range(0..=15)).changed() {
                    apply_rt_patch(&mut dump.rt, &ids, |k| k.switch_type = sw, limits);
                    *rt_dirty = true;
                }
            });
        });

        // Right: Live Travel Monitor
        section_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Live travel monitor", "Монитор хода"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let streaming = stream_mode == StreamMode::Simulation;
                    let lbl = if streaming {
                        lang.t("Stop", "Стоп")
                    } else {
                        lang.t("Start test", "Тест хода")
                    };
                    if primary_button(ui, p, lbl, streaming).clicked() {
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
                    "Streams the active key via 0x66/0x67 without pausing typing.",
                    "Читает ход последней нажатой клавиши (0x66/0x67), печать не блокируется.",
                ))
                .size(11.5)
                .color(p.text_muted),
            );
            ui.add_space(10.0);

            let live_sample = sensors.get(&primary_id).copied();
            let travel_mm = live_sample.map(|s| s.travel_mm()).unwrap_or(0.0);
            let max_mm = limits.travel as f32 / 100.0;

            let (viz_rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 218.0),
                Sense::hover(),
            );
            draw_switch_gauge(ui, p, lang, viz_rect, layout::key_label(primary_id), &cur, travel_mm, max_mm, live_sample);

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let st_col = if live_sample.is_some() { p.green } else { p.text_muted };
                status_dot(ui, st_col, 6.0);
                ui.label(
                    egui::RichText::new(format!(
                        "{}   {:.2} / {:.1} mm   ADC {}",
                        layout::key_label(primary_id),
                        travel_mm,
                        max_mm,
                        live_sample.map(|s| s.live_adc.to_string()).unwrap_or_else(|| "—".into())
                    ))
                    .font(FontId::monospace(11.5))
                    .color(p.text_secondary),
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

#[allow(clippy::too_many_arguments)]
fn draw_switch_gauge(
    ui: &egui::Ui,
    p: &Palette,
    lang: Lang,
    rect: Rect,
    key_label: &str,
    rt: &KeyRt,
    travel_mm: f32,
    max_mm: f32,
    sample: Option<SensorSample>,
) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(8), p.plate);
    painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, p.hairline), StrokeKind::Inside);

    let shaft = Rect::from_min_max(
        Pos2::new(rect.left() + 50.0, rect.top() + 24.0),
        Pos2::new(rect.left() + 116.0, rect.bottom() - 24.0),
    );
    painter.rect_filled(shaft, CornerRadius::same(6), p.surface);
    painter.rect_stroke(shaft, CornerRadius::same(6), Stroke::new(1.0_f32, p.hairline), StrokeKind::Inside);

    for step in 0..=4 {
        let mm = max_mm * (step as f32 / 4.0);
        let y = shaft.top() + shaft.height() * (step as f32 / 4.0);
        painter.line_segment(
            [Pos2::new(shaft.left() - 6.0, y), Pos2::new(shaft.left(), y)],
            Stroke::new(1.0_f32, p.hairline),
        );
        painter.text(
            Pos2::new(shaft.left() - 10.0, y),
            Align2::RIGHT_CENTER,
            format!("{mm:.1}"),
            FontId::monospace(10.0),
            p.text_muted,
        );
    }

    let frac = (travel_mm / max_mm.max(0.01)).clamp(0.0, 1.0);
    let plunger_y = shaft.top() + shaft.height() * frac;
    let fill_rect = Rect::from_min_max(shaft.min, Pos2::new(shaft.right(), plunger_y));
    painter.rect_filled(
        fill_rect,
        CornerRadius::same(5),
        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 145),
    );
    painter.line_segment(
        [Pos2::new(shaft.left() - 4.0, plunger_y), Pos2::new(shaft.right() + 4.0, plunger_y)],
        Stroke::new(2.0_f32, Color32::WHITE),
    );

    let act_frac = (rt.actuation as f32 / 100.0 / max_mm.max(0.01)).clamp(0.0, 1.0);
    let act_y = shaft.top() + shaft.height() * act_frac;
    painter.line_segment(
        [Pos2::new(shaft.left() - 2.0, act_y), Pos2::new(shaft.right() + 24.0, act_y)],
        Stroke::new(1.5_f32, p.amber),
    );
    painter.text(
        Pos2::new(shaft.right() + 28.0, act_y),
        Align2::LEFT_CENTER,
        format!("{:.2} mm", rt.actuation as f32 / 100.0),
        FontId::monospace(10.5),
        p.amber,
    );

    if rt.rt_enabled() {
        let press_h = ((rt.press as f32 / 100.0) / max_mm.max(0.01)) * shaft.height();
        let rel_h = ((rt.release as f32 / 100.0) / max_mm.max(0.01)) * shaft.height();
        let band_top = (plunger_y - rel_h).max(shaft.top());
        let band_bot = (plunger_y + press_h).min(shaft.bottom());
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(shaft.right() + 7.0, band_top), Pos2::new(shaft.right() + 13.0, band_bot)),
            CornerRadius::same(2),
            p.green,
        );
    }

    let ix = shaft.right() + 115.0;
    if ix < rect.right() - 40.0 {
        painter.text(
            Pos2::new(ix, rect.top() + 46.0),
            Align2::LEFT_CENTER,
            key_label,
            semibold_font(22.0),
            p.text,
        );
        let status = match sample {
            Some(s) if s.calibrated => (lang.t("Calibrated", "Откалибрована"), p.green),
            Some(_) => (lang.t("Uncalibrated", "Не откалибр."), p.amber),
            None => (lang.t("Idle", "Ожидание"), p.text_muted),
        };
        painter.text(
            Pos2::new(ix, rect.top() + 72.0),
            Align2::LEFT_CENTER,
            status.0,
            FontId::proportional(11.5),
            status.1,
        );
        painter.text(
            Pos2::new(ix, rect.top() + 106.0),
            Align2::LEFT_CENTER,
            format!("RT ↓  {:.2} mm", rt.press as f32 / 100.0),
            FontId::monospace(12.0),
            p.text_secondary,
        );
        painter.text(
            Pos2::new(ix, rect.top() + 128.0),
            Align2::LEFT_CENTER,
            format!("RT ↑  {:.2} mm", rt.release as f32 / 100.0),
            FontId::monospace(12.0),
            p.text_secondary,
        );
        if let Some(s) = sample {
            painter.text(
                Pos2::new(ix, rect.top() + 162.0),
                Align2::LEFT_CENTER,
                format!("Rest {}  Bot {}", s.rest_adc, s.bottom_adc),
                FontId::monospace(10.5),
                p.text_muted,
            );
            painter.text(
                Pos2::new(ix, rect.top() + 180.0),
                Align2::LEFT_CENTER,
                format!("Live {}  Drift {:+}", s.live_adc, s.drift_counts()),
                FontId::monospace(10.5),
                p.text_muted,
            );
        }
    }
}
