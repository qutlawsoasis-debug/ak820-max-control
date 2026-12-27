//! Profiles & automatic backups manager.

use chrono::Local;
use eframe::egui;

use crate::device::protocol::{binding_stats, decode_led, decode_settings, effect_def, RegionDump};
use crate::i18n::Lang;
use crate::storage::{self, BackupRecord, ProfileRecord};
use crate::theme::{row_frame, section_frame, Palette};
use crate::ui::widgets::{chip, divider, heading, primary_button};

pub struct ProfilesState {
    pub new_name: String,
    pub profiles: Vec<ProfileRecord>,
    pub backups: Vec<BackupRecord>,
    pub loaded: bool,
    pub message: Option<(bool, String)>,
}

impl Default for ProfilesState {
    fn default() -> Self {
        Self { new_name: String::new(), profiles: Vec::new(), backups: Vec::new(), loaded: false, message: None }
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
    if !state.loaded { state.refresh(); }

    if let Some((ok, msg)) = &state.message {
        ui.label(egui::RichText::new(msg).color(if *ok { p.green } else { p.red }).size(12.0));
        ui.add_space(4.0);
    }

    ui.columns(2, |cols| {
        section_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Profiles", "Профили"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if chip(ui, p, lang.t("Import", "Импорт"), false).clicked() {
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
                                            note: String::new(),
                                            dump,
                                            macro_names: vec![],
                                        };
                                        let _ = storage::save_profile(&rec);
                                        state.refresh();
                                        state.message = Some((true, format!("Imported {}", rec.name)));
                                    } else {
                                        state.message = Some((false, "Invalid JSON".into()));
                                    }
                                }
                                Err(e) => state.message = Some((false, e.to_string())),
                            }
                        }
                    }
                    if chip(ui, p, lang.t("Folder", "Папка"), false).clicked() {
                        let _ = storage::ensure_dirs();
                        storage::open_folder(&storage::profiles_dir());
                    }
                });
            });
            divider(ui, p);

            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut state.new_name).hint_text(lang.t("New profile name", "Название профиля")).desired_width(ui.available_width() - 120.0));
                if primary_button(ui, p, lang.t("Save current", "Сохранить"), true).clicked() {
                    let name = state.new_name.trim().to_string();
                    if !name.is_empty() {
                        let rec = ProfileRecord {
                            name: name.clone(),
                            created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            note: String::new(),
                            dump: current_dump.clone(),
                            macro_names: macro_names.to_vec(),
                        };
                        match storage::save_profile(&rec) {
                            Ok(_) => { state.new_name.clear(); state.refresh(); state.message = Some((true, format!("Saved '{name}'"))); }
                            Err(e) => state.message = Some((false, e.to_string())),
                        }
                    }
                }
            });
            ui.add_space(6.0);

            if state.profiles.is_empty() {
                ui.label(egui::RichText::new(lang.t("No saved profiles yet.", "Сохранённых профилей нет.")).color(p.text_muted).size(12.0));
            } else {
                let mut to_delete = None;
                egui::ScrollArea::vertical().id_salt("profiles_v2").max_height(460.0).show(ui, |ui| {
                    for rec in &state.profiles {
                        row_frame(p).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&rec.name).color(p.text));
                                    let led = decode_led(&rec.dump.led);
                                    let s = decode_settings(&rec.dump.settings);
                                    let stats = binding_stats(&rec.dump.keys);
                                    let extra = if stats.is_empty() {
                                        String::new()
                                    } else {
                                        format!(" · {}", stats.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(" "))
                                    };
                                    ui.label(egui::RichText::new(format!("{} · {}{extra}", s.polling_label(), effect_def(led.effect).name_en)).size(10.5).color(p.text_muted));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("×").clicked() { to_delete = Some(rec.name.clone()); }
                                    if chip(ui, p, lang.t("Export", "Экспорт"), false).clicked() {
                                        if let Some(path) = rfd::FileDialog::new().set_file_name(format!("{}.json", rec.name)).add_filter("JSON", &["json"]).save_file() {
                                            if let Ok(json) = serde_json::to_string_pretty(rec) { let _ = std::fs::write(path, json); }
                                        }
                                    }
                                    if primary_button(ui, p, lang.t("Apply", "Применить"), true).clicked() {
                                        action = ProfileAction::ApplyDump(rec.dump.clone(), rec.macro_names.clone());
                                    }
                                });
                            });
                        });
                    }
                });
                if let Some(name) = to_delete {
                    let _ = storage::delete_profile(&name);
                    state.refresh();
                }
            }
        });

        section_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Backups", "Резервные копии"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if chip(ui, p, lang.t("Refresh", "Обновить"), false).clicked() { state.refresh(); }
                    if chip(ui, p, lang.t("Folder", "Папка"), false).clicked() {
                        let _ = storage::ensure_dirs();
                        storage::open_folder(&storage::backups_dir());
                    }
                });
            });
            divider(ui, p);
            if state.backups.is_empty() {
                ui.label(egui::RichText::new(lang.t("Created automatically on connect, reset, and restore.", "Создаются автоматически при подключении, сбросах и восстановлении.")).color(p.text_muted).size(12.0));
            } else {
                egui::ScrollArea::vertical().id_salt("backups_v2").max_height(460.0).show(ui, |ui| {
                    for b in &state.backups {
                        row_frame(p).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&b.label).color(p.text));
                                    ui.label(egui::RichText::new(&b.created_at).size(10.5).color(p.text_muted));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if chip(ui, p, lang.t("Restore", "Восстановить"), false).clicked() {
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
