//! Macro Studio — clean matte 3-column editor with live Win32 recorder.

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
use crate::theme::{row_frame, section_frame, Palette};
use crate::ui::widgets::{chip, divider, heading, primary_button};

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
        if !self.recording { return; }
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
            let now = Instant::now();
            for &(vk, hid, is_mouse) in crate::device::keycodes::vk_poll_list() {
                let down = unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 };
                let prev = self.prev_vk_states.insert(vk, down).unwrap_or(false);
                if down != prev {
                    let delay = self.last_evt_time.map(|t| now.duration_since(t).as_millis().min(5000) as u16).unwrap_or(0);
                    if let Some(m) = self.draft_macros.get_mut(self.selected) {
                        if let Some(last) = m.last_mut() { last.delay = delay; }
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

    section_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            heading(ui, p, lang.t("Macros", "Макросы"));
            ui.add_space(12.0);
            let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(140.0, 6.0), egui::Sense::hover());
            ui.painter().rect_filled(bar_rect, egui::CornerRadius::same(3), p.surface_raised);
            let fill_w = (bar_rect.width() * frac).max(if used > 0 { 4.0 } else { 0.0 });
            ui.painter().rect_filled(
                egui::Rect::from_min_size(bar_rect.min, egui::vec2(fill_w, bar_rect.height())),
                egui::CornerRadius::same(3),
                if frac > 0.85 { p.amber } else { p.accent },
            );
            ui.label(egui::RichText::new(format!("{used} / {cap} B  ·  {}/{}", state.draft_macros.len(), MACRO_MAX)).font(egui::FontId::monospace(11.5)).color(p.text_muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let lbl = if *dirty { lang.t("Save macros", "Сохранить") } else { lang.t("Saved", "Сохранено") };
                if primary_button(ui, p, lbl, *dirty).clicked() {
                    match encode_macros(&state.draft_macros, cap) {
                        Ok(encoded) => { dump.macros = encoded; state.status_err = None; action = MacroAction::ApplyMacrosAndKeys; }
                        Err(e) => state.status_err = Some(e.to_string()),
                    }
                }
            });
        });
        if let Some(err) = &state.status_err {
            ui.label(egui::RichText::new(err).color(p.red).size(11.5));
        }
    });

    ui.add_space(8.0);

    ui.columns(3, |cols| {
        section_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("List", "Список"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if chip(ui, p, lang.t("+ New", "+ Создать"), false).clicked() && state.draft_macros.len() < MACRO_MAX {
                        state.draft_macros.push(Vec::new());
                        let idx = state.draft_macros.len();
                        macro_names.push(format!("Macro #{idx}"));
                        state.selected = idx - 1;
                        *dirty = true;
                    }
                });
            });
            divider(ui, p);
            let mut delete_idx = None;
            egui::ScrollArea::vertical().id_salt("macro_list_v2").max_height(460.0).show(ui, |ui| {
                for i in 0..state.draft_macros.len() {
                    let name = macro_names.get(i).cloned().unwrap_or_else(|| format!("Macro #{}", i + 1));
                    let count = state.draft_macros[i].len();
                    ui.horizontal(|ui| {
                        if ui.selectable_label(state.selected == i, format!("M{}  {name} ({count})", i + 1)).clicked() {
                            state.recording = false;
                            state.selected = i;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() { delete_idx = Some(i); }
                        });
                    });
                }
            });
            if let Some(idx) = delete_idx {
                state.recording = false;
                state.draft_macros.remove(idx);
                if idx < macro_names.len() { macro_names.remove(idx); }
                remap_macro_bindings(&mut dump.keys, |m| {
                    let mi = m as usize;
                    if mi == idx { None } else if mi > idx { Some((mi - 1) as u8) } else { Some(m) }
                });
                if state.selected >= state.draft_macros.len() && !state.draft_macros.is_empty() {
                    state.selected = state.draft_macros.len() - 1;
                }
                *dirty = true;
                *keys_dirty = true;
            }
        });

        section_frame(p).show(&mut cols[1], |ui| {
            let Some(events) = state.draft_macros.get_mut(state.selected) else {
                ui.label(egui::RichText::new(lang.t("Create or select a macro.", "Создайте или выберите макрос.")).color(p.text_muted));
                return;
            };
            while macro_names.len() <= state.selected {
                macro_names.push(format!("Macro #{}", macro_names.len() + 1));
            }
            ui.label(egui::RichText::new(lang.t("Name", "Название")).size(11.5).color(p.text_muted));
            ui.add(egui::TextEdit::singleline(&mut macro_names[state.selected]).desired_width(f32::INFINITY));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let rec_lbl = if state.recording { lang.t("Stop recording", "Остановить") } else { lang.t("Record", "Записать") };
                if primary_button(ui, p, rec_lbl, state.recording).clicked() {
                    state.recording = !state.recording;
                    state.last_evt_time = None;
                    state.prev_vk_states.clear();
                    if state.recording {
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
                if chip(ui, p, lang.t("Clear", "Очистить"), false).clicked() {
                    events.clear();
                    *dirty = true;
                }
            });

            divider(ui, p);
            ui.label(egui::RichText::new(lang.t("Insert key / mouse tap", "Добавить шаг")).size(11.5).color(p.text_muted));
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut state.add_mouse, lang.t("Mouse", "Мышь"));
                if state.add_mouse {
                    egui::ComboBox::from_id_salt("mac_mouse_v2").selected_text(mouse_name(state.add_code)).show_ui(ui, |ui| {
                        for (m, lbl) in [(1u8, "LMB"), (2, "RMB"), (4, "MMB"), (8, "M4"), (16, "M5")] {
                            ui.selectable_value(&mut state.add_code, m, lbl);
                        }
                    });
                } else {
                    egui::ComboBox::from_id_salt("mac_key_v2").selected_text(hid_name(state.add_code)).width(84.0).show_ui(ui, |ui| {
                        for g in SINGLE_HID_GROUPS {
                            for k in g.keys { ui.selectable_value(&mut state.add_code, k.code as u8, k.label); }
                        }
                    });
                }
                ui.add(egui::DragValue::new(&mut state.add_delay).range(0..=5000).suffix(" ms"));
                if chip(ui, p, "+ Tap", false).clicked() {
                    events.push(MacroEvent { code: state.add_code, down: true, mouse: state.add_mouse, delay: state.add_delay });
                    events.push(MacroEvent { code: state.add_code, down: false, mouse: state.add_mouse, delay: state.add_delay });
                    *dirty = true;
                }
            });

            divider(ui, p);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Uniform delay", "Единая пауза")).size(11.5).color(p.text_muted));
                ui.add(egui::DragValue::new(&mut state.norm_delay).range(0..=1000).suffix(" ms"));
                if chip(ui, p, lang.t("Apply", "Применить"), false).clicked() {
                    for e in events.iter_mut() { e.delay = state.norm_delay; }
                    *dirty = true;
                }
            });

            divider(ui, p);
            ui.label(egui::RichText::new(lang.t("Bind to selected key", "Назначить на клавишу")).size(11.5).color(p.text_muted));
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("mac_bind_v2")
                    .selected_text(match state.bind_mode {
                        0 => lang.t("Once", "1 раз"),
                        1 => lang.t("Repeat N", "Повтор N"),
                        _ => lang.t("Toggle", "Переключатель"),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut state.bind_mode, 0, lang.t("Once", "1 раз"));
                        ui.selectable_value(&mut state.bind_mode, 1, lang.t("Repeat N", "Повтор N"));
                        ui.selectable_value(&mut state.bind_mode, 2, lang.t("Toggle", "Переключатель"));
                    });
                if state.bind_mode == 1 {
                    ui.add(egui::DragValue::new(&mut state.bind_repeat).range(1..=255));
                }
                let can_bind = !selected_keys.is_empty();
                let lbl = selected_keys.iter().next().map(|&k| format!("{} {}", lang.t("Bind", "На"), layout::key_label(k))).unwrap_or_else(|| lang.t("No key", "Нет клавиши").into());
                if ui.add_enabled_ui(can_bind, |ui| chip(ui, p, &lbl, false)).inner.clicked() {
                    for &id in selected_keys {
                        set_binding(&mut dump.keys, id, &Binding::Macro { index: state.selected as u8, mode: state.bind_mode, repeat: state.bind_repeat });
                    }
                    *keys_dirty = true;
                }
            });
        });

        section_frame(p).show(&mut cols[2], |ui| {
            heading(ui, p, lang.t("Steps", "Шаги"));
            divider(ui, p);
            let Some(events) = state.draft_macros.get_mut(state.selected) else { return; };
            let mut remove_idx = None;
            egui::ScrollArea::vertical().id_salt("macro_events_v2").max_height(460.0).show(ui, |ui| {
                for (i, e) in events.iter_mut().enumerate() {
                    row_frame(p).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let label = if e.mouse { mouse_name(e.code) } else { hid_name(e.code) };
                            let col = if e.down { p.accent } else { p.text_muted };
                            ui.label(egui::RichText::new(format!("{i:>2}  {} {label}", if e.down { "↓" } else { "↑" })).font(egui::FontId::monospace(12.0)).color(col));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("×").clicked() { remove_idx = Some(i); }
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
