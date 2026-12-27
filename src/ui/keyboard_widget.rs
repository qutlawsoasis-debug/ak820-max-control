//! Matte anodized-aluminum 82-key ANSI AK820 MAX HE keyboard widget.

use std::collections::{BTreeSet, HashMap};

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::device::catalog::RtLimits;
use crate::device::layout::{self, BOARD_HEIGHT_U, BOARD_WIDTH_U};
use crate::device::protocol::{
    decode_binding, decode_key_color, decode_led, decode_rt, Binding, RegionDump, SensorSample,
    CUSTOM_EFFECT_ID,
};
use crate::i18n::Lang;
use crate::theme::{semibold_font, Palette};
use crate::ui::widgets::chip;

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
    pub paint_dragged: Vec<u8>,
}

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
    let mut output = BoardOutput { paint_dragged: Vec::new() };

    if show_group_bar && !matches!(mode, BoardMode::Lighting { paint_mode: true }) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let groups: &[(&str, &[u8])] = &[
                (lang.t("All", "Все"), &[]),
                ("WASD", layout::WASD_IDS),
                (lang.t("Arrows", "Стрелки"), layout::ARROW_IDS),
                ("F1–F12", layout::FROW_IDS),
                ("1–0", layout::NUMBER_IDS),
                (lang.t("Alphas", "Буквы"), layout::ALPHA_IDS),
                (lang.t("Mods", "Модиф."), layout::MOD_IDS),
                (lang.t("Nav", "Навиг."), layout::NAV_IDS),
            ];
            for &(label, ids) in groups {
                let is_group_active = if ids.is_empty() {
                    selected.len() == layout::KEYS.len()
                } else {
                    selected.len() == ids.len() && ids.iter().all(|id| selected.contains(id))
                };
                if chip(ui, p, label, is_group_active).clicked() {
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
            if !selected.is_empty() && chip(ui, p, lang.t("Clear", "Снять"), false).clicked() {
                selected.clear();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let count_txt = if selected.is_empty() {
                    lang.t("No selection (edits all)", "Нет выбора (все клавиши)").to_string()
                } else if selected.len() == 1 {
                    let id = *selected.iter().next().unwrap();
                    format!("{} · id {id}", layout::key_label(id))
                } else {
                    format!("{} {}", selected.len(), lang.t("selected", "выбрано"))
                };
                ui.label(egui::RichText::new(count_txt).size(11.5).color(p.text_muted));
            });
        });
        ui.add_space(6.0);
    }

    let avail_w = ui.available_width().max(520.0);
    let pad = 11.0;
    let unit = ((avail_w - pad * 2.0) / BOARD_WIDTH_U).clamp(28.0, 46.5);
    let total_w = unit * BOARD_WIDTH_U + pad * 2.0;
    let total_h = unit * BOARD_HEIGHT_U + pad * 2.0;

    let (outer_rect, board_resp) = ui.allocate_exact_size(
        Vec2::new(total_w, total_h),
        Sense::click_and_drag(),
    );
    let painter = ui.painter_at(outer_rect);

    // Anodized aluminum housing — clean, flat, minimal.
    painter.rect_filled(outer_rect, CornerRadius::same(10), p.chassis);
    painter.rect_stroke(
        outer_rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, p.hairline),
        StrokeKind::Inside,
    );
    let plate = outer_rect.shrink(pad * 0.55);
    painter.rect_filled(plate, CornerRadius::same(6), p.plate);

    let origin = Pos2::new(outer_rect.left() + pad, outer_rect.top() + pad);
    let led = decode_led(&dump.led);
    let pointer_pos = ui.input(|i| i.pointer.interact_pos());
    let primary_down = ui.input(|i| i.pointer.primary_down());
    let modifiers = ui.input(|i| i.modifiers);

    let gap = (unit * 0.08).max(2.5);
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

    // Drag-lasso selection when not painting RGB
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

        if is_paint {
            if is_hovered && primary_down {
                output.paint_dragged.push(k.id);
            }
        } else if is_hovered && board_resp.clicked() {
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

        let mut face = p.key_face;
        let mut skirt = p.key_skirt;
        let mut border = p.key_border;
        let mut legend_col = p.text;
        let mut metric_text: Option<String> = None;
        let mut metric_col = p.text_muted;
        let mut indicator_bar: Option<Color32> = None;

        match mode {
            BoardMode::Performance => {
                let rt = decode_rt(&dump.rt, k.id, limits);
                if rt.rt_enabled() {
                    indicator_bar = Some(p.accent);
                }
                let act_mm = rt.actuation as f32 / 100.0;
                metric_text = Some(format!("{act_mm:.2}"));
                // Subtle heat tint based on how shallow the actuation is
                let sensitivity_t = (1.0 - (act_mm / (limits.travel as f32 / 100.0).max(1.0))).clamp(0.0, 1.0);
                if rt.rt_enabled() && sensitivity_t > 0.7 {
                    face = lerp_color(p.key_face, p.accent, 0.14);
                }
                if let Some(s) = sample {
                    let frac = (s.travel as f32 / limits.travel.max(1) as f32).clamp(0.0, 1.0);
                    if frac > 0.02 {
                        face = lerp_color(p.key_face, p.accent, 0.20 + frac * 0.55);
                        skirt = lerp_color(p.key_skirt, p.accent, 0.20 + frac * 0.55);
                        if frac > 0.55 {
                            legend_col = Color32::WHITE;
                            metric_col = Color32::from_white_alpha(220);
                        }
                    }
                }
            }
            BoardMode::KeymapBase | BoardMode::KeymapFn => {
                let buf = if matches!(mode, BoardMode::KeymapBase) { &dump.keys } else { &dump.fn_layer };
                let b = decode_binding(buf, k.id);
                if !matches!(b, Binding::Default) {
                    let tag_col = binding_accent(p, &b);
                    indicator_bar = Some(tag_col);
                    face = lerp_color(p.key_face, tag_col, 0.16);
                    border = lerp_color(p.key_border, tag_col, 0.55);
                    metric_text = b.short_label();
                    metric_col = tag_col;
                }
            }
            BoardMode::Advanced => {
                let b = decode_binding(&dump.keys, k.id);
                if b.is_advanced() {
                    let tag_col = binding_accent(p, &b);
                    indicator_bar = Some(tag_col);
                    face = lerp_color(p.key_face, tag_col, 0.20);
                    border = lerp_color(p.key_border, tag_col, 0.65);
                    metric_text = b.badge_tag().map(str::to_string);
                    metric_col = tag_col;
                }
            }
            BoardMode::Lighting { .. } => {
                let rgb = sample_rgb_preview(&led, &dump.colors, k, time);
                let lum = rgb[0] as u16 + rgb[1] as u16 + rgb[2] as u16;
                let glow = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                if lum > 25 {
                    painter.rect_filled(
                        rect.expand(1.5),
                        CornerRadius::same(6),
                        Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], ((lum as f32 / 765.0) * 65.0) as u8),
                    );
                }
                face = lerp_color(p.key_face, glow, 0.58);
                skirt = lerp_color(p.key_skirt, glow, 0.42);
                border = lerp_color(p.key_border, glow, 0.72);
                if lum > 460 {
                    legend_col = Color32::from_rgb(18, 18, 22);
                }
            }
            BoardMode::Calibration => {
                if let Some(s) = sample {
                    let drift = s.drift_counts().abs();
                    let col = if !s.calibrated {
                        p.amber
                    } else if s.travel == 0 && drift > 12 {
                        p.red
                    } else {
                        p.green
                    };
                    let frac = (s.travel as f32 / limits.travel.max(1) as f32).clamp(0.0, 1.0);
                    face = lerp_color(p.key_face, col, 0.14 + frac * 0.45);
                    skirt = lerp_color(p.key_skirt, col, 0.14 + frac * 0.45);
                    border = lerp_color(p.key_border, col, 0.65);
                    indicator_bar = Some(col);
                    metric_text = Some(if s.travel > 0 {
                        format!("{:.2}", s.travel_mm())
                    } else {
                        s.live_adc.to_string()
                    });
                    metric_col = if s.calibrated { p.text_secondary } else { p.amber };
                } else {
                    metric_text = Some("—".into());
                }
            }
        }

        // Physical keycap geometry: skirt + face + clean bevel
        painter.rect_filled(rect, CornerRadius::same(5), skirt);
        let top_cap = Rect::from_min_max(
            rect.min + Vec2::new(1.5, 1.0),
            rect.max - Vec2::new(1.5, (unit * 0.11).max(3.0)),
        );
        painter.rect_filled(top_cap, CornerRadius::same(4), face);

        let (stroke_w, stroke_col) = if is_selected {
            (1.75_f32, p.accent)
        } else if is_hovered {
            (1.25_f32, lerp_color(border, p.text, 0.35))
        } else {
            (1.0_f32, border)
        };
        painter.rect_stroke(rect, CornerRadius::same(5), Stroke::new(stroke_w, stroke_col), StrokeKind::Inside);

        // Subtle 2px status indicator bar near bottom edge (replaces ugly repeated badges!)
        if let Some(bar_col) = indicator_bar {
            let bw = (top_cap.width() * 0.42).min(24.0);
            let bar = Rect::from_center_size(
                Pos2::new(top_cap.center().x, rect.bottom() - 2.0),
                Vec2::new(bw, 2.0),
            );
            painter.rect_filled(bar, CornerRadius::same(1), bar_col);
        }

        // Live travel progress fill overlay
        if let Some(s) = sample {
            if matches!(mode, BoardMode::Performance | BoardMode::Calibration) {
                let frac = (s.travel as f32 / limits.travel.max(1) as f32).clamp(0.0, 1.0);
                if frac > 0.015 {
                    let fill_h = top_cap.height() * frac;
                    let fill_r = Rect::from_min_max(
                        Pos2::new(top_cap.left(), top_cap.bottom() - fill_h),
                        top_cap.max,
                    );
                    painter.rect_filled(
                        fill_r,
                        CornerRadius::same(3),
                        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 75),
                    );
                }
            }
        }

        // Primary keycap legend
        let font_sz = if k.label.len() >= 4 {
            (unit * 0.215).max(8.5)
        } else {
            (unit * 0.275).max(10.0)
        };
        let label_y = if metric_text.is_some() {
            top_cap.center().y - unit * 0.11
        } else {
            top_cap.center().y
        };
        painter.text(
            Pos2::new(top_cap.center().x, label_y),
            Align2::CENTER_CENTER,
            k.label,
            semibold_font(font_sz),
            legend_col,
        );

        // Clean muted secondary metric
        if let Some(m) = metric_text {
            let clipped: String = m.chars().take(6).collect();
            painter.text(
                Pos2::new(top_cap.center().x, top_cap.bottom() - unit * 0.145),
                Align2::CENTER_CENTER,
                clipped,
                FontId::monospace((unit * 0.165).max(7.2)),
                metric_col,
            );
        }
    }

    if let Some(lr) = lasso_rect {
        painter.rect_filled(lr, CornerRadius::same(3), p.accent_soft);
        painter.rect_stroke(lr, CornerRadius::same(3), Stroke::new(1.0_f32, p.accent), StrokeKind::Inside);
    }

    output
}

