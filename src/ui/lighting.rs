//! RGB Lighting studio: all 21 hardware effects + full Per-Key RGB painter, themes, and gradients.

use eframe::egui::{self, Color32};

use crate::device::layout;
use crate::device::protocol::{
    decode_led, effect_def, encode_led, set_key_color, LedState, RegionDump, CUSTOM_EFFECT_ID,
    EFFECTS,
};
use crate::i18n::Lang;
use crate::theme::{card_frame, pill, Palette};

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
            brush_rgb: [0x26, 0xD6, 0xF5],
            paint_mode: false,
            grad_a: [0x00, 0xE5, 0xFF],
            grad_b: [0xFF, 0x2E, 0x97],
            hex_buf: "26D6F5".into(),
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

    // Paint keys dragged on the keyboard widget above
    if state.paint_mode && !paint_dragged.is_empty() {
        for &id in paint_dragged {
            set_key_color(&mut dump.colors, id, state.brush_rgb);
        }
        *colors_dirty = true;
    }

    let def = effect_def(led.effect);

    ui.columns(2, |cols| {
        // Left: Built-in hardware effects
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Lighting Effects", "Эффекты подсветки")).strong().size(14.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(
                        egui::RichText::new(lang.t("Apply RGB", "Применить RGB"))
                            .color(if *led_dirty || *colors_dirty { p.accent_text } else { p.text })
                            .strong(),
                    )
                    .fill(if *led_dirty || *colors_dirty { p.accent } else { p.card_alt });
                    if ui.add(btn).clicked() {
                        action = match (*led_dirty, *colors_dirty) {
                            (true, true) => LightingAction::ApplyBoth,
                            (true, false) => LightingAction::ApplyLed,
                            (false, true) => LightingAction::ApplyColors,
                            _ => LightingAction::ApplyBoth,
                        };
                    }
                    if *led_dirty || *colors_dirty {
                        pill(ui, lang.t("Unsaved", "Не сохранено"), p.warning);
                    }
                });
            });
            ui.add_space(6.0);

            egui::Grid::new("fx_grid").num_columns(3).spacing([6.0, 5.0]).show(ui, |ui| {
                for (i, fx) in EFFECTS.iter().enumerate() {
                    let active = led.effect == fx.id || (led.effect == 0x14 && fx.id == CUSTOM_EFFECT_ID);
                    let btn = egui::Button::new(
                        egui::RichText::new(lang.t(fx.name_en, fx.name_ru))
                            .size(11.5)
                            .color(if active { p.accent_text } else { p.text }),
                    )
                    .fill(if active { p.accent } else { p.card_alt })
                    .min_size(egui::vec2(115.0, 26.0));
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

            ui.separator();

            // Effect parameters
            let mut br = led.brightness;
            if ui.add(egui::Slider::new(&mut br, 1..=5).text(lang.t("Brightness", "Яркость"))).changed() {
                led.brightness = br;
                dump.led = encode_led(&dump.led, led);
                *led_dirty = true;
            }
            if def.has_speed {
                let mut spd = led.speed;
                if ui.add(egui::Slider::new(&mut spd, 1..=5).text(lang.t("Speed", "Скорость"))).changed() {
                    led.speed = spd;
                    dump.led = encode_led(&dump.led, led);
                    *led_dirty = true;
                }
            }
            if def.has_direction {
                ui.horizontal(|ui| {
                    ui.label(lang.t("Direction:", "Направление:"));
                    if ui.radio_value(&mut led.direction, 0, lang.t("Left → Right", "Слева → направо")).changed()
                        || ui.radio_value(&mut led.direction, 1, lang.t("Right → Left", "Справа → налево")).changed()
                    {
                        dump.led = encode_led(&dump.led, led);
                        *led_dirty = true;
                    }
                });
            }
            if def.has_color {
                let mut rainbow = led.rainbow;
                if ui.checkbox(&mut rainbow, lang.t("Rainbow / Multicolor mode", "Радужный режим")).changed() {
                    led.rainbow = rainbow;
                    dump.led = encode_led(&dump.led, led);
                    *led_dirty = true;
                }
                if !led.rainbow {
                    let mut rgb = [led.r, led.g, led.b];
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Effect color:", "Цвет эффекта:"));
                        if ui.color_edit_button_srgb(&mut rgb).changed() {
                            led.r = rgb[0];
                            led.g = rgb[1];
                            led.b = rgb[2];
                            dump.led = encode_led(&dump.led, led);
                            *led_dirty = true;
                        }
                    });
                }
            }
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(lang.t(
                    "Note: Changes are written to onboard flash only when you click Apply RGB (prevents flash wear).",
                    "Примечание: настройки записываются во флеш-память только по нажатию «Применить RGB» (бережно к ресурсу памяти).",
                ))
                .size(11.0)
                .color(p.text_muted),
            );
        });

        // Right: Per-Key RGB Painter
        card_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Per-Key RGB Painter", "Поклавишная подсветка")).strong().size(14.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(
                        egui::RichText::new(if state.paint_mode {
                            lang.t("Paint Mode: ON", "Кисть: ВКЛ")
                        } else {
                            lang.t("Paint Mode: OFF", "Кисть: ВЫКЛ")
                        })
                        .color(if state.paint_mode { p.accent_text } else { p.text }),
                    )
                    .fill(if state.paint_mode { p.accent } else { p.card_alt });
                    if ui.add(btn).clicked() {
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
                    "Enable Paint Mode and click or drag across keys above to color them.",
                    "Включите кисть и кликайте или проводите мышкой по клавишам выше.",
                ))
                .size(11.5)
                .color(p.text_muted),
            );
            ui.add_space(6.0);

            ui.horizontal_wrapped(|ui| {
                ui.label(lang.t("Brush:", "Кисть:"));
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
                    [0x00, 0xE5, 0xFF], [0xFF, 0x2E, 0x97], [0x38, 0xD6, 0x8A],
                    [0xFA, 0xBE, 0x38], [0xF5, 0x5C, 0x6C], [0x8B, 0x6C, 0xFF],
                    [0xFF, 0xFF, 0xFF], [0x00, 0x00, 0x00],
                ] {
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
                    ui.painter().rect_filled(r, egui::CornerRadius::same(4), Color32::from_rgb(swatch[0], swatch[1], swatch[2]));
                    if resp.clicked() {
                        state.brush_rgb = swatch;
                        state.hex_buf = format!("{:02X}{:02X}{:02X}", swatch[0], swatch[1], swatch[2]);
                    }
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(lang.t("Fill group:", "Залить:"));
                for (lbl, ids) in [
                    (lang.t("All", "Все"), layout::all_ids()),
                    ("WASD".into(), layout::WASD_IDS.to_vec()),
                    (lang.t("Arrows", "Стрелки"), layout::ARROW_IDS.to_vec()),
                    ("F-Row".into(), layout::FROW_IDS.to_vec()),
                    (lang.t("Mods", "Модиф."), layout::MOD_IDS.to_vec()),
                ] {
                    if ui.small_button(lbl).clicked() {
                        switch_to_custom(&mut led, dump, led_dirty);
                        for id in ids {
                            set_key_color(&mut dump.colors, id, state.brush_rgb);
                        }
                        *colors_dirty = true;
                    }
                }
                if ui.small_button(lang.t("Clear All", "Потушить")).clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for id in layout::all_ids() {
                        set_key_color(&mut dump.colors, id, [0, 0, 0]);
                    }
                    *colors_dirty = true;
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(lang.t("Gradient:", "Градиент:"));
                ui.color_edit_button_srgb(&mut state.grad_a);
                ui.label("→");
                ui.color_edit_button_srgb(&mut state.grad_b);
                if ui.small_button(lang.t("Apply Gradient", "Применить")).clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for k in layout::KEYS {
                        let t = (k.x / layout::BOARD_WIDTH_U).clamp(0.0, 1.0);
                        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
                        set_key_color(
                            &mut dump.colors,
                            k.id,
                            [
                                mix(state.grad_a[0], state.grad_b[0]),
                                mix(state.grad_a[1], state.grad_b[1]),
                                mix(state.grad_a[2], state.grad_b[2]),
                            ],
                        );
                    }
                    *colors_dirty = true;
                }
            });

            ui.add_space(6.0);
            ui.label(egui::RichText::new(lang.t("Theme presets:", "Готовые темы:")).size(12.0));
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("Cyberpunk").clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for k in layout::KEYS {
                        let rgb = if layout::WASD_IDS.contains(&k.id) { [0x00, 0xE5, 0xFF] }
                            else if layout::ARROW_IDS.contains(&k.id) { [0xFF, 0x2E, 0x97] }
                            else if k.row == 0 { [0x6E, 0x4E, 0xFF] }
                            else { [0x12, 0x44, 0x80] };
                        set_key_color(&mut dump.colors, k.id, rgb);
                    }
                    *colors_dirty = true;
                }
                if ui.small_button("Matrix").clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for k in layout::KEYS {
                        let rgb = if layout::WASD_IDS.contains(&k.id) { [0x80, 0xFF, 0xA0] } else { [0x00, 0xB8, 0x48] };
                        set_key_color(&mut dump.colors, k.id, rgb);
                    }
                    *colors_dirty = true;
                }
                if ui.small_button("Sunset").clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for k in layout::KEYS {
                        let t = (k.y / layout::BOARD_HEIGHT_U).clamp(0.0, 1.0);
                        set_key_color(&mut dump.colors, k.id, [255, (180.0 * (1.0 - t) + 40.0 * t) as u8, (60.0 * (1.0 - t) + 120.0 * t) as u8]);
                    }
                    *colors_dirty = true;
                }
                if ui.small_button("Ice").clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for k in layout::KEYS {
                        let rgb = if layout::WASD_IDS.contains(&k.id) || layout::ARROW_IDS.contains(&k.id) {
                            [0xFF, 0xFF, 0xFF]
                        } else {
                            [0x40, 0xC8, 0xFF]
                        };
                        set_key_color(&mut dump.colors, k.id, rgb);
                    }
                    *colors_dirty = true;
                }
                if ui.small_button("FPS Focus").clicked() {
                    switch_to_custom(&mut led, dump, led_dirty);
                    for k in layout::KEYS {
                        let rgb = if layout::WASD_IDS.contains(&k.id) { [0x00, 0xFF, 0xCC] }
                            else if [17, 18, 19, 20, 35, 36, 52, 64, 80, 83].contains(&k.id) { [0xFF, 0x90, 0x20] }
                            else { [0x14, 0x1A, 0x24] };
                        set_key_color(&mut dump.colors, k.id, rgb);
                    }
                    *colors_dirty = true;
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
