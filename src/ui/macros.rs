//! Macro Studio: up to 100 macros, exact device memory meter, live Win32 keyboard/mouse recorder,
//! step-by-step editor, delay tools, and direct key binding.

use std::collections::{BTreeSet, HashMap};
use std::time::Instant;

use eframe::egui;

use crate::device::keycodes::{hid_name, mouse_name, SINGLE_HID_GROUPS};
use crate::device::layout;
use crate::device::protocol::{
    decode_macros, encode_macros, macro_bytes_used, remap_macro_bindings, set_binding, Binding,
    MacroEvent, RegionDump, MACRO_MAX, MACRO_REGION_SIZE,
};
use crate::i18n::Lang;
use crate::theme::{card_frame, pill, subtle_frame, Palette};

pub struct MacroState {
    pub selected: usize,
    pub recording: bool,
    pub last_evt_time: Option<Instant>,
    pub prev_vk_states: HashMap<i32, bool>,
    pub draft_macros: Vec<Vec<MacroEvent>>,
    pub loaded_from_dump: bool,
    pub add_code: u8,
    pub add_mouse: bool,
    pub add_delay: u16,
    pub norm_delay: u16,
    pub bind_mode: u8,
    pub bind_repeat: u8,
    pub status_err: Option<String>,
}

impl Default for MacroState {
    fn default() -> Self {
        Self {
            selected: 0,
            recording: false,
            last_evt_time: None,
            prev_vk_states: HashMap::new(),
            draft_macros: Vec::new(),
            loaded_from_dump: false,
            add_code: 0x04,
            add_mouse: false,
            add_delay: 25,
            norm_delay: 15,
            bind_mode: 0,
            bind_repeat: 2,
            status_err: None,
        }
    }
}

impl MacroState {
    pub fn sync_from_dump(&mut self, dump: &RegionDump, names: &mut Vec<String>) {
        self.draft_macros = decode_macros(&dump.macros);
        self.loaded_from_dump = true;
        while names.len() < self.draft_macros.len() {
            names.push(format!("Macro #{}", names.len() + 1));
        }
        if self.selected >= self.draft_macros.len() && !self.draft_macros.is_empty() {
            self.selected = self.draft_macros.len() - 1;
        }
    }

    pub fn poll_recorder(&mut self) {
        if !self.recording {
            return;
        }
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
            let now = Instant::now();
            for &(vk, hid, is_mouse) in crate::device::keycodes::vk_poll_list() {
                let down = unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 };
                let prev = self.prev_vk_states.insert(vk, down).unwrap_or(false);
                if down != prev {
                    let delay = self
                        .last_evt_time
                        .map(|t| now.duration_since(t).as_millis().min(5000) as u16)
                        .unwrap_or(0);
                    if let Some(m) = self.draft_macros.get_mut(self.selected) {
                        if let Some(last) = m.last_mut() {
                            last.delay = delay;
                        }
                        m.push(MacroEvent { code: hid, down, mouse: is_mouse, delay: 0 });
                    }
                    self.last_evt_time = Some(now);
                }
            }
        }
    }
}

