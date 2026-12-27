//! Custom-painted interactive 82-key ANSI AK820 MAX HE keyboard widget.

use std::collections::{BTreeSet, HashMap};

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::device::catalog::RtLimits;
use crate::device::layout::{self, BOARD_HEIGHT_U, BOARD_WIDTH_U};
use crate::device::protocol::{
    decode_binding, decode_key_color, decode_led, decode_rt, Binding, RegionDump, SensorSample,
    CUSTOM_EFFECT_ID,
};
use crate::i18n::Lang;
use crate::theme::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardMode {
    Performance,
    KeymapBase,
    KeymapFn,
    Advanced,
    Lighting { paint_mode: bool },
    Calibration,
}

pub struct BoardOutput {
    pub clicked: Option<u8>,
    pub paint_dragged: Vec<u8>,
}

/// Renders the interactive 82-key board with live overlay data, multi-select, and RGB preview.
#[allow(clippy::too_many_arguments)]
pub fn show_keyboard(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    dump: &RegionDump,
    limits: RtLimits,
    selected: &mut BTreeSet<u8>,
    sensors: &HashMap<u8, SensorSample>,
    mode: BoardMode,
    time: f64,
    show_group_bar: bool,
) -> BoardOutput {
    let mut output = BoardOutput { clicked: None, paint_dragged: Vec::new() };

    if show_group_bar && !matches!(mode, BoardMode::Lighting { paint_mode: true }) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(5.0, 4.0);
            ui.label(
                egui::RichText::new(lang.t("Select:", "Выбор:"))
                    .size(11.5)
                    .color(p.text_muted),
            );
            let groups: &[(&str, &[u8])] = &[
                (lang.t("All", "Все"), &[]),
                ("WASD", layout::WASD_IDS),
                (lang.t("Arrows", "Стрелки"), layout::ARROW_IDS),
                ("F-Row", layout::FROW_IDS),
                ("1–0", layout::NUMBER_IDS),
                (lang.t("Alphas", "Буквы"), layout::ALPHA_IDS),
                (lang.t("Mods", "Модиф."), layout::MOD_IDS),
                (lang.t("Nav", "Навиг."), layout::NAV_IDS),
            ];
            for &(label, ids) in groups {
                if ui.small_button(label).clicked() {
                    selected.clear();
                    if ids.is_empty() {
                        for id in layout::all_ids() {
                            selected.insert(id);
                        }
                    } else {
                        for &id in ids {
                            selected.insert(id);
                        }
                    }
                }
            }
            if ui.small_button(lang.t("None", "Сброс")).clicked() {
                selected.clear();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {}",
                        lang.t("Selected", "Выбрано"),
                        selected.len()
                    ))
                    .size(11.5)
                    .color(p.accent),
                );
            });
        });
        ui.add_space(4.0);
    }

    let avail_w = ui.available_width().max(520.0);
    let pad = 12.0;
    let unit = ((avail_w - pad * 2.0) / BOARD_WIDTH_U).clamp(28.0, 49.0);
    let total_w = unit * BOARD_WIDTH_U + pad * 2.0;
    let total_h = unit * BOARD_HEIGHT_U + pad * 2.0;

    let (outer_rect, board_resp) = ui.allocate_exact_size(
        Vec2::new(total_w, total_h),
        Sense::click_and_drag(),
    );
    let painter = ui.painter_at(outer_rect);

    // Subtle chassis drop shadow & sculpted frame
    let shadow_rect = outer_rect.translate(Vec2::new(0.0, 3.0));
    painter.rect_filled(shadow_rect, CornerRadius::same(16), Color32::from_black_alpha(60));
    painter.rect_filled(outer_rect, CornerRadius::same(14), p.board_case);
    painter.rect_stroke(
        outer_rect,
        CornerRadius::same(14),
        Stroke::new(1.5_f32, p.border),
        StrokeKind::Inside,
    );

    let inner = outer_rect.shrink(pad * 0.55);
    painter.rect_filled(inner, CornerRadius::same(10), p.board_inner);
    painter.rect_stroke(
        inner,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, Color32::from_black_alpha(70)),
        StrokeKind::Inside,
    );

    let origin = Pos2::new(outer_rect.left() + pad, outer_rect.top() + pad);
    let led = decode_led(&dump.led);
    let pointer_pos = ui.input(|i| i.pointer.interact_pos());
    let primary_down = ui.input(|i| i.pointer.primary_down());
    let modifiers = ui.input(|i| i.modifiers);

    // Compute per-key rects
    let gap = (unit * 0.075).max(2.0);
    let key_rects: Vec<(u8, Rect)> = layout::KEYS
        .iter()
        .map(|k| {
            let r = Rect::from_min_size(
                Pos2::new(origin.x + k.x * unit + gap * 0.5, origin.y + k.y * unit + gap * 0.5),
                Vec2::new(k.w * unit - gap, k.h * unit - gap),
            );
            (k.id, r)
        })
        .collect();

    // Small tasteful logo indicator in the gap between F12 and Del
    let badge_rect = Rect::from_min_size(
        Pos2::new(origin.x + 13.78 * unit, origin.y + 0.18 * unit),
        Vec2::new(0.68 * unit, 0.64 * unit),
    );
    painter.rect_filled(badge_rect, CornerRadius::same(5), Color32::from_rgb(20, 26, 38));
    painter.rect_stroke(badge_rect, CornerRadius::same(5), Stroke::new(1.0_f32, p.accent_dim), StrokeKind::Inside);
    painter.text(
        badge_rect.center(),
        Align2::CENTER_CENTER,
        "HE",
        FontId::proportional((unit * 0.23).max(8.0)),
        p.accent,
    );

    // Handle drag lasso (when not painting RGB)
    let is_paint = matches!(mode, BoardMode::Lighting { paint_mode: true });
    let mut lasso_rect: Option<Rect> = None;
    if !is_paint && board_resp.dragged() {
        if let (Some(start), Some(cur)) = (ui.input(|i| i.pointer.press_origin()), pointer_pos) {
            if outer_rect.contains(start) && start.distance(cur) > 6.0 {
                lasso_rect = Some(Rect::from_two_pos(start, cur));
            }
        }
    }
    if !is_paint && board_resp.drag_stopped() {
        if let (Some(start), Some(end)) = (ui.input(|i| i.pointer.press_origin()), pointer_pos) {
            if outer_rect.contains(start) && start.distance(end) > 6.0 {
                let rect = Rect::from_two_pos(start, end);
                if !modifiers.ctrl && !modifiers.shift && !modifiers.command {
                    selected.clear();
                }
                for &(id, kr) in &key_rects {
                    if rect.intersects(kr) {
                        selected.insert(id);
                    }
                }
            }
        }
    }

    for (idx, k) in layout::KEYS.iter().enumerate() {
        let rect = key_rects[idx].1;
        let is_selected = selected.contains(&k.id);
        let is_hovered = pointer_pos.map(|pt| rect.contains(pt)).unwrap_or(false);
        let sample = sensors.get(&k.id).copied();

        // Hit handling
        if is_paint {
            if is_hovered && primary_down {
                output.paint_dragged.push(k.id);
            }
        } else if is_hovered && board_resp.clicked() {
            output.clicked = Some(k.id);
            if modifiers.ctrl || modifiers.command {
                if is_selected {
                    selected.remove(&k.id);
                } else {
                    selected.insert(k.id);
                }
            } else if modifiers.shift {
                selected.insert(k.id);
            } else {
                selected.clear();
                selected.insert(k.id);
            }
        }

        // Visual base color + border + RGB glow
        let mut fill = p.keycap_top;
        let mut inner_bottom = p.keycap_bottom;
        let mut border = p.keycap_border;
        let mut border_w = 1.0_f32;
        let mut legend_color = p.text;
        let mut badge_text: Option<String> = None;
        let mut badge_color = p.accent;
        let mut sub_metric: Option<String> = None;

        match mode {
            BoardMode::Performance => {
                let rt = decode_rt(&dump.rt, k.id, limits);
                if rt.rt_enabled() {
                    border = Color32::from_rgb(38, 175, 205);
                    badge_text = Some("RT".into());
                    badge_color = p.accent;
                }
                sub_metric = Some(format!("{:.2}", rt.actuation as f32 / 100.0));
                if let Some(s) = sample {
                    let frac = (s.travel as f32 / limits.travel.max(1) as f32).clamp(0.0, 1.0);
                    if frac > 0.02 {
                        fill = lerp_color(p.keycap_top, p.accent, frac * 0.55);
                        inner_bottom = lerp_color(p.keycap_bottom, p.accent, frac * 0.72);
                        if frac > 0.55 {
                            legend_color = p.accent_text;
                        }
                    }
                }
            }
            BoardMode::KeymapBase | BoardMode::KeymapFn => {
                let buf = if matches!(mode, BoardMode::KeymapBase) {
                    &dump.keys
                } else {
                    &dump.fn_layer
                };
                let b = decode_binding(buf, k.id);
                if !matches!(b, Binding::Default) {
                    border = match b {
                        Binding::Socd { .. } => Color32::from_rgb(255, 145, 56),
                        Binding::Rs { .. } => Color32::from_rgb(255, 92, 168),
                        Binding::Dks { .. } => Color32::from_rgb(168, 118, 255),
                        Binding::ModTap { .. } => Color32::from_rgb(56, 214, 138),
                        Binding::Toggle { .. } => Color32::from_rgb(250, 196, 62),
                        Binding::Macro { .. } => Color32::from_rgb(255, 110, 92),
                        _ => p.accent,
                    };
                    fill = lerp_color(p.keycap_top, border, 0.20);
                    border_w = 1.5;
                    badge_text = b.badge_tag().map(str::to_string);
                    badge_color = border;
                    sub_metric = b.short_label();
                }
            }
            BoardMode::Advanced => {
                let b = decode_binding(&dump.keys, k.id);
                if b.is_advanced() {
                    border = match b {
                        Binding::Socd { .. } => Color32::from_rgb(255, 145, 56),
                        Binding::Rs { .. } => Color32::from_rgb(255, 92, 168),
                        Binding::Dks { .. } => Color32::from_rgb(168, 118, 255),
                        Binding::ModTap { .. } => Color32::from_rgb(56, 214, 138),
                        Binding::Toggle { .. } => Color32::from_rgb(250, 196, 62),
                        _ => p.accent,
                    };
                    fill = lerp_color(p.keycap_top, border, 0.28);
                    border_w = 1.8;
                    badge_text = b.badge_tag().map(str::to_string);
                    badge_color = border;
                    sub_metric = b.short_label();
                }
            }
            BoardMode::Lighting { .. } => {
                let rgb = sample_rgb_preview(&led, &dump.colors, k, time);
                let glow = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                // Soft underglow behind keycap
                let glow_alpha = ((((rgb[0] as u16 + rgb[1] as u16 + rgb[2] as u16) / 3) as f32 / 255.0) * 115.0) as u8;
                if glow_alpha > 4 {
                    painter.rect_filled(
                        rect.expand(2.5),
                        CornerRadius::same(8),
                        Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], glow_alpha),
                    );
                }
                border = glow;
                border_w = 1.4;
                fill = lerp_color(p.keycap_top, glow, 0.34);
                inner_bottom = lerp_color(p.keycap_bottom, glow, 0.45);
                if rgb[0] as u16 + rgb[1] as u16 + rgb[2] as u16 > 520 {
                    legend_color = Color32::from_rgb(14, 18, 26);
                }
            }
            BoardMode::Calibration => {
                if let Some(s) = sample {
                    let drift = s.drift_counts().abs();
                    let status_col = if !s.calibrated {
                        p.warning
                    } else if s.travel == 0 && drift > 12 {
                        p.danger
                    } else {
                        p.success
                    };
                    border = status_col;
                    border_w = 1.5;
                    let frac = (s.travel as f32 / limits.travel.max(1) as f32).clamp(0.0, 1.0);
                    fill = lerp_color(p.keycap_top, status_col, 0.14 + frac * 0.45);
                    inner_bottom = lerp_color(p.keycap_bottom, status_col, 0.18 + frac * 0.55);
                    sub_metric = Some(if s.travel > 0 {
                        format!("{:.2}", s.travel_mm())
                    } else {
                        format!("{}", s.live_adc)
                    });
                    if !s.calibrated {
                        badge_text = Some("!".into());
                        badge_color = p.warning;
                    }
                } else {
                    sub_metric = Some("—".into());
                }
            }
        }

        if is_selected {
            border = p.keycap_selected;
            border_w = 2.2;
            painter.rect_stroke(
                rect.expand(1.5),
                CornerRadius::same(7),
                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 105)),
                StrokeKind::Outside,
            );
        } else if is_hovered {
            border = lerp_color(border, Color32::WHITE, 0.45);
            border_w = border_w.max(1.5);
        }

        // Keycap body: bottom skirt + sculpted top cap
        painter.rect_filled(rect, CornerRadius::same(6), inner_bottom);
        let top_cap = Rect::from_min_max(
            rect.min + Vec2::new(1.5, 1.0),
            rect.max - Vec2::new(1.5, (unit * 0.11).max(3.0)),
        );
        painter.rect_filled(top_cap, CornerRadius::same(5), fill);
        painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(border_w, border), StrokeKind::Inside);

        // Live depth vertical fill bar at the bottom of the cap
        if let Some(s) = sample {
            let frac = (s.travel as f32 / limits.travel.max(1) as f32).clamp(0.0, 1.0);
            if frac > 0.01 && matches!(mode, BoardMode::Performance | BoardMode::Calibration) {
                let bar_h = 3.0;
                let bar_bg = Rect::from_min_size(
                    Pos2::new(rect.left() + 4.0, rect.bottom() - bar_h - 2.0),
                    Vec2::new(rect.width() - 8.0, bar_h),
                );
                let bar_fg = Rect::from_min_size(bar_bg.min, Vec2::new(bar_bg.width() * frac, bar_h));
                painter.rect_filled(bar_bg, CornerRadius::same(2), Color32::from_black_alpha(90));
                painter.rect_filled(bar_fg, CornerRadius::same(2), p.accent);
            }
        }

        // Primary label
        let font_sz = if k.label.len() >= 4 {
            (unit * 0.21).max(8.5)
        } else {
            (unit * 0.28).max(10.0)
        };
        let label_y = if badge_text.as_deref().map(|t| t.len() >= 3).unwrap_or(false) {
            top_cap.center().y - unit * 0.02
        } else if sub_metric.is_some() {
            top_cap.center().y - unit * 0.10
        } else {
            top_cap.center().y
        };
        painter.text(
            Pos2::new(top_cap.center().x, label_y),
            Align2::CENTER_CENTER,
            k.label,
            FontId::proportional(font_sz),
            legend_color,
        );

        // Secondary metric (actuation mm, remap label, or ADC)
        if let Some(metric) = sub_metric {
            let clipped = if metric.chars().count() > 6 {
                metric.chars().take(6).collect::<String>()
            } else {
                metric
            };
            painter.text(
                Pos2::new(top_cap.center().x, top_cap.bottom() - unit * 0.13),
                Align2::CENTER_CENTER,
                clipped,
                FontId::monospace((unit * 0.165).max(7.0)),
                if matches!(mode, BoardMode::Performance) && legend_color == p.accent_text {
                    p.accent_text
                } else {
                    p.text_muted
                },
            );
        }

        // Small corner tag (RT / SOCD / DKS / RM / !)
        if let Some(tag) = badge_text {
            painter.text(
                Pos2::new(top_cap.right() - 2.5, top_cap.top() + 1.5),
                Align2::RIGHT_TOP,
                tag,
                FontId::proportional((unit * 0.135).max(6.2)),
                badge_color,
            );
        }
    }

    // Draw drag selection lasso
    if let Some(lr) = lasso_rect {
        painter.rect_filled(lr, CornerRadius::same(4), p.accent_dim);
        painter.rect_stroke(lr, CornerRadius::same(4), Stroke::new(1.5_f32, p.accent), StrokeKind::Inside);
    }

    output
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8]
}

