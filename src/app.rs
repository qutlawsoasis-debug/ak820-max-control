//! Main eframe/egui application shell, navigation, worker event handling, and notifications.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2};

use crate::device::catalog::{self, RtLimits};
use crate::device::protocol::{decode_info, decode_settings, RegionDump, RegionKind, SensorSample};
use crate::device::transport::ConnectedDeviceMeta;
use crate::device::worker::{HidWorker, StreamMode, WorkerCmd, WorkerEvent};
use crate::storage::{self, AppConfig};
use crate::theme::{self, pill, Palette};
use crate::tray::{AppTray, TrayAction};
use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Performance,
    Keymap,
    Advanced,
    Macros,
    Lighting,
    Calibration,
    Profiles,
    Settings,
    Diagnostics,
}

impl NavTab {
    pub fn from_slug(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "keymap" | "keys" => NavTab::Keymap,
            "advanced" | "socd" | "dks" => NavTab::Advanced,
            "macros" | "macro" => NavTab::Macros,
            "lighting" | "rgb" | "led" => NavTab::Lighting,
            "calibration" | "calib" => NavTab::Calibration,
            "profiles" | "profile" => NavTab::Profiles,
            "settings" => NavTab::Settings,
            "diagnostics" | "diag" | "raw" => NavTab::Diagnostics,
            _ => NavTab::Performance,
        }
    }
}

struct Toast {
    text: String,
    color: Color32,
    until: Instant,
}

pub struct Ak820App {
    worker: HidWorker,
    cfg: AppConfig,
    tab: NavTab,
    meta: Option<ConnectedDeviceMeta>,
    dump: RegionDump,
    initial_dump: Option<RegionDump>,
    first_backup_done: bool,
    limits: RtLimits,
    selected: BTreeSet<u8>,
    sensors: HashMap<u8, SensorSample>,
    stream_mode: StreamMode,
    connected: bool,
    disconnect_reason: Option<String>,

    // Dirty flags per flash region
    rt_dirty: bool,
    keys_dirty: bool,
    fn_dirty: bool,
    dks_dirty: bool,
    led_dirty: bool,
    colors_dirty: bool,
    macros_dirty: bool,
    settings_dirty: bool,

    // Per-tab states
    perf_state: ui::performance::PerformanceState,
    keymap_state: ui::keymap::KeymapState,
    adv_state: ui::advanced::AdvancedState,
    macro_state: ui::macros::MacroState,
    light_state: ui::lighting::LightingState,
    calib_state: ui::calibration::CalibrationState,
    prof_state: ui::profiles::ProfilesState,
    set_state: ui::settings::SettingsState,
    diag_state: ui::diagnostics::DiagnosticsState,

    toast: Option<Toast>,
    tray: Option<AppTray>,
    allow_close: bool,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    screenshot_sent: bool,
}