pub enum MacroAction {
    None,
    ApplyMacrosAndKeys,
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut MacroState,
    dump: &mut RegionDump,
    macro_names: &mut Vec<String>,
    selected_keys: &BTreeSet<u8>,
    macro_capacity: usize,
    dirty: &mut bool,
    keys_dirty: &mut bool,
) -> MacroAction {
    let mut action = MacroAction::None;
    if !state.loaded_from_dump {
        state.sync_from_dump(dump, macro_names);
    }
    state.poll_recorder();

    let cap = macro_capacity.min(MACRO_REGION_SIZE).max(512);
    let used = macro_bytes_used(&state.draft_macros);
    let frac = (used as f32 / cap as f32).clamp(0.0, 1.0);

    // Top memory bar
    card_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(lang.t("Macro Studio", "Редактор макросов")).strong().size(14.5));
            ui.add_space(8.0);
            ui.add(
                egui::ProgressBar::new(frac)
                    .desired_width(150.0),
            );
            ui.label(egui::RichText::new(format!("{used} / {cap} B")).monospace().size(11.5).color(p.text_muted));
            pill(ui, &format!("{}/{}", state.draft_macros.len(), MACRO_MAX), p.accent);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn = egui::Button::new(
                    egui::RichText::new(lang.t("Save to Keyboard", "Записать макросы"))
                        .color(if *dirty { p.accent_text } else { p.text })
                        .strong(),
                )
                .fill(if *dirty { p.accent } else { p.card_alt });
                if ui.add(btn).clicked() {
                    match encode_macros(&state.draft_macros, cap) {
                        Ok(encoded) => {
                            dump.macros = encoded;
                            state.status_err = None;
                            action = MacroAction::ApplyMacrosAndKeys;
                        }
                        Err(e) => {
                            state.status_err = Some(e.to_string());
                        }
                    }
                }
                if *dirty {
                    pill(ui, lang.t("Unsaved", "Не сохранено"), p.warning);
                }
            });
        });
        if let Some(err) = &state.status_err {
            ui.label(egui::RichText::new(err).color(p.danger).size(12.0));
        }
    });

    ui.add_space(6.0);

    ui.columns(3, |cols| {
        // Left: Macro list
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Macros", "Список")).strong());
                if ui.small_button(lang.t("+ New", "+ Новый")).clicked() && state.draft_macros.len() < MACRO_MAX {
                    state.draft_macros.push(Vec::new());
                    let idx = state.draft_macros.len();
                    macro_names.push(format!("Macro #{idx}"));
                    state.selected = idx - 1;
                    *dirty = true;
                }
            });
            ui.add_space(4.0);
            let mut delete_idx: Option<usize> = None;
            egui::ScrollArea::vertical().id_salt("macro_list_scroll").max_height(350.0).show(ui, |ui| {
                for i in 0..state.draft_macros.len() {
                    let name = macro_names
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| format!("Macro #{}", i + 1));
                    let count = state.draft_macros[i].len();
                    let active = state.selected == i;
                    ui.horizontal(|ui| {
                        if ui.selectable_label(active, format!("M{}  {name} ({count})", i + 1)).clicked() {
                            state.recording = false;
                            state.selected = i;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                delete_idx = Some(i);
                            }
                        });
                    });
                }
            });
            if let Some(idx) = delete_idx {
                state.recording = false;
                state.draft_macros.remove(idx);
                if idx < macro_names.len() {
                    macro_names.remove(idx);
                }
                remap_macro_bindings(&mut dump.keys, |m| {
                    let mi = m as usize;
                    if mi == idx {
                        None
                    } else if mi > idx {
                        Some((mi - 1) as u8)
                    } else {
                        Some(m)
                    }
                });
                if state.selected >= state.draft_macros.len() && !state.draft_macros.is_empty() {
                    state.selected = state.draft_macros.len() - 1;
                }
                *dirty = true;
                *keys_dirty = true;
            }
        });

        // Middle + Right combined via two cards
        card_frame(p).show(&mut cols[1], |ui| {
            let Some(events) = state.draft_macros.get_mut(state.selected) else {
                ui.label(egui::RichText::new(lang.t("Create or select a macro.", "Создайте или выберите макрос.")).color(p.text_muted));
                return;
            };
            while macro_names.len() <= state.selected {
                macro_names.push(format!("Macro #{}", macro_names.len() + 1));
            }
            ui.horizontal(|ui| {
                ui.label(lang.t("Name:", "Имя:"));
                ui.text_edit_singleline(&mut macro_names[state.selected]);
            });
            ui.horizontal_wrapped(|ui| {
                let rec_label = if state.recording {
                    lang.t("Stop Recording", "Стоп запись")
                } else {
                    lang.t("Record Live", "Записать вживую")
                };
                let rec_btn = egui::Button::new(rec_label).fill(if state.recording { p.danger } else { p.card_alt });
                if ui.add(rec_btn).clicked() {
                    state.recording = !state.recording;
                    state.last_evt_time = None;
                    state.prev_vk_states.clear();
                    if state.recording {
                        // Seed currently pressed keys so release doesn't sneak in as first event
                        #[cfg(windows)]
                        {
                            use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
                            for &(vk, _, _) in crate::device::keycodes::vk_poll_list() {
                                let down = unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 };
                                state.prev_vk_states.insert(vk, down);
                            }
                        }
                    } else {
                        *dirty = true;
                    }
                }
                if ui.small_button(lang.t("Clear Steps", "Очистить")).clicked() {
                    events.clear();
                    *dirty = true;
                }
            });
            if state.recording {
                ui.label(
                    egui::RichText::new(lang.t(
                        "Recording keyboard & mouse globally. Click Stop Recording when done.",
                        "Идёт глобальная запись клавиш и мыши. Нажмите «Стоп запись» по завершении.",
                    ))
                    .size(11.0)
                    .color(p.danger),
                );
            }

            ui.separator();
            ui.label(egui::RichText::new(lang.t("Add Event Manually:", "Добавить шаг вручную:")).size(12.0));
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut state.add_mouse, lang.t("Mouse", "Мышь"));
                if state.add_mouse {
                    egui::ComboBox::from_id_salt("mac_mouse")
                        .selected_text(mouse_name(state.add_code))
                        .show_ui(ui, |ui| {
                            for (m, lbl) in [(1u8, "LMB"), (2, "RMB"), (4, "MMB"), (8, "M4"), (16, "M5")] {
                                ui.selectable_value(&mut state.add_code, m, lbl);
                            }
                        });
                } else {
                    egui::ComboBox::from_id_salt("mac_key")
                        .selected_text(hid_name(state.add_code))
                        .width(85.0)
                        .show_ui(ui, |ui| {
                            for g in SINGLE_HID_GROUPS {
                                for k in g.keys {
                                    ui.selectable_value(&mut state.add_code, k.code as u8, k.label);
                                }
                            }
                        });
                }
                ui.add(egui::DragValue::new(&mut state.add_delay).range(0..=5000).suffix(" ms"));
                if ui.small_button(lang.t("+ Tap", "+ Нажать")).clicked() {
                    events.push(MacroEvent { code: state.add_code, down: true, mouse: state.add_mouse, delay: state.add_delay });
                    events.push(MacroEvent { code: state.add_code, down: false, mouse: state.add_mouse, delay: state.add_delay });
                    *dirty = true;
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(lang.t("Normalize delay:", "Фикс. задержка:"));
                ui.add(egui::DragValue::new(&mut state.norm_delay).range(0..=1000).suffix(" ms"));
                if ui.small_button(lang.t("Apply All", "Ко всем")).clicked() {
                    for e in events.iter_mut() {
                        e.delay = state.norm_delay;
                    }
                    *dirty = true;
                }
            });

            ui.separator();
            // Bind to currently selected key
            ui.label(egui::RichText::new(lang.t("Bind to Selected Key:", "Привязать к клавише:")).size(12.0));
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("mac_bind_mode")
                    .selected_text(match state.bind_mode {
                        0 => lang.t("Once", "1 раз"),
                        1 => lang.t("Repeat N", "Повтор N"),
                        _ => lang.t("Toggle", "Повтор до нажатия"),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut state.bind_mode, 0, lang.t("Once", "1 раз"));
                        ui.selectable_value(&mut state.bind_mode, 1, lang.t("Repeat N", "Повтор N"));
                        ui.selectable_value(&mut state.bind_mode, 2, lang.t("Toggle", "Повтор до нажатия"));
                    });
                if state.bind_mode == 1 {
                    ui.add(egui::DragValue::new(&mut state.bind_repeat).range(1..=255));
                }
                let can_bind = !selected_keys.is_empty();
                let bind_label = if let Some(&k) = selected_keys.iter().next() {
                    format!("{} {}", lang.t("Bind to", "Назначить на"), layout::key_label(k))
                } else {
                    lang.t("Select a key first", "Выберите клавишу").to_string()
                };
                if ui.add_enabled(can_bind, egui::Button::new(bind_label)).clicked() {
                    for &id in selected_keys {
                        set_binding(
                            &mut dump.keys,
                            id,
                            &Binding::Macro {
                                index: state.selected as u8,
                                mode: state.bind_mode,
                                repeat: state.bind_repeat,
                            },
                        );
                    }
                    *keys_dirty = true;
                }
            });
        });

        card_frame(p).show(&mut cols[2], |ui| {
            ui.label(egui::RichText::new(lang.t("Event Timeline", "Шаги макроса")).strong());
            let Some(events) = state.draft_macros.get_mut(state.selected) else {
                return;
            };
            let mut remove_idx: Option<usize> = None;
            egui::ScrollArea::vertical().id_salt("macro_events_scroll").max_height(350.0).show(ui, |ui| {
                for (i, e) in events.iter_mut().enumerate() {
                    subtle_frame(p).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let label = if e.mouse { mouse_name(e.code) } else { hid_name(e.code) };
                            let dir = if e.down { "↓" } else { "↑" };
                            let col = if e.down { p.accent } else { p.text_muted };
                            ui.label(egui::RichText::new(format!("{i:>2}. {dir} {label}")).monospace().color(col));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("×").clicked() {
                                    remove_idx = Some(i);
                                }
                                if ui.add(egui::DragValue::new(&mut e.delay).range(0..=65535).suffix("ms")).changed() {
                                    *dirty = true;
                                }
                            });
                        });
                    });
                }
            });
            if let Some(i) = remove_idx {
                events.remove(i);
                *dirty = true;
            }
        });
    });

    action
}
