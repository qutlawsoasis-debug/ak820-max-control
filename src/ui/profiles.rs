//! Profiles & Automatic Backups manager with JSON import/export and region diff indicators.

use chrono::Local;
use eframe::egui;

use crate::device::protocol::{binding_stats, decode_led, decode_settings, effect_def, RegionDump};
use crate::i18n::Lang;
use crate::storage::{self, BackupRecord, ProfileRecord};
use crate::theme::{card_frame, pill, subtle_frame, Palette};

pub struct ProfilesState {
    pub new_name: String,
    pub new_note: String,
    pub profiles: Vec<ProfileRecord>,
    pub backups: Vec<BackupRecord>,
    pub loaded: bool,
    pub message: Option<(bool, String)>,
}

impl Default for ProfilesState {
    fn default() -> Self {
        Self {
            new_name: String::new(),
            new_note: String::new(),
            profiles: Vec::new(),
            backups: Vec::new(),
            loaded: false,
            message: None,
        }
    }
}

impl ProfilesState {
    pub fn refresh(&mut self) {
        self.profiles = storage::load_profiles();
        self.backups = storage::list_backups();
        self.loaded = true;
    }
}

pub enum ProfileAction {
    None,
    ApplyDump(RegionDump, Vec<String>),
}

pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut ProfilesState,
    current_dump: &RegionDump,
    macro_names: &[String],
) -> ProfileAction {
    let mut action = ProfileAction::None;
    if !state.loaded {
        state.refresh();
    }

    if let Some((ok, msg)) = &state.message {
        ui.label(egui::RichText::new(msg).color(if *ok { p.success } else { p.danger }).size(12.0));
    }

    ui.columns(2, |cols| {
        // Left: Saved host-side profiles
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Profiles", "Профили")).strong().size(14.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(lang.t("Import JSON", "Импорт JSON")).clicked() {
                        if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                            match std::fs::read_to_string(&path) {
                                Ok(txt) => {
                                    if let Ok(rec) = serde_json::from_str::<ProfileRecord>(&txt) {
                                        let _ = storage::save_profile(&rec);
                                        state.refresh();
                                        state.message = Some((true, format!("Imported {}", rec.name)));
                                    } else if let Ok(dump) = serde_json::from_str::<RegionDump>(&txt) {
                                        let rec = ProfileRecord {
                                            name: path.file_stem().and_then(|s| s.to_str()).unwrap_or("Imported").to_string(),
                                            created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                                            note: "Imported snapshot".into(),
                                            dump,
                                            macro_names: vec![],
                                        };
                                        let _ = storage::save_profile(&rec);
                                        state.refresh();
                                        state.message = Some((true, format!("Imported {}", rec.name)));
                                    } else {
                                        state.message = Some((false, "Invalid JSON format".into()));
                                    }
                                }
                                Err(e) => state.message = Some((false, e.to_string())),
                            }
                        }
                    }
                    if ui.small_button(lang.t("Open Folder", "Папка")).clicked() {
                        let _ = storage::ensure_dirs();
                        storage::open_folder(&storage::profiles_dir());
                    }
                });
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut state.new_name).hint_text(lang.t("Profile name (e.g. CS2)", "Имя профиля (напр. CS2)")).desired_width(170.0));
                if ui.button(egui::RichText::new(lang.t("Save Current", "Сохранить текущий")).color(p.accent_text).strong()).clicked() {
                    let name = state.new_name.trim().to_string();
                    if !name.is_empty() {
                        let rec = ProfileRecord {
                            name: name.clone(),
                            created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            note: state.new_note.trim().to_string(),
                            dump: current_dump.clone(),
                            macro_names: macro_names.to_vec(),
                        };
                        match storage::save_profile(&rec) {
                            Ok(_) => {
                                state.new_name.clear();
                                state.new_note.clear();
                                state.refresh();
                                state.message = Some((true, format!("Saved profile '{name}'")));
                            }
                            Err(e) => state.message = Some((false, e.to_string())),
                        }
                    }
                }
            });
            ui.add_space(6.0);

            if state.profiles.is_empty() {
                ui.label(egui::RichText::new(lang.t("No saved profiles yet. Profiles store keys, RT, DKS, RGB, macros, and settings.", "Сохранённых профилей пока нет. Профиль хранит раскладку, RT, DKS, RGB, макросы и настройки.")).color(p.text_muted).size(12.0));
            } else {
                let mut to_delete: Option<String> = None;
                egui::ScrollArea::vertical().id_salt("profiles_list_scroll").max_height(320.0).show(ui, |ui| {
                    for rec in &state.profiles {
                        subtle_frame(p).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&rec.name).strong().size(13.0));
                                let led = decode_led(&rec.dump.led);
                                let s = decode_settings(&rec.dump.settings);
                                pill(ui, s.polling_label(), p.accent);
                                ui.label(egui::RichText::new(effect_def(led.effect).name_en).size(11.0).color(p.text_muted));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("×").clicked() {
                                        to_delete = Some(rec.name.clone());
                                    }
                                    if ui.small_button(lang.t("Export", "Экспорт")).clicked() {
                                        if let Some(path) = rfd::FileDialog::new()
                                            .set_file_name(format!("{}.json", rec.name))
                                            .add_filter("JSON", &["json"])
                                            .save_file()
                                        {
                                            if let Ok(json) = serde_json::to_string_pretty(rec) {
                                                let _ = std::fs::write(path, json);
                                            }
                                        }
                                    }
                                    if ui.add(egui::Button::new(egui::RichText::new(lang.t("Apply", "Применить")).color(p.accent_text).strong()).fill(p.accent)).clicked() {
                                        action = ProfileAction::ApplyDump(rec.dump.clone(), rec.macro_names.clone());
                                    }
                                });
                            });
                            let stats = binding_stats(&rec.dump.keys);
                            let summary = if stats.is_empty() {
                                rec.created_at.clone()
                            } else {
                                let tags = stats.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(" ");
                                format!("{}  ·  {tags}", rec.created_at)
                            };
                            ui.label(egui::RichText::new(summary).size(10.5).color(p.text_muted));
                        });
                    }
                });
                if let Some(name) = to_delete {
                    let _ = storage::delete_profile(&name);
                    state.refresh();
                }
            }
        });

        // Right: Automatic Backups
        card_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang.t("Automatic Backups", "Резервные копии")).strong().size(14.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(lang.t("Refresh", "Обновить")).clicked() {
                        state.refresh();
                    }
                    if ui.small_button(lang.t("Open Folder", "Папка")).clicked() {
                        let _ = storage::ensure_dirs();
                        storage::open_folder(&storage::backups_dir());
                    }
                });
            });
            ui.separator();

            if state.backups.is_empty() {
                ui.label(egui::RichText::new(lang.t("Backups are created automatically on first connect, resets, and restores.", "Бэкапы создаются автоматически при первом подключении, сбросах и восстановлениях.")).color(p.text_muted).size(12.0));
            } else {
                egui::ScrollArea::vertical().id_salt("backups_list_scroll").max_height(350.0).show(ui, |ui| {
                    for b in &state.backups {
                        subtle_frame(p).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&b.label).strong().size(12.5));
                                    ui.label(egui::RichText::new(&b.created_at).size(10.5).color(p.text_muted));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button(lang.t("Restore", "Восстановить")).clicked() {
                                        match storage::load_backup(&b.path) {
                                            Ok(dump) => action = ProfileAction::ApplyDump(dump, vec![]),
                                            Err(e) => state.message = Some((false, e.to_string())),
                                        }
                                    }
                                });
                            });
                        });
                    }
                });
            }
        });
    });

    action
}