impl Ak820App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        start_demo: bool,
        initial_tab: NavTab,
        screenshot_path: Option<PathBuf>,
        lang_override: Option<crate::i18n::Lang>,
        auto_stream: bool,
    ) -> Self {
        let mut cfg = storage::load_config();
        if start_demo {
            cfg.start_in_demo = true;
        }
        if let Some(l) = lang_override {
            cfg.lang = l;
        }
        theme::install_fonts(&cc.egui_ctx);
        theme::apply_theme(&cc.egui_ctx, cfg.theme);

        let demo_mode = start_demo;
        let worker = HidWorker::spawn(demo_mode);
        if auto_stream {
            let mode = if initial_tab == NavTab::Calibration {
                StreamMode::Calibration
            } else {
                StreamMode::Simulation
            };
            worker.send(WorkerCmd::SetStreamMode { mode, save_calibration: false });
        }
        let mut selected = BTreeSet::new();
        selected.insert(34); // W selected by default

        let tray = if screenshot_path.is_none() {
            AppTray::try_create()
        } else {
            None
        };

        Self {
            worker,
            cfg,
            tab: initial_tab,
            meta: None,
            dump: RegionDump::demo(),
            initial_dump: None,
            first_backup_done: false,
            limits: RtLimits::default(),
            selected,
            sensors: HashMap::new(),
            stream_mode: StreamMode::Off,
            connected: false,
            disconnect_reason: None,
            rt_dirty: false,
            keys_dirty: false,
            fn_dirty: false,
            dks_dirty: false,
            led_dirty: false,
            colors_dirty: false,
            macros_dirty: false,
            settings_dirty: false,
            perf_state: Default::default(),
            keymap_state: Default::default(),
            adv_state: Default::default(),
            macro_state: Default::default(),
            light_state: Default::default(),
            calib_state: Default::default(),
            prof_state: Default::default(),
            set_state: Default::default(),
            diag_state: Default::default(),
            toast: None,
            tray,
            allow_close: false,
            screenshot_path,
            screenshot_frames: 0,
            screenshot_sent: false,
        }
    }

    fn show_toast(&mut self, text: impl Into<String>, color: Color32) {
        self.toast = Some(Toast {
            text: text.into(),
            color,
            until: Instant::now() + Duration::from_secs(4),
        });
    }

    fn clear_dirty_flags(&mut self) {
        self.rt_dirty = false;
        self.keys_dirty = false;
        self.fn_dirty = false;
        self.dks_dirty = false;
        self.led_dirty = false;
        self.colors_dirty = false;
        self.macros_dirty = false;
        self.settings_dirty = false;
    }

    fn backup_if_enabled(&mut self, label: &str) {
        if !self.cfg.auto_backup {
            return;
        }
        if let Some(m) = &self.meta {
            if !m.is_demo {
                if storage::create_backup(label, m.vid, m.pid, &self.dump).is_ok() {
                    self.prof_state.refresh();
                }
            }
        }
    }

    fn poll_worker(&mut self) {
        let p = Palette::for_mode(self.cfg.theme);
        while let Ok(evt) = self.worker.rx.try_recv() {
            match evt {
                WorkerEvent::Connected { meta, dump } => {
                    self.limits = catalog::find_by_vid_pid(meta.vid, meta.pid)
                        .map(|m| m.limits)
                        .unwrap_or_default();
                    let is_demo = meta.is_demo;
                    let model_name = meta.model_name.clone();
                    self.meta = Some(meta);
                    self.dump = dump.clone();
                    self.initial_dump = Some(dump);
                    self.connected = true;
                    self.disconnect_reason = None;
                    self.clear_dirty_flags();
                    self.macro_state.sync_from_dump(&self.dump, &mut self.cfg.macro_names);
                    if !is_demo && !self.first_backup_done {
                        self.first_backup_done = true;
                        self.backup_if_enabled("initial_connect");
                    }
                    self.show_toast(
                        format!("{}: {model_name}", self.cfg.lang.t("Connected", "Подключено")),
                        p.success,
                    );
                }
                WorkerEvent::Disconnected { reason } => {
                    self.connected = false;
                    self.meta = None;
                    self.stream_mode = StreamMode::Off;
                    self.disconnect_reason = reason;
                }
                WorkerEvent::AllRead(dump) => {
                    self.dump = dump.clone();
                    self.initial_dump = Some(dump);
                    self.clear_dirty_flags();
                    self.macro_state.sync_from_dump(&self.dump, &mut self.cfg.macro_names);
                    self.show_toast(self.cfg.lang.t("Reloaded from keyboard", "Данные перечитаны"), p.success);
                }
                WorkerEvent::RegionRead { kind, data } => {
                    *self.dump.get_mut(kind) = data;
                    self.show_toast(format!("{} {}", self.cfg.lang.t("Read", "Считано"), kind.name()), p.accent);
                }
                WorkerEvent::WriteDone { kind, ok, message } => {
                    if ok {
                        match kind {
                            RegionKind::Rt => self.rt_dirty = false,
                            RegionKind::Keys => self.keys_dirty = false,
                            RegionKind::FnLayer => self.fn_dirty = false,
                            RegionKind::Dks => self.dks_dirty = false,
                            RegionKind::Led => self.led_dirty = false,
                            RegionKind::Colors => self.colors_dirty = false,
                            RegionKind::Macros => self.macros_dirty = false,
                            RegionKind::Settings => self.settings_dirty = false,
                            _ => {}
                        }
                        self.show_toast(message, p.success);
                    } else {
                        self.show_toast(message, p.danger);
                    }
                }
                WorkerEvent::ProfileApplied { ok, message } => {
                    if ok {
                        self.clear_dirty_flags();
                        self.show_toast(message, p.success);
                    } else {
                        self.show_toast(message, p.danger);
                    }
                }
                WorkerEvent::ResetDone { ok, message, .. } => {
                    self.show_toast(message, if ok { p.success } else { p.danger });
                }
                WorkerEvent::StreamChanged(mode) => {
                    self.stream_mode = mode;
                }
                WorkerEvent::SensorBatch(batch) => {
                    self.calib_state.total_packets += batch.len() as u64;
                    for s in batch {
                        self.sensors.insert(s.key_id, s);
                    }
                }
                WorkerEvent::RawResult { ok, summary, hex } => {
                    self.diag_state.raw_history.insert(0, (false, summary.clone(), hex));
                    self.diag_state.raw_history.truncate(40);
                    if !ok {
                        self.show_toast(summary, p.danger);
                    }
                }
                WorkerEvent::Error(e) => {
                    self.show_toast(e, p.danger);
                }
            }
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(target_path) = self.screenshot_path.clone() else { return };
        self.screenshot_frames += 1;
        if self.screenshot_frames == 18 && !self.screenshot_sent {
            self.screenshot_sent = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        let img = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(color_img) = img {
            let [w, h] = color_img.size;
            let raw: Vec<u8> = color_img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, raw) {
                if let Some(parent) = target_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = buf.save(&target_path);
            }
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            ctx.request_repaint();
        }
    }
}

