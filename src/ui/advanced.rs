//! Advanced keys: SOCD / Snap Tap, Rappy Snappy, DKS, Mod-Tap, Toggle.

use std::collections::BTreeSet;

use eframe::egui;

use crate::device::catalog::RtLimits;
use crate::device::keycodes::{hid_name, SINGLE_HID_GROUPS};
use crate::device::layout;
use crate::device::protocol::{
    clear_advanced, free_dks_slot, list_advanced, set_binding, set_dks_slot, Binding, DksAction,
    DksSlot, RegionDump, MAX_ADVANCED,
};
use crate::i18n::Lang;
use crate::theme::{row_frame, section_frame, Palette};
use crate::ui::widgets::{chip, divider, heading, primary_button};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvTab { Socd, Rs, Dks, ModTap, Toggle }

pub struct AdvancedState {
    pub tab: AdvTab,
    pub pair_key1: u8,
    pub pair_key2: u8,
    pub socd_mode: u8,
    pub dks_target_key: u8,
    pub dks_draft: DksSlot,
    pub mt_target_key: u8,
    pub mt_hold: u8,
    pub mt_tap: u8,
    pub mt_ms: u16,
    pub tgl_target_key: u8,
    pub tgl_code: u8,
}

impl Default for AdvancedState {
    fn default() -> Self {
        Self {
            tab: AdvTab::Socd,
            pair_key1: 49,
            pair_key2: 51,
            socd_mode: 3,
            dks_target_key: 64,
            dks_draft: DksSlot::default(),
            mt_target_key: 48,
            mt_hold: 0xE0,
            mt_tap: 0x29,
            mt_ms: 200,
            tgl_target_key: 64,
            tgl_code: 0xE1,
        }
    }
}

pub enum AdvAction {
    None,
    ApplyKeysAndDks,
}

pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut AdvancedState,
    dump: &mut RegionDump,
    limits: RtLimits,
    selected: &BTreeSet<u8>,
    dirty: &mut bool,
) -> AdvAction {
    let mut action = AdvAction::None;
    let entries = list_advanced(&dump.keys, &dump.dks);
    let max_dmm = (limits.travel / 10).max(1) as u8;

    ui.columns(2, |cols| {
        section_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Configure binding", "Настройка функции"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{}/{}", entries.len(), MAX_ADVANCED)).font(egui::FontId::monospace(11.5)).color(p.text_muted));
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (tab, label) in [
                    (AdvTab::Socd, "SOCD"),
                    (AdvTab::Rs, "Rappy Snappy"),
                    (AdvTab::Dks, "DKS"),
                    (AdvTab::ModTap, "Mod-Tap"),
                    (AdvTab::Toggle, "Toggle"),
                ] {
                    if chip(ui, p, label, state.tab == tab).clicked() {
                        state.tab = tab;
                    }
                }
            });
            divider(ui, p);

            match state.tab {
                AdvTab::Socd | AdvTab::Rs => {
                    let is_socd = state.tab == AdvTab::Socd;
                    if selected.len() == 2 {
                        let pair: Vec<u8> = selected.iter().copied().collect();
                        if chip(ui, p, lang.t("Use selected pair", "Взять выбранную пару"), false).clicked() {
                            state.pair_key1 = pair[0];
                            state.pair_key2 = pair[1];
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(lang.t("Key 1", "Клавиша 1")).color(p.text_secondary));
                        physical_key_combo(ui, "adv_k1", &mut state.pair_key1);
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(lang.t("Key 2", "Клавиша 2")).color(p.text_secondary));
                        physical_key_combo(ui, "adv_k2", &mut state.pair_key2);
                    });
                    if is_socd {
                        ui.add_space(6.0);
                        for (val, en, ru) in [
                            (3u8, "Last input wins", "Последнее нажатие"),
                            (1u8, "Key 1 priority", "Приоритет клавиши 1"),
                            (2u8, "Key 2 priority", "Приоритет клавиши 2"),
                            (4u8, "Neutral", "Нейтраль (обе выключены)"),
                        ] {
                            ui.radio_value(&mut state.socd_mode, val, lang.t(en, ru));
                        }
                    }
                    ui.add_space(8.0);
                    let valid = state.pair_key1 != state.pair_key2;
                    if ui.add_enabled_ui(valid, |ui| primary_button(ui, p, lang.t("Add pair", "Добавить пару"), true)).inner.clicked() {
                        let h1 = layout::key_by_id(state.pair_key1).map(|k| k.hid).unwrap_or(0);
                        let h2 = layout::key_by_id(state.pair_key2).map(|k| k.hid).unwrap_or(0);
                        clear_advanced(&mut dump.keys, &mut dump.dks, &[state.pair_key1, state.pair_key2]);
                        let b = if is_socd {
                            Binding::Socd { mode: state.socd_mode, key1: h1, key2: h2 }
                        } else {
                            Binding::Rs { key1: h1, key2: h2 }
                        };
                        set_binding(&mut dump.keys, state.pair_key1, &b);
                        set_binding(&mut dump.keys, state.pair_key2, &b);
                        *dirty = true;
                    }
                }
                AdvTab::Dks => {
                    if let Some(&first) = selected.iter().next() {
                        if chip(ui, p, &format!("{}: {}", lang.t("Key", "Клавиша"), layout::key_label(first)), false).clicked() {
                            state.dks_target_key = first;
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Physical key", "Клавиша"));
                        physical_key_combo(ui, "dks_phys", &mut state.dks_target_key);
                    });
                    ui.add_space(4.0);
                    let stages = [lang.t("Press ↓", "Наж. ↓"), lang.t("Bottom", "Дно"), lang.t("Lift ↑", "Подъём"), lang.t("Release", "Отпуск")];
                    ui.horizontal(|ui| {
                        for i in 0..4 {
                            let mut v = state.dks_draft.points[i] as f32 / 10.0;
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(stages[i]).size(10.5).color(p.text_muted));
                                if ui.add(egui::DragValue::new(&mut v).range(0.1..=(max_dmm as f32 / 10.0)).speed(0.1).suffix(" mm")).changed() {
                                    state.dks_draft.points[i] = (v * 10.0).round() as u8;
                                }
                            });
                        }
                    });
                    ui.add_space(6.0);
                    egui::Grid::new("dks_matrix_v2").spacing([6.0, 5.0]).show(ui, |ui| {
                        ui.label("");
                        for lbl in stages {
                            ui.label(egui::RichText::new(lbl).size(10.5).color(p.text_muted));
                        }
                        ui.end_row();
                        for m in 0..4 {
                            hid_combo(ui, &format!("dks_k_{m}"), &mut state.dks_draft.keys[m]);
                            for j in 0..4 {
                                let act = &mut state.dks_draft.actions[m][j];
                                let (txt, fill, fg) = match *act {
                                    DksAction::None => ("—", p.surface_raised, p.text_muted),
                                    DksAction::Tap => ("TAP", p.green, egui::Color32::WHITE),
                                    DksAction::Hold => ("HOLD", p.accent, egui::Color32::WHITE),
                                };
                                let btn = egui::Button::new(egui::RichText::new(txt).size(10.5).color(fg)).fill(fill).min_size(egui::vec2(52.0, 22.0));
                                if ui.add(btn).clicked() {
                                    *act = match *act {
                                        DksAction::None => DksAction::Tap,
                                        DksAction::Tap if j < 3 => DksAction::Hold,
                                        _ => DksAction::None,
                                    };
                                }
                            }
                            ui.end_row();
                        }
                    });
                    ui.add_space(8.0);
                    if primary_button(ui, p, lang.t("Add DKS", "Добавить DKS"), true).clicked() {
                        clear_advanced(&mut dump.keys, &mut dump.dks, &[state.dks_target_key]);
                        if let Some(slot) = free_dks_slot(&dump.dks) {
                            set_dks_slot(&mut dump.dks, slot, Some(&state.dks_draft), max_dmm);
                            set_binding(&mut dump.keys, state.dks_target_key, &Binding::Dks { slot });
                            *dirty = true;
                        }
                    }
                }
                AdvTab::ModTap => {
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Key", "Клавиша"));
                        physical_key_combo(ui, "mt_phys", &mut state.mt_target_key);
                        ui.label(lang.t("Hold", "Удерж."));
                        hid_combo(ui, "mt_hold", &mut state.mt_hold);
                        ui.label(lang.t("Tap", "Тап"));
                        hid_combo(ui, "mt_tap", &mut state.mt_tap);
                    });
                    ui.add(egui::Slider::new(&mut state.mt_ms, 10..=1000).step_by(10.0).text(lang.t("Delay (ms)", "Задержка (мс)")));
                    ui.add_space(6.0);
                    if primary_button(ui, p, lang.t("Add Mod-Tap", "Добавить Mod-Tap"), true).clicked() {
                        clear_advanced(&mut dump.keys, &mut dump.dks, &[state.mt_target_key]);
                        set_binding(&mut dump.keys, state.mt_target_key, &Binding::ModTap { hold: state.mt_hold, tap: state.mt_tap, ms: state.mt_ms });
                        *dirty = true;
                    }
                }
                AdvTab::Toggle => {
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Key", "Клавиша"));
                        physical_key_combo(ui, "tgl_phys", &mut state.tgl_target_key);
                        ui.label(lang.t("Output", "Действие"));
                        hid_combo(ui, "tgl_code", &mut state.tgl_code);
                    });
                    ui.add_space(6.0);
                    if primary_button(ui, p, lang.t("Add Toggle", "Добавить Toggle"), true).clicked() {
                        clear_advanced(&mut dump.keys, &mut dump.dks, &[state.tgl_target_key]);
                        set_binding(&mut dump.keys, state.tgl_target_key, &Binding::Toggle { code: state.tgl_code });
                        *dirty = true;
                    }
                }
            }
        });

        section_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Active bindings", "Активные привязки"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if *dirty { lang.t("Save changes", "Сохранить") } else { lang.t("Saved", "Сохранено") };
                    if primary_button(ui, p, lbl, *dirty).clicked() {
                        action = AdvAction::ApplyKeysAndDks;
                    }
                });
            });
            divider(ui, p);
            if entries.is_empty() {
                ui.label(egui::RichText::new(lang.t("None configured.", "Пока пусто.")).color(p.text_muted));
            } else {
                egui::ScrollArea::vertical().id_salt("adv_active_scroll_v2").max_height(250.0).show(ui, |ui| {
                    let mut remove_ids = None;
                    for e in &entries {
                        row_frame(p).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let keys_str = e.key_ids.iter().map(|&id| layout::key_label(id)).collect::<Vec<_>>().join(" ↔ ");
                                ui.label(egui::RichText::new(e.binding.badge_tag().unwrap_or("ADV")).font(egui::FontId::monospace(11.0)).color(p.accent));
                                ui.label(egui::RichText::new(keys_str).color(p.text));
                                let desc = match &e.binding {
                                    Binding::Socd { mode, .. } => format!("mode {mode}"),
                                    Binding::Rs { .. } => "deepest".into(),
                                    Binding::Dks { slot } => format!("slot {slot}"),
                                    Binding::ModTap { hold, tap, ms } => format!("{}/{} {}ms", hid_name(*hold), hid_name(*tap), ms),
                                    Binding::Toggle { code } => hid_name(*code),
                                    _ => String::new(),
                                };
                                ui.label(egui::RichText::new(desc).size(11.5).color(p.text_muted));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if chip(ui, p, lang.t("Remove", "Удалить"), false).clicked() {
                                        remove_ids = Some(e.key_ids.clone());
                                    }
                                });
                            });
                        });
                    }
                    if let Some(ids) = remove_ids {
                        clear_advanced(&mut dump.keys, &mut dump.dks, &ids);
                        *dirty = true;
                    }
                });
            }
        });
    });

    action
}

fn physical_key_combo(ui: &mut egui::Ui, id: &str, selected_id: &mut u8) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(layout::key_label(*selected_id))
        .width(84.0)
        .show_ui(ui, |ui| {
            for k in layout::KEYS {
                if k.hid == 0 { continue; }
                ui.selectable_value(selected_id, k.id, format!("{} ({})", k.label, k.id));
            }
        });
}

fn hid_combo(ui: &mut egui::Ui, id: &str, code: &mut u8) {
    let label = if *code == 0 { "—".into() } else { hid_name(*code) };
    egui::ComboBox::from_id_salt(id)
        .selected_text(label)
        .width(88.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(code, 0, "—");
            for g in SINGLE_HID_GROUPS {
                for opt in g.keys {
                    ui.selectable_value(code, opt.code as u8, opt.label);
                }
            }
        });
}