fn sample_rgb_preview(
    led: &crate::device::protocol::LedState,
    colors: &[u8],
    k: &layout::KeyDef,
    time: f64,
) -> [u8; 3] {
    let br = (led.brightness.clamp(1, 5) as f32) / 5.0;
    let spd = 0.45 + (led.speed.clamp(1, 5) as f32) * 0.42;
    let dir = if led.direction == 0 { 1.0 } else { -1.0 };
    let t = time as f32 * spd;
    let base = [led.r as f32 / 255.0, led.g as f32 / 255.0, led.b as f32 / 255.0];
    let nx = k.x / BOARD_WIDTH_U;
    let ny = k.y / BOARD_HEIGHT_U;

    let raw = match led.effect {
        0x00 => [0.0, 0.0, 0.0],
        0x01 => base,
        CUSTOM_EFFECT_ID | 0x14 => {
            let c = decode_key_color(colors, k.id);
            [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
        }
        0x07 => {
            // Breathing
            let w = (t * 1.4).sin() * 0.5 + 0.5;
            if led.rainbow {
                let c = hsv_to_rgb(t * 0.12, 0.9, w);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * w, base[1] * w, base[2] * w]
            }
        }
        0x08 | 0x06 => {
            // Spectrum / Bloom
            let c = hsv_to_rgb(t * 0.25 + if led.effect == 0x06 { nx * 0.3 + ny * 0.2 } else { 0.0 }, 0.9, 1.0);
            [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
        }
        0x0B | 0x10 => {
            // Wave / Endless Flow
            let hue = nx * 0.9 - dir * t * 0.35 + ny * 0.15;
            if led.rainbow {
                let c = hsv_to_rgb(hue, 0.92, 1.0);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                let w = ((nx * 6.0 - dir * t * 2.2).sin() * 0.5 + 0.5).powf(1.5);
                [base[0] * (0.2 + 0.8 * w), base[1] * (0.2 + 0.8 * w), base[2] * (0.2 + 0.8 * w)]
            }
        }
        0x04 | 0x05 => {
            // Starry sky / Snowfall
            let seed = (k.id as f32 * 12.9898).sin() * 43_758.545;
            let phase = (seed.fract().abs() + t * if led.effect == 0x05 { 0.6 } else { 0.9 }).fract();
            let w = if led.effect == 0x05 {
                let drop = ((ny - t * 0.55 - seed.fract().abs()).rem_euclid(1.0) - 0.15).abs();
                (1.0 - drop * 6.0).clamp(0.0, 1.0)
            } else {
                (phase * std::f32::consts::PI).sin().powf(6.0)
            };
            if led.rainbow {
                let c = hsv_to_rgb(seed.fract(), 0.85, w);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * w, base[1] * w, base[2] * w]
            }
        }
        0x09 | 0x0C | 0x11 | 0x13 => {
            // Symmetric / radial / pendulum
            let dist = ((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt() * 2.0;
            let w = if led.effect == 0x13 {
                let pos = (t * 0.55).sin() * 0.45 + 0.5;
                (1.0 - (nx - pos).abs() * 4.0).clamp(0.0, 1.0)
            } else {
                ((dist * 5.0 - t * 2.4).sin() * 0.5 + 0.5).powf(1.6)
            };
            if led.rainbow {
                let c = hsv_to_rgb(dist * 0.6 - t * 0.25, 0.9, 0.25 + 0.75 * w);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * w, base[1] * w, base[2] * w]
            }
        }
        0x0A | 0x12 => {
            // Crosslines / Slanted rain
            let w = (((nx * 8.0 + ny * 4.0 - dir * t * 2.6).sin()) * 0.5 + 0.5).powf(3.0);
            if led.rainbow {
                let c = hsv_to_rgb(nx * 0.5 + ny * 0.5 - t * 0.2, 0.9, 0.2 + 0.8 * w);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * w, base[1] * w, base[2] * w]
            }
        }
        _ => {
            // Reactive preview pulses gently on WASD + center
            let dist = ((nx - 0.28).powi(2) + (ny - 0.55).powi(2)).sqrt() * 2.5;
            let ring = (1.0 - ((dist - (t * 0.9).rem_euclid(2.2)).abs() * 3.0)).clamp(0.0, 1.0);
            if led.rainbow {
                let c = hsv_to_rgb(dist * 0.4 + t * 0.2, 0.9, ring);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * ring, base[1] * ring, base[2] * ring]
            }
        }
    };

    [
        (raw[0] * br * 255.0).clamp(0.0, 255.0) as u8,
        (raw[1] * br * 255.0).clamp(0.0, 255.0) as u8,
        (raw[2] * br * 255.0).clamp(0.0, 255.0) as u8,
    ]
}
