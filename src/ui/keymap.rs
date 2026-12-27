//! Key Remap & Fn Layer editor with searchable categorized picker (keys, mods, media, mouse, wheel, macros).

use std::collections::BTreeSet;

use eframe::egui;

use crate::device::keycodes::{ALL_KEY_GROUPS, KeyGroupKind, MODIFIER_MASKS};
use crate::device::layout;
use crate::device::protocol::{decode_binding, decode_macros, set_binding, Binding, RegionDump};
use crate::i18n::Lang;
use crate::theme::{card_frame, pill, Palette};

pub struct KeymapState {
    pub fn_layer: bool,
    pub search: String,
    pub mod_mask: u8,
    pub macro_mode: u8,
    pub macro_repeat: u8,
}

impl Default for KeymapState {
    fn default() -> Self {
        Self {
            fn_layer: false,
            search: String::new(),
            mod_mask: 0,
            macro_mode: 0,
            macro_repeat: 2,
        }
    }
}

pub enum KeymapAction {
    None,
    ApplyBase,
    ApplyFn,
}

pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut KeymapState,
    dump: &mut RegionDump,
    selected: &BTreeSet<u8>,
    macro_names: &[String],
    keys_dirty: &mut bool,
    fn_dirty: &mut bool,
) -> KeymapAction {
    let mut action = KeymapAction::None;
    let target_ids: Vec<u8> = selected.iter().copied().collect();
    let macros = decode_macros(&dump.macros);

    card_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(lang.t("Key Remap & Layers", "Переназначение клавиш и слои"))
                    .strong()
                    .size(14.5),
            );
            ui.add_space(12.0);
            if ui.selectable_label(!state.fn_layer, lang.t("Base Layer (0x12/0x22)", "Основной слой (0x12/0x22)")).clicked() {
                state.fn_layer = false;
            }
            if ui.selectable_label(state.fn_layer, lang.t("Fn Layer (0x16/0x26)", "Fn-слой (0x16/0x26)")).clicked() {
                state.fn_layer = true;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let dirty = if state.fn_layer { *fn_dirty } else { *keys_dirty };
                let btn = egui::Button::new(
                    egui::RichText::new(lang.t("Apply Layer", "Записать слой"))
                        .color(if dirty { p.accent_text } else { p.text })
                        .strong(),
                )
                .fill(if dirty { p.accent } else { p.card_alt });
                if ui.add(btn).clicked() {
                    action = if state.fn_layer { KeymapAction::ApplyFn } else { KeymapAction::ApplyBase };
                }
                if dirty {
                    pill(ui, lang.t("Unsaved", "Не сохранено"), p.warning);
                }
            });
        });

        if state.fn_layer {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(lang.t(
                    "Note: On some Sonix HE firmware builds, Fn shortcuts are hard-coded and Fn-layer writes are stored but ignored.",
                    "Примечание: на некоторых прошивках Sonix HE комбинации Fn зашиты жёстко — регион 0x16/0x26 сохраняется, но может игнорироваться.",
                ))
                .size(11.5)
                .color(p.warning),
            );
        }

        ui.separator();

        if target_ids.is_empty() {
            ui.label(
                egui::RichText::new(lang.t("Click a key on the keyboard above to remap it.", "Нажмите на клавишу выше, чтобы переназначить её."))
                    .color(p.text_muted),
            );
            return;
        }

        let buf = if state.fn_layer { &mut dump.fn_layer } else { &mut dump.keys };
        let dirty_flag = if state.fn_layer { fn_dirty } else { keys_dirty };

        ui.horizontal_wrapped(|ui| {
            let names = target_ids
                .iter()
                .take(6)
                .map(|&id| layout::key_label(id))
                .collect::<Vec<_>>()
                .join(", ");
            pill(ui, &format!("{}: {names}", lang.t("Editing", "Клавиша")), p.accent);
            if target_ids.len() == 1 {
                let cur = decode_binding(buf, target_ids[0]);
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {}",
                        lang.t("Current", "Сейчас"),
                        cur.short_label().unwrap_or_else(|| lang.t("Default", "По умолчанию").into())
                    ))
                    .size(12.0)
                    .color(p.text_muted),
                );
            }
            if ui.small_button(lang.t("Reset Selected to Default", "Сбросить выбранные")).clicked() {
                for &id in &target_ids {
                    set_binding(buf, id, &Binding::Default);
                }
                *dirty_flag = true;
            }
            if ui.small_button(lang.t("Reset Entire Layer", "Сбросить весь слой")).clicked() {
                buf.fill(0);
                *dirty_flag = true;
            }
            if target_ids.len() == 2 && ui.small_button(lang.t("Swap 2 Keys", "Поменять местами")).clicked() {
                let a = target_ids[0];
                let b = target_ids[1];
                let ba = decode_binding(buf, a);
                let bb = decode_binding(buf, b);
                let ha = layout::key_by_id(a).map(|k| k.hid).unwrap_or(0);
                let hb = layout::key_by_id(b).map(|k| k.hid).unwrap_or(0);
                let new_a = if matches!(bb, Binding::Default) { Binding::Key { mods: 0, code: hb } } else { bb };
                let new_b = if matches!(ba, Binding::Default) { Binding::Key { mods: 0, code: ha } } else { ba };
                set_binding(buf, a, &new_a);
                set_binding(buf, b, &new_b);
                *dirty_flag = true;
            }
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(lang.t("Combine modifiers:", "С модификаторами:"));
            for m in MODIFIER_MASKS {
                let bit = m.code as u8;
                let mut on = (state.mod_mask & bit) != 0;
                if ui.toggle_value(&mut on, m.label).changed() {
                    if on { state.mod_mask |= bit } else { state.mod_mask &= !bit }
                }
            }
            ui.add_space(10.0);
            ui.add(egui::TextEdit::singleline(&mut state.search).hint_text(lang.t("Filter keys...", "Поиск клавиш...")).desired_width(150.0));
        });

        ui.add_space(6.0);
        let q = state.search.trim().to_lowercase();
        egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
            for group in ALL_KEY_GROUPS {
                let filtered: Vec<_> = group
                    .keys
                    .iter()
                    .filter(|k| q.is_empty() || k.label.to_lowercase().contains(&q))
                    .collect();
                if filtered.is_empty() {
                    continue;
                }
                ui.label(
                    egui::RichText::new(lang.t(group.name_en, group.name_ru))
                        .size(11.5)
                        .color(p.text_muted)
                        .strong(),
                );
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    for opt in filtered {
                        if ui.small_button(opt.label).clicked() {
                            let binding = match group.kind {
                                KeyGroupKind::Key => Binding::Key { mods: state.mod_mask, code: opt.code as u8 },
                                KeyGroupKind::ModifierMask => Binding::Key { mods: opt.code as u8, code: 0 },
                                KeyGroupKind::Media => Binding::Media { usage: opt.code },
                                KeyGroupKind::Mouse => Binding::Mouse { button: opt.code as u8 },
                                KeyGroupKind::Wheel => Binding::Wheel { dir: opt.code as u8 },
                            };
                            for &id in &target_ids {
                                set_binding(buf, id, &binding);
                            }
                            *dirty_flag = true;
                        }
                    }
                });
                ui.add_space(4.0);
            }

            if !macros.is_empty() && (q.is_empty() || "macro".contains(&q) || "макрос".contains(&q)) {
                ui.label(egui::RichText::new(lang.t("Macros", "Макросы")).size(11.5).color(p.text_muted).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label(lang.t("Mode:", "Режим:"));
                    egui::ComboBox::from_id_salt("km_macro_mode")
                        .selected_text(match state.macro_mode {
                            0 => lang.t("Once", "1 раз"),
                            1 => lang.t("Repeat N", "Повтор N"),
                            _ => lang.t("Toggle", "Переключатель"),
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut state.macro_mode, 0, lang.t("Once", "1 раз"));
                            ui.selectable_value(&mut state.macro_mode, 1, lang.t("Repeat N", "Повтор N"));
                            ui.selectable_value(&mut state.macro_mode, 2, lang.t("Toggle", "Переключатель"));
                        });
                    if state.macro_mode == 1 {
                        ui.add(egui::DragValue::new(&mut state.macro_repeat).range(1..=255));
                    }
                    for i in 0..macros.len() {
                        let name = macro_names
                            .get(i)
                            .filter(|s| !s.is_empty())
                            .cloned()
                            .unwrap_or_else(|| format!("Macro #{}", i + 1));
                        if ui.small_button(&name).clicked() {
                            let b = Binding::Macro {
                                index: i as u8,
                                mode: state.macro_mode,
                                repeat: state.macro_repeat,
                            };
                            for &id in &target_ids {
                                set_binding(buf, id, &b);
                            }
                            *dirty_flag = true;
                        }
                    }
                });
            }
        });
    });

    action
}
