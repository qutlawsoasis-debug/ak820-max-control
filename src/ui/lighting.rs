//! RGB Lighting studio — clean matte layout with all 21 hardware effects + per-key painter.

use eframe::egui::{self, Color32, CornerRadius};

use crate::device::layout;
use crate::device::protocol::{
    decode_led, effect_def, encode_led, set_key_color, LedState, RegionDump, CUSTOM_EFFECT_ID,
    EFFECTS,
};
use crate::i18n::Lang;
use crate::theme::{section_frame, Palette};
use crate::ui::widgets::{chip, divider, filled_slider, heading, primary_button, toggle_switch};

pub struct LightingState {
    pub brush_rgb: [u8; 3],
    pub paint_mode: bool,
    pub grad_a: [u8; 3],
    pub grad_b: [u8; 3],
    pub hex_buf: String,
}

impl Default for LightingState {
    fn default() -> Self {
        Self {
            brush_rgb: [0x4F, 0x8E, 0xF7],
            paint_mode: false,
            grad_a: [0x4F, 0x8E, 0xF7],
            grad_b: [0xEC, 0x48, 0x99],
            hex_buf: "4F8EF7".into(),
        }
    }
}

pub enum LightingAction {
    None,
    ApplyLed,
    ApplyColors,
    ApplyBoth,
}

pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut LightingState,
    dump: &mut RegionDump,
    paint_dragged: &[u8],
    led_dirty: &mut bool,
    colors_dirty: &mut bool,
) -> LightingAction {
    let mut action = LightingAction::None;
    let mut led = decode_led(&dump.led);

    if state.paint_mode && !paint_dragged.is_empty() {
        for &id in paint_dragged {
            set_key_color(&mut dump.colors, id, state.brush_rgb);
        }
        *colors_dirty = true;
    }

    let def = effect_def(led.effect);

    ui.columns(2, |cols| {
        section_frame(p).show(&mut cols[0], |ui| {
            let dirty = *led_dirty || *colors_dirty;
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Hardware effects", "Аппаратные эффекты"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if dirty { lang.t("Save RGB", "Сохранить") } else { lang.t("Saved", "Сохранено") };
                    if primary_button(ui, p, lbl, dirty).clicked() {
                        action = match (*led_dirty, *colors_dirty) {
                            (true, false) => LightingAction::ApplyLed,
                            (false, true) => LightingAction::ApplyColors,
                            _ => LightingAction::ApplyBoth,
                        };
                    }
                });
            });
            ui.add_space(6.0);

            egui::Grid::new("fx_grid_v2").num_columns(3).spacing([4.0, 4.0]).show(ui, |ui| {
                for (i, fx) in EFFECTS.iter().enumerate() {
                    let active = led.effect == fx.id || (led.effect == 0x14 && fx.id == CUSTOM_EFFECT_ID);
                    let btn = egui::Button::new(
                        egui::RichText::new(lang.t(fx.name_en, fx.name_ru))
                            .size(11.0)
                            .color(if active { p.accent_text } else { p.text_secondary }),
                    )
                    .fill(if active { p.accent } else { p.surface_raised })
                    .stroke(if active { egui::Stroke::NONE } else { egui::Stroke::new(1.0_f32, p.hairline) })
                    .corner_radius(CornerRadius::same(5))
                    .min_size(egui::vec2(120.0, 21.0));
                    if ui.add(btn).clicked() {
                        led.effect = fx.id;
                        state.paint_mode = fx.id == CUSTOM_EFFECT_ID;
                        dump.led = encode_led(&dump.led, led);
                        *led_dirty = true;
                    }
                    if (i + 1) % 3 == 0 {
                        ui.end_row();
                    }
                }
            });

            divider(ui, p);

            let mut br = led.brightness as f32;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Brightness", "Яркость")).size(11.5).color(p.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{}/5", led.brightness)).font(egui::FontId::monospace(11.5)));
                });
            });
            if filled_slider(ui, p, &mut br, 1.0..=5.0, 1.0, p.accent, true) {
                led.brightness = br.round() as u8;
                dump.led = encode_led(&dump.led, led);
                *led_dirty = true;
            }

            if def.has_speed {
                let mut spd = led.speed as f32;
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(lang.t("Speed", "Скорость")).size(11.5).color(p.text_secondary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(format!("{}/5", led.speed)).font(egui::FontId::monospace(11.5)));
                    });
                });
                if filled_slider(ui, p, &mut spd, 1.0..=5.0, 1.0, p.accent, true) {
                    led.speed = spd.round() as u8;
                    dump.led = encode_led(&dump.led, led);
                    *led_dirty = true;
                }
            }
            ui.add_space(2.0);

            ui.horizontal_wrapped(|ui| {
                if def.has_direction {
                    if chip(ui, p, "→", led.direction == 0).clicked() {
                        led.direction = 0;
                        dump.led = encode_led(&dump.led, led);
                        *led_dirty = true;
                    }
                    if chip(ui, p, "←", led.direction == 1).clicked() {
                        led.direction = 1;
                        dump.led = encode_led(&dump.led, led);
                        *led_dirty = true;
                    }
                }
                if def.has_color {
                    let mut rainbow = led.rainbow;
                    if toggle_switch(ui, p, &mut rainbow, lang.t("Multicolor", "Радуга")) {
                        led.rainbow = rainbow;
                        dump.led = encode_led(&dump.led, led);
                        *led_dirty = true;
                    }
                    if !led.rainbow {
                        let mut rgb = [led.r, led.g, led.b];
                        if ui.color_edit_button_srgb(&mut rgb).changed() {
                            led.r = rgb[0]; led.g = rgb[1]; led.b = rgb[2];
                            dump.led = encode_led(&dump.led, led);
                            *led_dirty = true;
                        }
                    }
                }
            });
        });

        section_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Per-key colors", "Поклавишная подсветка"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if state.paint_mode { lang.t("Brush on", "Кисть вкл") } else { lang.t("Brush off", "Кисть выкл") };
                    if primary_button(ui, p, lbl, state.paint_mode).clicked() {
                        state.paint_mode = !state.paint_mode;
                        if state.paint_mode && led.effect != CUSTOM_EFFECT_ID {
                            led.effect = CUSTOM_EFFECT_ID;
                            dump.led = encode_led(&dump.led, led);
                            *led_dirty = true;
                        }
                    }
                });
            });
            ui.label(
                egui::RichText::new(lang.t(
                    "Turn Brush on, then click or drag across keys above. Writes only on Save.",
                    "Включите кисть и кликайте или ведите по клавишам выше. Во флеш пишется только по кнопке «Сохранить».",
                ))
                .size(11.5)
                .color(p.text_muted),
            );

            divider(ui, p);

            ui.horizontal_wrapped(|ui| {
                if ui.color_edit_button_srgb(&mut state.brush_rgb).changed() {
                    state.hex_buf = format!("{:02X}{:02X}{:02X}", state.brush_rgb[0], state.brush_rgb[1], state.brush_rgb[2]);
                }
                if ui.add(egui::TextEdit::singleline(&mut state.hex_buf).desired_width(68.0)).changed() {
                    let clean = state.hex_buf.trim().trim_start_matches('#');
                    if clean.len() == 6 {
                        if let (Ok(r), Ok(g), Ok(b)) = (
                            u8::from_str_radix(&clean[0..2], 16),
                            u8::from_str_radix(&clean[2..4], 16),
                            u8::from_str_radix(&clean[4..6], 16),
                        ) {
                            state.brush_rgb = [r, g, b];
                        }
                    }
                }
                for swatch in [
                    [0x4F, 0x8E, 0xF7], [0x34, 0xC7, 0x77], [0xEA, 0xB3, 0x08],
                    [0xEF, 0x44, 0x44], [0xEC, 0x48, 0x99], [0xA7, 0x8B, 0xFA],
                    [0xF4, 0xF4, 0xF5], [0x00, 0x00, 0x00],
                ] {
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
                    ui.painter().rect_filled(r, CornerRadius::same(4), Color32::from_rgb(swatch[0], swatch[1], swatch[2]));
                    ui.painter().rect_stroke(r, CornerRadius::same(4), egui::Stroke::new(1.0_f32, p.hairline), egui::StrokeKind::Inside);
                    if resp.clicked() {
                        state.brush_rgb = swatch;
                        state.hex_buf = format!("{:02X}{:02X}{:02X}", swatch[0], swatch[1], swatch[2]);
                    }
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(lang.t("Fill:", "Заливка:")).size(11.5).color(p.text_muted));
                for (lbl, ids) in [
                    (lang.t("All", "Все"), layout::all_ids()),
                    ("WASD", layout::WASD_IDS.to_vec()),
                    (lang.t("Arrows", "Стрелки"), layout::ARROW_IDS.to_vec()),
                    ("F1–F12", layout::FROW_IDS.to_vec()),
                    (lang.t("Mods", "Модиф."), layout::MOD_IDS.to_vec()),
                ] {
                    if chip(ui, p, lbl, false).clicked() {
                        switch_to_custom(&mut led, dump, led_dirty);
                        for id in ids { set_key_color(&mut dump.colors, id, state.brush_rgb); }
                        *colors_dirty = true;
                    }
                }
                if chip(ui, p, lang.t("Off", "Потушить"), false).clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for id in layout::all_ids() { set_key_color(&mut dump.colors, id, [0, 0, 0]); }
                    *colors_dirty = true;
                }
            });

            divider(ui, p);

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Gradient:", "Градиент:")).size(11.5).color(p.text_muted));
                ui.color_edit_button_srgb(&mut state.grad_a);
                ui.label("→");
                ui.color_edit_button_srgb(&mut state.grad_b);
                if chip(ui, p, lang.t("Apply", "Применить"), false).clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for k in layout::KEYS {
                        let t = (k.x / layout::BOARD_WIDTH_U).clamp(0.0, 1.0);
                        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
                        set_key_color(&mut dump.colors, k.id, [mix(state.grad_a[0], state.grad_b[0]), mix(state.grad_a[1], state.grad_b[1]), mix(state.grad_a[2], state.grad_b[2])]);
                    }
                    *colors_dirty = true;
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(lang.t("Presets:", "Пресеты:")).size(11.5).color(p.text_muted));
                for name in ["Minimal", "Cyberpunk", "Sunset", "Ice", "FPS Focus"] {
                    if chip(ui, p, name, false).clicked() {
                        switch_to_custom(&mut led, dump, led_dirty);
                        for k in layout::KEYS {
                            let rgb = match name {
                                "Minimal" => if layout::WASD_IDS.contains(&k.id) { [255, 255, 255] } else { [36, 42, 54] },
                                "Cyberpunk" => if layout::WASD_IDS.contains(&k.id) { [0x4F, 0x8E, 0xF7] }
                                    else if layout::ARROW_IDS.contains(&k.id) { [0xEC, 0x48, 0x99] }
                                    else { [0x22, 0x30, 0x4F] },
                                "Sunset" => {
                                    let t = (k.y / layout::BOARD_HEIGHT_U).clamp(0.0, 1.0);
                                    [245, (158.0 * (1.0 - t) + 52.0 * t) as u8, (60.0 * (1.0 - t) + 110.0 * t) as u8]
                                }
                                "Ice" => if layout::WASD_IDS.contains(&k.id) || layout::ARROW_IDS.contains(&k.id) { [245, 248, 255] } else { [56, 130, 210] },
                                _ => if layout::WASD_IDS.contains(&k.id) { [52, 199, 119] }
                                    else if [17, 18, 19, 20, 35, 36, 52, 64, 80, 83].contains(&k.id) { [234, 179, 8] }
                                    else { [24, 24, 28] },
                            };
                            set_key_color(&mut dump.colors, k.id, rgb);
                        }
                        *colors_dirty = true;
                    }
                }
            });
        });
    });

    action
}

fn switch_to_custom(led: &mut LedState, dump: &mut RegionDump, led_dirty: &mut bool) {
    if led.effect != CUSTOM_EFFECT_ID {
        led.effect = CUSTOM_EFFECT_ID;
        dump.led = encode_led(&dump.led, *led);
        *led_dirty = true;
    }
}
