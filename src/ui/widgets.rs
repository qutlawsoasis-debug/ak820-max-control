//! Precision hardware-style custom controls: filled sliders, step buttons, status dots, and clean buttons.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::theme::{semibold_font, Palette};

pub fn status_dot(ui: &mut egui::Ui, color: Color32, diameter: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    ui.painter().circle_filled(rect.center(), diameter * 0.5, color);
}

pub fn heading(ui: &mut egui::Ui, p: &Palette, text: &str) {
    ui.label(egui::RichText::new(text).font(semibold_font(13.5)).color(p.text));
}

pub fn divider(ui: &mut egui::Ui, p: &Palette) {
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.hairline);
    ui.add_space(4.0);
}

pub fn primary_button(ui: &mut egui::Ui, p: &Palette, label: &str, active: bool) -> egui::Response {
    let (fill, fg, stroke) = if active {
        (p.accent, p.accent_text, Stroke::NONE)
    } else {
        (p.surface_raised, p.text_secondary, Stroke::new(1.0_f32, p.hairline))
    };
    let btn = egui::Button::new(egui::RichText::new(label).font(semibold_font(12.0)).color(fg))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 28.0));
    ui.add(btn)
}

pub fn chip(ui: &mut egui::Ui, p: &Palette, label: &str, active: bool) -> egui::Response {
    let (fill, fg, stroke) = if active {
        (p.accent_soft, p.accent, Stroke::new(1.0_f32, p.accent))
    } else {
        (Color32::TRANSPARENT, p.text_secondary, Stroke::new(1.0_f32, p.hairline))
    };
    let btn = egui::Button::new(egui::RichText::new(label).size(11.5).color(fg))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(5))
        .min_size(Vec2::new(0.0, 23.0));
    ui.add(btn)
}

/// Tactile filled precision slider with crisp track fill, thumb, and optional − / + fine steps.
pub fn filled_slider(
    ui: &mut egui::Ui,
    p: &Palette,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    track_color: Color32,
    enabled: bool,
) -> bool {
    let mut changed = false;
    let lo = *range.start();
    let hi = *range.end();
    let span = (hi - lo).max(0.0001);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let btn_minus = ui.add_enabled(
            enabled,
            egui::Button::new(egui::RichText::new("−").size(12.0).color(p.text_secondary))
                .fill(p.surface_raised)
                .stroke(Stroke::new(1.0_f32, p.hairline))
                .min_size(Vec2::new(22.0, 22.0)),
        );
        if btn_minus.clicked() {
            *value = (*value - step).clamp(lo, hi);
            changed = true;
        }

        let track_w = (ui.available_width() - 28.0).max(80.0);
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(track_w, 22.0),
            if enabled { Sense::click_and_drag() } else { Sense::hover() },
        );

        if enabled && (resp.dragged() || resp.clicked()) {
            if let Some(pos) = resp.interact_pointer_pos() {
                let pad = 8.0;
                let t = ((pos.x - (rect.left() + pad)) / (rect.width() - pad * 2.0).max(1.0)).clamp(0.0, 1.0);
                let raw = lo + t * span;
                let snapped = ((raw / step).round() * step).clamp(lo, hi);
                if (snapped - *value).abs() > 0.0001 {
                    *value = snapped;
                    changed = true;
                }
            }
        }

        let painter = ui.painter();
        let pad = 8.0;
        let cy = rect.center().y;
        let rail = Rect::from_min_max(
            Pos2::new(rect.left() + pad, cy - 2.5),
            Pos2::new(rect.right() - pad, cy + 2.5),
        );
        painter.rect_filled(rail, CornerRadius::same(3), p.surface_raised);
        painter.rect_stroke(rail, CornerRadius::same(3), Stroke::new(0.5_f32, p.hairline), StrokeKind::Inside);

        let frac = ((*value - lo) / span).clamp(0.0, 1.0);
        let thumb_x = rail.left() + rail.width() * frac;
        let fill_rect = Rect::from_min_max(rail.min, Pos2::new(thumb_x, rail.max.y));
        let active_col = if enabled { track_color } else { p.text_muted };
        painter.rect_filled(fill_rect, CornerRadius::same(3), active_col);

        let thumb_r = if enabled && (resp.hovered() || resp.dragged()) { 7.5 } else { 6.5 };
        painter.circle_filled(Pos2::new(thumb_x, cy + 0.8), thumb_r, Color32::from_black_alpha(70));
        painter.circle_filled(
            Pos2::new(thumb_x, cy),
            thumb_r,
            if enabled { Color32::WHITE } else { p.text_muted },
        );
        if enabled {
            painter.circle_stroke(Pos2::new(thumb_x, cy), thumb_r, Stroke::new(1.5_f32, active_col));
        }

        let btn_plus = ui.add_enabled(
            enabled,
            egui::Button::new(egui::RichText::new("+").size(12.0).color(p.text_secondary))
                .fill(p.surface_raised)
                .stroke(Stroke::new(1.0_f32, p.hairline))
                .min_size(Vec2::new(22.0, 22.0)),
        );
        if btn_plus.clicked() {
            *value = (*value + step).clamp(lo, hi);
            changed = true;
        }
    });

    changed
}

/// Clean iOS/Linear-style toggle switch.
pub fn toggle_switch(ui: &mut egui::Ui, p: &Palette, on: &mut bool, label: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let desired = Vec2::new(32.0, 18.0);
        let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
        if resp.clicked() {
            *on = !*on;
            changed = true;
        }
        let t = ui.ctx().animate_bool_responsive(resp.id, *on);
        let bg = if *on { p.accent } else { p.surface_raised };
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(9), bg);
        if !*on {
            painter.rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0_f32, p.hairline), StrokeKind::Inside);
        }
        let kx = egui::lerp((rect.left() + 9.0)..=(rect.right() - 9.0), t);
        painter.circle_filled(Pos2::new(kx, rect.center().y), 6.5, Color32::WHITE);

        let lbl_resp = ui.add(egui::Label::new(egui::RichText::new(label).size(12.5).color(p.text)).sense(Sense::click()));
        if lbl_resp.clicked() {
            *on = !*on;
            changed = true;
        }
    });
    changed
}
