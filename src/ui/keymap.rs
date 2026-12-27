//! Keymap & Fn Layer editor — clean matte layout.

use std::collections::BTreeSet;

use eframe::egui;

use crate::device::keycodes::{ALL_KEY_GROUPS, KeyGroupKind, MODIFIER_MASKS};
use crate::device::layout;
use crate::device::protocol::{decode_binding, decode_macros, set_binding, Binding, RegionDump};
use crate::i18n::Lang;
use crate::theme::{section_frame, Palette};
use crate::ui::widgets::{chip, divider, heading, primary_button};

pub struct KeymapState {
    pub fn_layer: bool,
    pub search: String,
    pub mod_mask: u8,
    pub macro_mode: u8,
    pub macro_repeat: u8,
}

impl Default for KeymapState {
    fn default() -> Self {
        Self { fn_layer: false, search: String::new(), mod_mask: 0, macro_mode: 0, macro_repeat: 2 }
    }
}

pub enum KeymapAction {
    None,
    ApplyBase,
    ApplyFn,
}

#[allow(clippy::too_many_arguments)]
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

    section_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            heading(ui, p, lang.t("Keymap", "Раскладка"));
            ui.add_space(10.0);
            if chip(ui, p, lang.t("Base layer", "Основной слой"), !state.fn_layer).clicked() {
                state.fn_layer = false;
            }
            if chip(ui, p, lang.t("Fn layer", "Fn-слой"), state.fn_layer).clicked() {
                state.fn_layer = true;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let dirty = if state.fn_layer { *fn_dirty } else { *keys_dirty };
                let lbl = if dirty { lang.t("Save layer", "Сохранить") } else { lang.t("Saved", "Сохранено") };
                if primary_button(ui, p, lbl, dirty).clicked() {
                    action = if state.fn_layer { KeymapAction::ApplyFn } else { KeymapAction::ApplyBase };
                }
            });
        });

        if state.fn_layer {
            ui.label(
                egui::RichText::new(lang.t(
                    "Note: On some Sonix builds, Fn shortcuts are hard-coded and region 0x16/0x26 is ignored by firmware.",
                    "Примечание: на некоторых прошивках Sonix сочетания Fn зашиты жёстко и регион 0x16/0x26 игнорируется.",
                ))
                .size(11.0)
                .color(p.amber),
            );
        }

        divider(ui, p);

        if target_ids.is_empty() {
            ui.label(egui::RichText::new(lang.t("Select a key above to remap it.", "Выберите клавишу выше для переназначения.")).color(p.text_muted));
            return;
        }

        let buf = if state.fn_layer { &mut dump.fn_layer } else { &mut dump.keys };
        let dirty_flag = if state.fn_layer { fn_dirty } else { keys_dirty };

        ui.horizontal_wrapped(|ui| {
            let names = target_ids.iter().take(6).map(|&id| layout::key_label(id)).collect::<Vec<_>>().join(", ");
            ui.label(egui::RichText::new(names).font(egui::FontId::monospace(12.0)).color(p.accent));
            if target_ids.len() == 1 {
                let cur = decode_binding(buf, target_ids[0]);
                ui.label(egui::RichText::new(format!("→ {}", cur.short_label().unwrap_or_else(|| lang.t("Default", "По умолчанию").into()))).size(12.0).color(p.text_secondary));
            }
            if chip(ui, p, lang.t("Reset key", "Сбросить клавишу"), false).clicked() {
                for &id in &target_ids { set_binding(buf, id, &Binding::Default); }
                *dirty_flag = true;
            }
            if chip(ui, p, lang.t("Reset layer", "Сбросить слой"), false).clicked() {
                buf.fill(0);
                *dirty_flag = true;
            }
            if target_ids.len() == 2 && chip(ui, p, lang.t("Swap", "Поменять"), false).clicked() {
                let (a, b) = (target_ids[0], target_ids[1]);
                let (ba, bb) = (decode_binding(buf, a), decode_binding(buf, b));
                let (ha, hb) = (layout::key_by_id(a).map(|k| k.hid).unwrap_or(0), layout::key_by_id(b).map(|k| k.hid).unwrap_or(0));
                set_binding(buf, a, &if matches!(bb, Binding::Default) { Binding::Key { mods: 0, code: hb } } else { bb });
                set_binding(buf, b, &if matches!(ba, Binding::Default) { Binding::Key { mods: 0, code: ha } } else { ba });
                *dirty_flag = true;
            }
        });

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(egui::RichText::new(lang.t("Mods:", "Модиф.:")).size(11.5).color(p.text_muted));
            for m in MODIFIER_MASKS {
                let bit = m.code as u8;
                let on = (state.mod_mask & bit) != 0;
                if chip(ui, p, m.label, on).clicked() {
                    if on { state.mod_mask &= !bit } else { state.mod_mask |= bit }
                }
            }
            ui.add_space(8.0);
            ui.add(egui::TextEdit::singleline(&mut state.search).hint_text(lang.t("Filter...", "Поиск...")).desired_width(140.0));
        });

        ui.add_space(6.0);
        let q = state.search.trim().to_lowercase();
        egui::ScrollArea::vertical().id_salt("keymap_picker_scroll").max_height(210.0).show(ui, |ui| {
            for group in ALL_KEY_GROUPS {
                let filtered: Vec<_> = group.keys.iter().filter(|k| q.is_empty() || k.label.to_lowercase().contains(&q)).collect();
                if filtered.is_empty() { continue; }
                ui.label(egui::RichText::new(lang.t(group.name_en, group.name_ru)).size(11.0).color(p.text_muted));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    for opt in filtered {
                        if ui.small_button(opt.label).clicked() {
                            let b = match group.kind {
                                KeyGroupKind::Key => Binding::Key { mods: state.mod_mask, code: opt.code as u8 },
                                KeyGroupKind::ModifierMask => Binding::Key { mods: opt.code as u8, code: 0 },
                                KeyGroupKind::Media => Binding::Media { usage: opt.code },
                                KeyGroupKind::Mouse => Binding::Mouse { button: opt.code as u8 },
                                KeyGroupKind::Wheel => Binding::Wheel { dir: opt.code as u8 },
                            };
                            for &id in &target_ids { set_binding(buf, id, &b); }
                            *dirty_flag = true;
                        }
                    }
                });
                ui.add_space(4.0);
            }
            if !macros.is_empty() && (q.is_empty() || "macro".contains(&q) || "макрос".contains(&q)) {
                ui.label(egui::RichText::new(lang.t("Macros", "Макросы")).size(11.0).color(p.text_muted));
                ui.horizontal_wrapped(|ui| {
                    for i in 0..macros.len() {
                        let name = macro_names.get(i).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| format!("M{}", i + 1));
                        if ui.small_button(&name).clicked() {
                            for &id in &target_ids {
                                set_binding(buf, id, &Binding::Macro { index: i as u8, mode: state.macro_mode, repeat: state.macro_repeat });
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