impl eframe::App for Ak820App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker();

        // Tray events
        if let Some(tray) = &self.tray {
            if let Some(action) = tray.poll() {
                match action {
                    TrayAction::Show => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                    TrayAction::Quit => {
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        }

        // Wait a few frames during screenshot capture so demo streams populate completely
        if self.screenshot_path.is_some() && !self.screenshot_sent {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        if ctx.input(|i| i.viewport().close_requested()) && self.cfg.close_to_tray && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        // Smooth animation when streaming, lighting preview, or recording macro
        if self.stream_mode != StreamMode::Off
            || self.tab == NavTab::Lighting
            || self.macro_state.recording
        {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        let p = Palette::for_mode(self.cfg.theme);
        let lang = self.cfg.lang;
        let time = ctx.input(|i| i.time);

        // Top status bar
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("AK820")
                            .size(18.0)
                            .strong()
                            .color(p.accent),
                    );
                    ui.label(
                        egui::RichText::new("Control")
                            .size(18.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.add_space(10.0);

                    if let Some(m) = &self.meta {
                        let info = decode_info(&self.dump.info);
                        let set = decode_settings(&self.dump.settings);
                        let col = if m.is_demo { p.warning } else { p.success };
                        pill(
                            ui,
                            if m.is_demo { "DEMO" } else { lang.t("CONNECTED", "ПОДКЛЮЧЕНА") },
                            col,
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{}  ·  {:04X}:{:04X}  ·  FW v{}  ·  {}",
                                m.model_name, m.vid, m.pid, info.firmware, set.polling_label()
                            ))
                            .size(12.0)
                            .color(p.text_muted),
                        );
                    } else {
                        pill(ui, lang.t("DISCONNECTED", "НЕТ ПОДКЛЮЧЕНИЯ"), p.danger);
                        if let Some(r) = &self.disconnect_reason {
                            ui.label(egui::RichText::new(r).size(11.5).color(p.text_muted));
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Language toggle
                        if ui.small_button(lang.code()).clicked() {
                            self.cfg.lang = lang.toggle();
                            let _ = storage::save_config(&self.cfg);
                        }
                        // Theme toggle
                        let theme_lbl = match self.cfg.theme {
                            theme::ThemeMode::Dark => "☀",
                            theme::ThemeMode::Light => "☾",
                        };
                        if ui.small_button(theme_lbl).clicked() {
                            self.cfg.theme = match self.cfg.theme {
                                theme::ThemeMode::Dark => theme::ThemeMode::Light,
                                theme::ThemeMode::Light => theme::ThemeMode::Dark,
                            };
                            theme::apply_theme(ctx, self.cfg.theme);
                            let _ = storage::save_config(&self.cfg);
                        }
                        if ui.small_button(lang.t("Reload", "Обновить")).clicked() {
                            if self.connected {
                                self.worker.send(WorkerCmd::ReadAll);
                            } else {
                                self.worker.send(WorkerCmd::ConnectAuto { demo: false, target: None });
                            }
                        }
                        if self.stream_mode != StreamMode::Off {
                            pill(
                                ui,
                                if self.stream_mode == StreamMode::Calibration {
                                    lang.t("CALIBRATING", "КАЛИБРОВКА")
                                } else {
                                    lang.t("LIVE STREAM", "ЖИВОЙ ПОТОК")
                                },
                                p.warning,
                            );
                        }
                    });
                });
            });

        // Left navigation sidebar
        egui::SidePanel::left("nav_sidebar")
            .exact_width(188.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(10, 14)),
            )
            .show(ctx, |ui| {
                let items = [
                    (NavTab::Performance, "⚡", "Actuation & RT", "Ход и RT", self.rt_dirty),
                    (NavTab::Advanced, "◈", "Advanced Keys", "SOCD / DKS", self.dks_dirty),
                    (NavTab::Keymap, "⌨", "Keymap & Fn", "Клавиши и Fn", self.keys_dirty || self.fn_dirty),
                    (NavTab::Macros, "⏺", "Macros", "Макросы", self.macros_dirty),
                    (NavTab::Lighting, "✦", "RGB Lighting", "Подсветка", self.led_dirty || self.colors_dirty),
                    (NavTab::Calibration, "◎", "Calibration", "Калибровка", false),
                    (NavTab::Profiles, "▤", "Profiles & Backups", "Профили и бэкап", false),
                    (NavTab::Settings, "⚙", "Settings", "Настройки", self.settings_dirty),
                    (NavTab::Diagnostics, "⌘", "Diagnostics", "Диагностика", false),
                ];

                for (tab, icon, en, ru, dirty) in items {
                    let active = self.tab == tab;
                    let fill = if active { p.accent_dim } else { Color32::TRANSPARENT };
                    let stroke = if active { Stroke::new(1.0_f32, p.accent) } else { Stroke::NONE };
                    let text_col = if active { p.accent } else { p.text };

                    let resp = egui::Frame::new()
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(icon).color(text_col).size(14.0));
                                ui.label(egui::RichText::new(lang.t(en, ru)).color(text_col).size(12.5).strong());
                                if dirty {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(egui::RichText::new("●").color(p.warning).size(10.0));
                                    });
                                }
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                    if resp.clicked() {
                        self.tab = tab;
                    }
                    ui.add_space(2.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(
                        egui::RichText::new("v0.1.0 · MIT Open Source")
                            .size(10.5)
                            .color(p.text_muted),
                    );
                    if !self.connected {
                        if ui.add_sized(Vec2::new(ui.available_width(), 28.0), egui::Button::new(lang.t("Try Demo Mode", "Демо-режим"))).clicked() {
                            self.worker.send(WorkerCmd::ConnectAuto { demo: true, target: None });
                        }
                    }
                });
            });

        // Bottom toast bar
        if let Some(toast) = &self.toast {
            if Instant::now() < toast.until {
                egui::TopBottomPanel::bottom("toast_bar")
                    .frame(
                        egui::Frame::new()
                            .fill(p.sidebar)
                            .stroke(Stroke::new(1.0_f32, toast.color))
                            .inner_margin(Margin::symmetric(16, 6)),
                    )
                    .show(ctx, |ui| {
                        ui.label(egui::RichText::new(&toast.text).color(toast.color).size(12.0).strong());
                    });
            }
        }

        // Main content area
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    // Keyboard widget shown on visual/key-centric tabs
                    let board_mode = match self.tab {
                        NavTab::Performance => Some(ui::keyboard_widget::BoardMode::Performance),
                        NavTab::Keymap => Some(if self.keymap_state.fn_layer {
                            ui::keyboard_widget::BoardMode::KeymapFn
                        } else {
                            ui::keyboard_widget::BoardMode::KeymapBase
                        }),
                        NavTab::Advanced => Some(ui::keyboard_widget::BoardMode::Advanced),
                        NavTab::Lighting => Some(ui::keyboard_widget::BoardMode::Lighting {
                            paint_mode: self.light_state.paint_mode,
                        }),
                        NavTab::Calibration => Some(ui::keyboard_widget::BoardMode::Calibration),
                        _ => None,
                    };

                    let mut paint_dragged = Vec::new();
                    if let Some(bm) = board_mode {
                        let out = ui::keyboard_widget::show_keyboard(
                            ui,
                            &p,
                            lang,
                            &self.dump,
                            self.limits,
                            &mut self.selected,
                            &self.sensors,
                            bm,
                            time,
                            true,
                        );
                        paint_dragged = out.paint_dragged;
                        ui.add_space(10.0);
                    }

                    match self.tab {
                        NavTab::Performance => {
                            match ui::performance::show(
                                ui,
                                &p,
                                lang,
                                &mut self.perf_state,
                                &mut self.dump,
                                self.limits,
                                &self.selected,
                                &self.sensors,
                                self.stream_mode,
                                &mut self.rt_dirty,
                            ) {
                                ui::performance::PerfAction::ApplyRt => {
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Rt,
                                        data: self.dump.rt.clone(),
                                        commit: true,
                                    });
                                }
                                ui::performance::PerfAction::ToggleLiveStream(mode) => {
                                    self.worker.send(WorkerCmd::SetStreamMode { mode, save_calibration: false });
                                }
                                ui::performance::PerfAction::None => {}
                            }
                        }
                        NavTab::Keymap => {
                            match ui::keymap::show(
                                ui,
                                &p,
                                lang,
                                &mut self.keymap_state,
                                &mut self.dump,
                                &self.selected,
                                &self.cfg.macro_names,
                                &mut self.keys_dirty,
                                &mut self.fn_dirty,
                            ) {
                                ui::keymap::KeymapAction::ApplyBase => {
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Keys,
                                        data: self.dump.keys.clone(),
                                        commit: true,
                                    });
                                }
                                ui::keymap::KeymapAction::ApplyFn => {
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::FnLayer,
                                        data: self.dump.fn_layer.clone(),
                                        commit: true,
                                    });
                                }
                                ui::keymap::KeymapAction::None => {}
                            }
                        }
                        NavTab::Advanced => {
                            match ui::advanced::show(
                                ui,
                                &p,
                                lang,
                                &mut self.adv_state,
                                &mut self.dump,
                                self.limits,
                                &self.selected,
                                &mut self.dks_dirty,
                            ) {
                                ui::advanced::AdvAction::ApplyKeysAndDks => {
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Dks,
                                        data: self.dump.dks.clone(),
                                        commit: false,
                                    });
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Keys,
                                        data: self.dump.keys.clone(),
                                        commit: true,
                                    });
                                }
                                ui::advanced::AdvAction::None => {}
                            }
                        }
                        NavTab::Macros => {
                            let cap = decode_info(&self.dump.info).macro_capacity;
                            match ui::macros::show(
                                ui,
                                &p,
                                lang,
                                &mut self.macro_state,
                                &mut self.dump,
                                &mut self.cfg.macro_names,
                                &self.selected,
                                cap,
                                &mut self.macros_dirty,
                                &mut self.keys_dirty,
                            ) {
                                ui::macros::MacroAction::ApplyMacrosAndKeys => {
                                    let _ = storage::save_config(&self.cfg);
                                    let commit_macros = !self.keys_dirty;
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Macros,
                                        data: self.dump.macros.clone(),
                                        commit: commit_macros,
                                    });
                                    if self.keys_dirty {
                                        self.worker.send(WorkerCmd::WriteRegion {
                                            kind: RegionKind::Keys,
                                            data: self.dump.keys.clone(),
                                            commit: true,
                                        });
                                    }
                                }
                                ui::macros::MacroAction::None => {}
                            }
                        }
                        NavTab::Lighting => {
                            match ui::lighting::show(
                                ui,
                                &p,
                                lang,
                                &mut self.light_state,
                                &mut self.dump,
                                &paint_dragged,
                                &mut self.led_dirty,
                                &mut self.colors_dirty,
                            ) {
                                ui::lighting::LightingAction::ApplyLed => {
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Led,
                                        data: self.dump.led.clone(),
                                        commit: true,
                                    });
                                }
                                ui::lighting::LightingAction::ApplyColors => {
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Colors,
                                        data: self.dump.colors.clone(),
                                        commit: true,
                                    });
                                }
                                ui::lighting::LightingAction::ApplyBoth => {
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Colors,
                                        data: self.dump.colors.clone(),
                                        commit: false,
                                    });
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Led,
                                        data: self.dump.led.clone(),
                                        commit: true,
                                    });
                                }
                                ui::lighting::LightingAction::None => {}
                            }
                        }
                        NavTab::Calibration => {
                            match ui::calibration::show(
                                ui,
                                &p,
                                lang,
                                &mut self.calib_state,
                                &self.sensors,
                                &self.selected,
                                self.stream_mode,
                            ) {
                                ui::calibration::CalibAction::StartCalibration => {
                                    self.sensors.clear();
                                    self.calib_state.total_packets = 0;
                                    self.worker.send(WorkerCmd::SetStreamMode {
                                        mode: StreamMode::Calibration,
                                        save_calibration: false,
                                    });
                                }
                                ui::calibration::CalibAction::SaveAndStop => {
                                    self.worker.send(WorkerCmd::SetStreamMode {
                                        mode: StreamMode::Off,
                                        save_calibration: true,
                                    });
                                }
                                ui::calibration::CalibAction::ClearCalibration => {
                                    self.backup_if_enabled("before_clear_calib");
                                    self.worker.send(WorkerCmd::Reset {
                                        arg: crate::device::protocol::reset_arg::CLEAR_CALIBRATION,
                                    });
                                }
                                ui::calibration::CalibAction::None => {}
                            }
                        }
                        NavTab::Profiles => {
                            match ui::profiles::show(
                                ui,
                                &p,
                                lang,
                                &mut self.prof_state,
                                &self.dump,
                                &self.cfg.macro_names,
                            ) {
                                ui::profiles::ProfileAction::ApplyDump(dump, names) => {
                                    self.backup_if_enabled("before_restore_profile");
                                    self.dump = dump.clone();
                                    if !names.is_empty() {
                                        self.cfg.macro_names = names;
                                        let _ = storage::save_config(&self.cfg);
                                    }
                                    self.macro_state.sync_from_dump(&self.dump, &mut self.cfg.macro_names);
                                    self.worker.send(WorkerCmd::ApplyFullProfile { dump });
                                }
                                ui::profiles::ProfileAction::None => {}
                            }
                        }
                        NavTab::Settings => {
                            match ui::settings::show(
                                ui,
                                &p,
                                lang,
                                &mut self.set_state,
                                &mut self.dump,
                                self.meta.as_ref(),
                                &mut self.cfg,
                                &mut self.settings_dirty,
                            ) {
                                ui::settings::SettingsAction::ApplySettings => {
                                    self.worker.send(WorkerCmd::WriteRegion {
                                        kind: RegionKind::Settings,
                                        data: self.dump.settings.clone(),
                                        commit: true,
                                    });
                                }
                                ui::settings::SettingsAction::Reset(arg) => {
                                    self.backup_if_enabled(&format!("before_reset_{arg:02X}"));
                                    self.worker.send(WorkerCmd::Reset { arg });
                                }
                                ui::settings::SettingsAction::ConfigChanged => {
                                    theme::apply_theme(ctx, self.cfg.theme);
                                    let _ = storage::save_config(&self.cfg);
                                }
                                ui::settings::SettingsAction::ToggleDemo(demo) => {
                                    self.worker.send(WorkerCmd::ConnectAuto { demo, target: None });
                                }
                                ui::settings::SettingsAction::None => {}
                            }
                        }
                        NavTab::Diagnostics => {
                            match ui::diagnostics::show(
                                ui,
                                &p,
                                lang,
                                &mut self.diag_state,
                                &self.dump,
                                self.initial_dump.as_ref(),
                                self.meta.as_ref(),
                            ) {
                                ui::diagnostics::DiagAction::RefreshAll => {
                                    self.worker.send(WorkerCmd::ReadAll);
                                }
                                ui::diagnostics::DiagAction::ReadRegion(kind) => {
                                    self.worker.send(WorkerCmd::ReadRegion(kind));
                                }
                                ui::diagnostics::DiagAction::SendRaw(packet) => {
                                    self.worker.send(WorkerCmd::SendRaw { packet });
                                }
                                ui::diagnostics::DiagAction::None => {}
                            }
                        }
                    }
                });
            });

        self.handle_screenshot(ctx);
    }
}
