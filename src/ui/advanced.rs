//! Advanced magnetic-switch bindings: SOCD (Snap Tap), Rappy Snappy (RS), DKS, Mod-Tap (MT), Toggle (TGL).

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
use crate::theme::{card_frame, pill, subtle_frame, Palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvTab {
    Socd,
    Rs,
    Dks,
    ModTap,
    Toggle,
}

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
            pair_key1: 49, // A
            pair_key2: 51, // D
            socd_mode: 3,  // Last input wins
            dks_target_key: 64,
            dks_draft: DksSlot::default(),
            mt_target_key: 48, // Caps
            mt_hold: 0xE0,     // L-Ctrl
            mt_tap: 0x29,      // Esc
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
        // Left: Editor
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(lang.t("Advanced Keys Studio", "Расширенные функции клавиш"))
                        .strong()
                        .size(14.5),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let col = if entries.len() >= MAX_ADVANCED { p.danger } else { p.accent };
                    pill(ui, &format!("{}/{}", entries.len(), MAX_ADVANCED), col);
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (tab, label) in [
                    (AdvTab::Socd, "SOCD / Snap Tap"),
                    (AdvTab::Rs, "Rappy Snappy"),
                    (AdvTab::Dks, "DKS"),
                    (AdvTab::ModTap, "Mod-Tap"),
                    (AdvTab::Toggle, "Toggle"),
                ] {
                    let active = state.tab == tab;
                    let btn = egui::Button::new(
                        egui::RichText::new(label).color(if active { p.accent_text } else { p.text }),
                    )
                    .fill(if active { p.accent } else { p.card_alt });
                    if ui.add(btn).clicked() {
                        state.tab = tab;
                    }
                }
            });
            ui.separator();

            match state.tab {
                AdvTab::Socd | AdvTab::Rs => {
                    let is_socd = state.tab == AdvTab::Socd;
                    ui.label(
                        egui::RichText::new(if is_socd {
                            lang.t(
                                "Decides output when two opposing keys are pressed together (written to both keys).",
                                "Определяет поведение при одновременном нажатии двух встречных клавиш (записывается на обе).",
                            )
                        } else {
                            lang.t(
                                "Watches two keys and sends whichever one is pressed deeper.",
                                "Отслеживает две клавиши и активирует ту, которая нажата глубже.",
                            )
                        })
                        .size(11.5)
                        .color(p.text_muted),
                    );
                    ui.add_space(6.0);
                    if selected.len() == 2 {
                        let pair: Vec<u8> = selected.iter().copied().collect();
                        if ui.small_button(lang.t("Use 2 selected keys from keyboard", "Взять 2 выбранные клавиши")).clicked() {
                            state.pair_key1 = pair[0];
                            state.pair_key2 = pair[1];
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Key 1:", "Клавиша 1:"));
                        physical_key_combo(ui, "adv_k1", &mut state.pair_key1);
                        ui.add_space(12.0);
                        ui.label(lang.t("Key 2:", "Клавиша 2:"));
                        physical_key_combo(ui, "adv_k2", &mut state.pair_key2);
                    });
                    if is_socd {
                        ui.add_space(6.0);
                        for (val, en, ru) in [
                            (3u8, "Last input wins (recommended)", "Последнее нажатие (рекомендуется)"),
                            (1u8, "Key 1 priority", "Приоритет клавиши 1"),
                            (2u8, "Key 2 priority", "Приоритет клавиши 2"),
                            (4u8, "Neutral (neither fires)", "Нейтраль (обе гасятся)"),
                        ] {
                            ui.radio_value(&mut state.socd_mode, val, lang.t(en, ru));
                        }
                    }
                    ui.add_space(8.0);
                    let valid = state.pair_key1 != state.pair_key2;
                    if ui.add_enabled(valid, egui::Button::new(egui::RichText::new(lang.t("Save Pair", "Сохранить пару")).color(p.accent_text).strong()).fill(p.accent)).clicked() {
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
                    ui.label(
                        egui::RichText::new(lang.t(
                            "Bind up to 4 actions triggered at different press & release depths (0.1 mm steps).",
                            "До 4 действий на одной клавише на разных глубинах нажатия и отпускания (шаг 0.1 мм).",
                        ))
                        .size(11.5)
                        .color(p.text_muted),
                    );
                    if let Some(&first) = selected.iter().next() {
                        if ui.small_button(format!("{}: {}", lang.t("Use selected key", "Взять выбранную"), layout::key_label(first))).clicked() {
                            state.dks_target_key = first;
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Physical key:", "Клавиша:"));
                        physical_key_combo(ui, "dks_phys", &mut state.dks_target_key);
                    });
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(lang.t("Trigger points (mm):", "Точки срабатывания (мм):")).size(12.0));
                    let stage_labels = [
                        lang.t("Press ↓", "Нажатие ↓"),
                        lang.t("Bottom", "Дно"),
                        lang.t("Lift ↑", "Подъём ↑"),
                        lang.t("Release", "Отпуск"),
                    ];
                    ui.horizontal(|ui| {
                        for i in 0..4 {
                            let mut v = state.dks_draft.points[i] as f32 / 10.0;
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(stage_labels[i]).size(10.5).color(p.text_muted));
                                if ui.add(egui::DragValue::new(&mut v).range(0.1..=(max_dmm as f32 / 10.0)).speed(0.1).suffix(" mm")).changed() {
                                    state.dks_draft.points[i] = (v * 10.0).round() as u8;
                                }
                            });
                        }
                    });
                    ui.add_space(6.0);
                    egui::Grid::new("dks_matrix").spacing([8.0, 6.0]).show(ui, |ui| {
                        ui.label("");
                        for lbl in stage_labels {
                            ui.label(egui::RichText::new(lbl).size(10.5).color(p.text_muted));
                        }
                        ui.end_row();
                        for m in 0..4 {
                            hid_combo(ui, &format!("dks_k_{m}"), &mut state.dks_draft.keys[m]);
                            for j in 0..4 {
                                let act = &mut state.dks_draft.actions[m][j];
                                let (txt, col) = match *act {
                                    DksAction::None => ("—", p.card_alt),
                                    DksAction::Tap => ("TAP", egui::Color32::from_rgb(56, 214, 138)),
                                    DksAction::Hold => ("HOLD", p.accent),
                                };
                                let btn = egui::Button::new(egui::RichText::new(txt).size(10.5).strong())
                                    .fill(col)
                                    .min_size(egui::vec2(52.0, 24.0));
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
                    if ui.button(egui::RichText::new(lang.t("Save DKS Binding", "Сохранить DKS")).color(p.accent_text).strong()).clicked() {
                        clear_advanced(&mut dump.keys, &mut dump.dks, &[state.dks_target_key]);
                        if let Some(slot) = free_dks_slot(&dump.dks) {
                            set_dks_slot(&mut dump.dks, slot, Some(&state.dks_draft), max_dmm);
                            set_binding(&mut dump.keys, state.dks_target_key, &Binding::Dks { slot });
                            *dirty = true;
                        }
                    }
                }
                AdvTab::ModTap => {
                    ui.label(
                        egui::RichText::new(lang.t("Tap sends one key; holding past timeout sends another.", "Короткое нажатие — одна клавиша, удержание — другая."))
                            .size(11.5)
                            .color(p.text_muted),
                    );
                    if let Some(&first) = selected.iter().next() {
                        if ui.small_button(format!("{}: {}", lang.t("Use selected", "Выбранная"), layout::key_label(first))).clicked() {
                            state.mt_target_key = first;
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Physical key:", "Клавиша:"));
                        physical_key_combo(ui, "mt_phys", &mut state.mt_target_key);
                    });
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Hold key:", "Удержание:"));
                        hid_combo(ui, "mt_hold", &mut state.mt_hold);
                        ui.label(lang.t("Tap key:", "Тап:"));
                        hid_combo(ui, "mt_tap", &mut state.mt_tap);
                    });
                    ui.add(egui::Slider::new(&mut state.mt_ms, 10..=1000).step_by(10.0).text(lang.t("Hold delay (ms)", "Задержка (мс)")));
                    if ui.button(lang.t("Save Mod-Tap", "Сохранить Mod-Tap")).clicked() {
                        clear_advanced(&mut dump.keys, &mut dump.dks, &[state.mt_target_key]);
                        set_binding(
                            &mut dump.keys,
                            state.mt_target_key,
                            &Binding::ModTap { hold: state.mt_hold, tap: state.mt_tap, ms: state.mt_ms },
                        );
                        *dirty = true;
                    }
                }
                AdvTab::Toggle => {
                    ui.label(
                        egui::RichText::new(lang.t("Tap to latch the key held down or release it.", "Нажатие фиксирует клавишу зажатой или отпускает."))
                            .size(11.5)
                            .color(p.text_muted),
                    );
                    if let Some(&first) = selected.iter().next() {
                        if ui.small_button(format!("{}: {}", lang.t("Use selected", "Выбранная"), layout::key_label(first))).clicked() {
                            state.tgl_target_key = first;
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(lang.t("Physical key:", "Клавиша:"));
                        physical_key_combo(ui, "tgl_phys", &mut state.tgl_target_key);
                        ui.label(lang.t("Output key:", "Действие:"));
                        hid_combo(ui, "tgl_code", &mut state.tgl_code);
                    });
                    if ui.button(lang.t("Save Toggle", "Сохранить Toggle")).clicked() {
                        clear_advanced(&mut dump.keys, &mut dump.dks, &[state.tgl_target_key]);
                        set_binding(&mut dump.keys, state.tgl_target_key, &Binding::Toggle { code: state.tgl_code });
                        *dirty = true;
                    }
                }
            }
        });

        // Right: Active advanced bindings list
        card_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(lang.t("Active Advanced Bindings", "Активные расширенные привязки"))
                        .strong()
                        .size(14.5),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(
                        egui::RichText::new(lang.t("Apply to Keyboard", "Записать"))
                            .color(if *dirty { p.accent_text } else { p.text })
                            .strong(),
                    )
                    .fill(if *dirty { p.accent } else { p.card_alt });
                    if ui.add(btn).clicked() {
                        action = AdvAction::ApplyKeysAndDks;
                    }
                });
            });
            ui.add_space(6.0);
            if entries.is_empty() {
                ui.label(egui::RichText::new(lang.t("No advanced bindings configured yet.", "Расширенные привязки пока не заданы.")).color(p.text_muted));
            } else {
                egui::ScrollArea::vertical().id_salt("adv_active_scroll").max_height(260.0).show(ui, |ui| {
                    let mut remove_ids: Option<Vec<u8>> = None;
                    for e in &entries {
                        subtle_frame(p).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let keys_str = e.key_ids.iter().map(|&id| layout::key_label(id)).collect::<Vec<_>>().join(" ↔ ");
                                pill(ui, e.binding.badge_tag().unwrap_or("ADV"), p.accent);
                                ui.label(egui::RichText::new(keys_str).strong());
                                let desc = match &e.binding {
                                    Binding::Socd { mode, .. } => format!("mode {mode}"),
                                    Binding::Rs { .. } => "deepest wins".into(),
                                    Binding::Dks { slot } => format!("slot {slot}"),
                                    Binding::ModTap { hold, tap, ms } => format!("hold {} / tap {} ({ms}ms)", hid_name(*hold), hid_name(*tap)),
                                    Binding::Toggle { code } => hid_name(*code),
                                    _ => String::new(),
                                };
                                ui.label(egui::RichText::new(desc).size(11.5).color(p.text_muted));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button(lang.t("Delete", "Удалить")).clicked() {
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
        .width(88.0)
        .show_ui(ui, |ui| {
            for k in layout::KEYS {
                if k.hid == 0 {
                    continue;
                }
                ui.selectable_value(selected_id, k.id, format!("{} ({})", k.label, k.id));
            }
        });
}

fn hid_combo(ui: &mut egui::Ui, id: &str, code: &mut u8) {
    let label = if *code == 0 { "—".into() } else { hid_name(*code) };
    egui::ComboBox::from_id_salt(id)
        .selected_text(label)
        .width(92.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(code, 0, "—");
            for g in SINGLE_HID_GROUPS {
                for opt in g.keys {
                    ui.selectable_value(code, opt.code as u8, opt.label);
                }
            }
        });
}