fn binding_accent(p: &Palette, b: &Binding) -> Color32 {
    match b {
        Binding::Socd { .. } => Color32::from_rgb(245, 158, 11),
        Binding::Rs { .. } => Color32::from_rgb(236, 72, 153),
        Binding::Dks { .. } => Color32::from_rgb(167, 139, 250),
        Binding::ModTap { .. } => p.green,
        Binding::Toggle { .. } => p.amber,
        Binding::Macro { .. } => Color32::from_rgb(248, 113, 113),
        _ => p.accent,
    }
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
    let spd = 0.45 + (led.speed.clamp(1, 5) as f32) * 0.4;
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
            let w = (t * 1.4).sin() * 0.5 + 0.5;
            if led.rainbow {
                let c = hsv_to_rgb(t * 0.12, 0.85, w);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * w, base[1] * w, base[2] * w]
            }
        }
        0x08 | 0x06 => {
            let c = hsv_to_rgb(t * 0.25 + if led.effect == 0x06 { nx * 0.3 + ny * 0.2 } else { 0.0 }, 0.82, 1.0);
            [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
        }
        0x0B | 0x10 => {
            let hue = nx * 0.85 - dir * t * 0.32 + ny * 0.12;
            if led.rainbow {
                let c = hsv_to_rgb(hue, 0.78, 1.0);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                let w = ((nx * 6.0 - dir * t * 2.2).sin() * 0.5 + 0.5).powf(1.5);
                [base[0] * (0.2 + 0.8 * w), base[1] * (0.2 + 0.8 * w), base[2] * (0.2 + 0.8 * w)]
            }
        }
        0x04 | 0x05 => {
            let seed = (k.id as f32 * 12.9898).sin() * 43_758.545;
            let phase = (seed.fract().abs() + t * if led.effect == 0x05 { 0.6 } else { 0.9 }).fract();
            let w = if led.effect == 0x05 {
                let drop = ((ny - t * 0.55 - seed.fract().abs()).rem_euclid(1.0) - 0.15).abs();
                (1.0 - drop * 6.0).clamp(0.0, 1.0)
            } else {
                (phase * std::f32::consts::PI).sin().powf(6.0)
            };
            if led.rainbow {
                let c = hsv_to_rgb(seed.fract(), 0.75, w);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * w, base[1] * w, base[2] * w]
            }
        }
        0x09 | 0x0C | 0x11 | 0x13 => {
            let dist = ((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt() * 2.0;
            let w = if led.effect == 0x13 {
                let pos = (t * 0.55).sin() * 0.45 + 0.5;
                (1.0 - (nx - pos).abs() * 4.0).clamp(0.0, 1.0)
            } else {
                ((dist * 5.0 - t * 2.4).sin() * 0.5 + 0.5).powf(1.6)
            };
            if led.rainbow {
                let c = hsv_to_rgb(dist * 0.55 - t * 0.25, 0.78, 0.25 + 0.75 * w);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * w, base[1] * w, base[2] * w]
            }
        }
        0x0A | 0x12 => {
            let w = ((nx * 8.0 + ny * 4.0 - dir * t * 2.6).sin() * 0.5 + 0.5).powf(3.0);
            if led.rainbow {
                let c = hsv_to_rgb(nx * 0.5 + ny * 0.5 - t * 0.2, 0.78, 0.2 + 0.8 * w);
                [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
            } else {
                [base[0] * w, base[1] * w, base[2] * w]
            }
        }
        _ => {
            let dist = ((nx - 0.28).powi(2) + (ny - 0.55).powi(2)).sqrt() * 2.5;
            let ring = (1.0 - ((dist - (t * 0.9).rem_euclid(2.2)).abs() * 3.0)).clamp(0.0, 1.0);
            if led.rainbow {
                let c = hsv_to_rgb(dist * 0.4 + t * 0.2, 0.78, ring);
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
