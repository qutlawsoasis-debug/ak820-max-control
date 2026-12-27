//! Main application shell — calm matte-carbon layout, zero pill clutter, zero fake data while connecting.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, Stroke, Vec2};

use crate::device::catalog::{self, RtLimits};
use crate::device::protocol::{decode_info, decode_settings, RegionDump, RegionKind, SensorSample};
use crate::device::transport::ConnectedDeviceMeta;
use crate::device::worker::{HidWorker, StreamMode, WorkerCmd, WorkerEvent};
use crate::i18n::Lang;
use crate::storage::{self, AppConfig};
use crate::theme::{self, semibold_font, Palette, ThemeMode};
use crate::tray::{AppTray, TrayAction};
use crate::ui;
use crate::ui::settings::UpdateStatus;
use crate::ui::widgets::{chip, primary_button, status_dot};
use crate::updater::{self, UpdateEvent};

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
    connecting_since: Instant,

    rt_dirty: bool,
    keys_dirty: bool,
    fn_dirty: bool,
    dks_dirty: bool,
    led_dirty: bool,
    colors_dirty: bool,
    macros_dirty: bool,
    settings_dirty: bool,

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
    update_rx: Option<Receiver<UpdateEvent>>,
    update_status: UpdateStatus,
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
        lang_override: Option<Lang>,
        auto_stream: bool,
    ) -> Self {
        let mut cfg = storage::load_config();
        if let Some(l) = lang_override {
            cfg.lang = l;
        }
        theme::install_fonts(&cc.egui_ctx);
        theme::apply_theme(&cc.egui_ctx, cfg.theme);

        let worker = HidWorker::spawn(start_demo);
        if auto_stream {
            let mode = if initial_tab == NavTab::Calibration {
                StreamMode::Calibration
            } else {
                StreamMode::Simulation
            };
            worker.send(WorkerCmd::SetStreamMode { mode, save_calibration: false });
        }
        let mut selected = BTreeSet::new();
        selected.insert(34);

        let tray = if screenshot_path.is_none() {
            AppTray::try_create()
        } else {
            None
        };
        let update_rx = if screenshot_path.is_none() && cfg.check_updates {
            Some(updater::spawn_check(true))
        } else {
            None
        };

        Self {
            worker,
            cfg,
            tab: initial_tab,
            meta: None,
            // Start empty when connecting to real hardware — never flash fake demo values!
            dump: if start_demo { RegionDump::demo() } else { RegionDump::empty() },
            initial_dump: None,
            first_backup_done: false,
            limits: RtLimits::default(),
            selected,
            sensors: HashMap::new(),
            stream_mode: StreamMode::Off,
            connected: false,
            disconnect_reason: None,
            connecting_since: Instant::now(),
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
            update_rx,
            update_status: UpdateStatus::Idle,
            allow_close: false,
            screenshot_path,
            screenshot_frames: 0,
            screenshot_sent: false,
        }
    }

    fn show_toast(&mut self, text: impl Into<String>, color: Color32) {
        self.toast = Some(Toast { text: text.into(), color, until: Instant::now() + Duration::from_secs(3) });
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
        if !self.cfg.auto_backup { return; }
        if let Some(m) = &self.meta {
            if !m.is_demo && storage::create_backup(label, m.vid, m.pid, &self.dump).is_ok() {
                self.prof_state.refresh();
            }
        }
    }

    fn poll_updates(&mut self, ctx: &egui::Context) {
        let p = Palette::for_mode(self.cfg.theme);
        let mut clear = false;
        let mut active_ver = match &self.update_status {
            UpdateStatus::Available(i) => i.version.clone(),
            UpdateStatus::Downloading { version, .. } => version.clone(),
            _ => String::new(),
        };
        let events: Vec<UpdateEvent> = self
            .update_rx
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();
        for evt in events {
            match evt {
                UpdateEvent::Checking => self.update_status = UpdateStatus::Checking,
                UpdateEvent::UpToDate(_) => {
                    self.update_status = UpdateStatus::UpToDate;
                    clear = true;
                }
                UpdateEvent::Available(info) => {
                    active_ver = info.version.clone();
                    self.update_status = UpdateStatus::Available(info);
                    clear = true;
                }
                UpdateEvent::Progress { downloaded, total } => {
                    self.update_status = UpdateStatus::Downloading {
                        version: active_ver.clone(),
                        downloaded,
                        total,
                    };
                }
                UpdateEvent::Restarting => {
                    self.update_status = UpdateStatus::Restarting;
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    clear = true;
                }
                UpdateEvent::Error(err) => {
                    self.show_toast(err.clone(), p.red);
                    self.update_status = UpdateStatus::Error(err);
                    clear = true;
                }
            }
        }
        if clear {
            self.update_rx = None;
        }
    }

    fn poll_worker(&mut self) {
        let p = Palette::for_mode(self.cfg.theme);
        while let Ok(evt) = self.worker.rx.try_recv() {
            match evt {
                WorkerEvent::Connected { meta, dump } => {
                    self.limits = catalog::find_by_vid_pid(meta.vid, meta.pid).map(|m| m.limits).unwrap_or_default();
                    let is_demo = meta.is_demo;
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
                    self.show_toast(self.cfg.lang.t("Reloaded", "Обновлено"), p.green);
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
                        self.show_toast(self.cfg.lang.t("Saved to keyboard", "Сохранено в клавиатуру"), p.green);
                    } else {
                        self.show_toast(message, p.red);
                    }
                }
                WorkerEvent::ProfileApplied { ok, message } => {
                    if ok {
                        self.clear_dirty_flags();
                        self.show_toast(self.cfg.lang.t("Profile applied", "Профиль применён"), p.green);
                    } else {
                        self.show_toast(message, p.red);
                    }
                }
                WorkerEvent::ResetDone { ok, message, .. } => {
                    self.show_toast(message, if ok { p.green } else { p.red });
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
                    if !ok { self.show_toast(summary, p.red); }
                }
                WorkerEvent::Error(e) => {
                    self.show_toast(e, p.red);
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
                if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }
            })
        });
        if let Some(color_img) = img {
            let [w, h] = color_img.size;
            let raw: Vec<u8> = color_img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, raw) {
                if let Some(parent) = target_path.parent() { let _ = std::fs::create_dir_all(parent); }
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
        self.poll_updates(ctx);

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

        if self.screenshot_path.is_some() && !self.screenshot_sent {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        if ctx.input(|i| i.viewport().close_requested()) && self.cfg.close_to_tray && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        if !self.connected
            || self.stream_mode != StreamMode::Off
            || self.tab == NavTab::Lighting
            || self.macro_state.recording
            || self.update_rx.is_some()
        {
            ctx.request_repaint_after(Duration::from_millis(24));
        }

        let p = Palette::for_mode(self.cfg.theme);
        let lang = self.cfg.lang;
        let time = ctx.input(|i| i.time);

        // Slim 44px top header bar
        egui::TopBottomPanel::top("top_bar")
            .exact_height(44.0)
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.hairline))
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(egui::RichText::new("AK820 Control").font(semibold_font(14.0)).color(p.text));
                    ui.add_space(12.0);
                    if let Some(m) = &self.meta {
                        let info = decode_info(&self.dump.info);
                        let s = decode_settings(&self.dump.settings);
                        let dot_col = if m.is_demo { p.amber } else { p.green };
                        status_dot(ui, dot_col, 7.0);
                        let suffix = if m.is_demo {
                            format!("{} · {:04X}:{:04X}", lang.t("Demo", "Демо"), m.vid, m.pid)
                        } else {
                            format!("{:04X}:{:04X} · v{} · {}", m.vid, m.pid, info.firmware, s.polling_label())
                        };
                        ui.label(egui::RichText::new(suffix).font(egui::FontId::monospace(11.5)).color(p.text_muted));
                    } else {
                        status_dot(ui, p.text_muted, 7.0);
                        ui.label(egui::RichText::new(lang.t("Connecting...", "Подключение...")).size(11.5).color(p.text_muted));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        if chip(ui, &p, "RU", lang == Lang::Ru).clicked() {
                            self.cfg.lang = Lang::Ru;
                            let _ = storage::save_config(&self.cfg);
                        }
                        if chip(ui, &p, "EN", lang == Lang::En).clicked() {
                            self.cfg.lang = Lang::En;
                            let _ = storage::save_config(&self.cfg);
                        }
                        let theme_lbl = if self.cfg.theme == ThemeMode::Dark {
                            lang.t("Light", "Светлая")
                        } else {
                            lang.t("Dark", "Тёмная")
                        };
                        if chip(ui, &p, theme_lbl, false).clicked() {
                            self.cfg.theme = match self.cfg.theme {
                                ThemeMode::Dark => ThemeMode::Light,
                                ThemeMode::Light => ThemeMode::Dark,
                            };
                            theme::apply_theme(ctx, self.cfg.theme);
                            let _ = storage::save_config(&self.cfg);
                        }
                        if chip(ui, &p, lang.t("Reload", "Обновить"), false).clicked() {
                            if self.connected {
                                self.worker.send(WorkerCmd::ReadAll);
                            } else {
                                self.worker.send(WorkerCmd::ConnectAuto { demo: false, target: None });
                            }
                        }
                        if let UpdateStatus::Available(info) = self.update_status.clone() {
                            let lbl = format!("{} v{}", lang.t("Update", "Обновить до"), info.version);
                            if primary_button(ui, &p, &lbl, true).clicked() {
                                self.update_status = UpdateStatus::Downloading {
                                    version: info.version.clone(),
                                    downloaded: 0,
                                    total: info.asset_size,
                                };
                                self.update_rx = Some(updater::spawn_install(info));
                            }
                        } else if let UpdateStatus::Downloading { downloaded, total, .. } = &self.update_status {
                            let pct = if *total > 0 { (*downloaded * 100) / *total } else { 0 };
                            ui.label(egui::RichText::new(format!("{pct}%")).font(egui::FontId::monospace(11.5)).color(p.accent));
                        }
                    });
                });
            });

        // Calm minimal sidebar — pure typography, 2px left accent bar for active item
        egui::SidePanel::left("nav_sidebar")
            .exact_width(170.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.hairline))
                    .inner_margin(Margin::symmetric(8, 12)),
            )
            .show(ctx, |ui| {
                let items = [
                    (NavTab::Performance, "Actuation & RT", "Ход и триггер", self.rt_dirty),
                    (NavTab::Advanced, "Advanced", "Расширенные", self.dks_dirty),
                    (NavTab::Keymap, "Keymap", "Раскладка", self.keys_dirty || self.fn_dirty),
                    (NavTab::Macros, "Macros", "Макросы", self.macros_dirty),
                    (NavTab::Lighting, "Lighting", "Подсветка", self.led_dirty || self.colors_dirty),
                    (NavTab::Calibration, "Calibration", "Калибровка", false),
                    (NavTab::Profiles, "Profiles", "Профили", false),
                    (NavTab::Settings, "Settings", "Настройки", self.settings_dirty),
                    (NavTab::Diagnostics, "Diagnostics", "Диагностика", false),
                ];

                for (tab, en, ru, dirty) in items {
                    let active = self.tab == tab;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), egui::Sense::click());
                    if active {
                        ui.painter().rect_filled(rect, CornerRadius::same(6), p.surface_raised);
                        let bar = Rect::from_min_size(Pos2::new(rect.left() + 2.0, rect.top() + 8.0), Vec2::new(2.5, 16.0));
                        ui.painter().rect_filled(bar, CornerRadius::same(2), p.accent);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(rect, CornerRadius::same(6), Color32::from_rgba_unmultiplied(p.text.r(), p.text.g(), p.text.b(), 10));
                    }
                    let txt_col = if active { p.text } else { p.text_secondary };
                    ui.painter().text(
                        Pos2::new(rect.left() + 14.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        lang.t(en, ru),
                        if active { semibold_font(12.5) } else { egui::FontId::proportional(12.5) },
                        txt_col,
                    );
                    if dirty {
                        ui.painter().circle_filled(Pos2::new(rect.right() - 12.0, rect.center().y), 3.0, p.amber);
                    }
                    if resp.clicked() {
                        self.tab = tab;
                    }
                    ui.add_space(2.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(egui::RichText::new(concat!("v", env!("CARGO_PKG_VERSION"))).font(egui::FontId::monospace(10.5)).color(p.text_muted));
                });
            });

        // Main content area
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                // Honest waiting/disconnected state — zero fake keyboard data!
                if !self.connected {
                    ui.vertical_centered(|ui| {
                        ui.add_space(ui.available_height() * 0.28);
                        let waited = self.connecting_since.elapsed().as_secs();
                        let title = if waited < 2 && self.disconnect_reason.is_none() {
                            lang.t("Reading AK820 MAX HE…", "Читаем AK820 MAX HE…")
                        } else {
                            lang.t("No keyboard connected", "Клавиатура не подключена")
                        };
                        ui.label(egui::RichText::new(title).font(semibold_font(18.0)).color(p.text));
                        ui.add_space(6.0);
                        let sub = self.disconnect_reason.as_deref().unwrap_or_else(|| {
                            lang.t(
                                "Connect your keyboard with the USB cable (interface 0xFF68).",
                                "Подключите клавиатуру кабелем USB (интерфейс 0xFF68).",
                            )
                        });
                        ui.label(egui::RichText::new(sub).size(12.5).color(p.text_muted));
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            let w = 220.0;
                            ui.add_space((ui.available_width() - w) * 0.5);
                            if primary_button(ui, &p, lang.t("Retry", "Повторить"), true).clicked() {
                                self.worker.send(WorkerCmd::ConnectAuto { demo: false, target: None });
                            }
                            if chip(ui, &p, lang.t("Open demo", "Демо-режим"), false).clicked() {
                                self.worker.send(WorkerCmd::ConnectAuto { demo: true, target: None });
                            }
                        });
                    });
                    return;
                }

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
                    ui.add_space(12.0);
                }

                match self.tab {
                    NavTab::Performance => match ui::performance::show(
                        ui, &p, lang, &mut self.perf_state, &mut self.dump, self.limits,
                        &self.selected, &self.sensors, self.stream_mode, &mut self.rt_dirty,
                    ) {
                        ui::performance::PerfAction::ApplyRt => self.worker.send(WorkerCmd::WriteRegion {
                            kind: RegionKind::Rt, data: self.dump.rt.clone(), commit: true,
                        }),
                        ui::performance::PerfAction::ToggleLiveStream(mode) => self.worker.send(WorkerCmd::SetStreamMode {
                            mode, save_calibration: false,
                        }),
                        ui::performance::PerfAction::None => {}
                    },
                    NavTab::Keymap => match ui::keymap::show(
                        ui, &p, lang, &mut self.keymap_state, &mut self.dump, &self.selected,
                        &self.cfg.macro_names, &mut self.keys_dirty, &mut self.fn_dirty,
                    ) {
                        ui::keymap::KeymapAction::ApplyBase => self.worker.send(WorkerCmd::WriteRegion {
                            kind: RegionKind::Keys, data: self.dump.keys.clone(), commit: true,
                        }),
                        ui::keymap::KeymapAction::ApplyFn => self.worker.send(WorkerCmd::WriteRegion {
                            kind: RegionKind::FnLayer, data: self.dump.fn_layer.clone(), commit: true,
                        }),
                        ui::keymap::KeymapAction::None => {}
                    },
                    NavTab::Advanced => match ui::advanced::show(
                        ui, &p, lang, &mut self.adv_state, &mut self.dump, self.limits,
                        &self.selected, &mut self.dks_dirty,
                    ) {
                        ui::advanced::AdvAction::ApplyKeysAndDks => {
                            self.worker.send(WorkerCmd::WriteRegion { kind: RegionKind::Dks, data: self.dump.dks.clone(), commit: false });
                            self.worker.send(WorkerCmd::WriteRegion { kind: RegionKind::Keys, data: self.dump.keys.clone(), commit: true });
                        }
                        ui::advanced::AdvAction::None => {}
                    },
                    NavTab::Macros => {
                        let cap = decode_info(&self.dump.info).macro_capacity;
                        match ui::macros::show(
                            ui, &p, lang, &mut self.macro_state, &mut self.dump, &mut self.cfg.macro_names,
                            &self.selected, cap, &mut self.macros_dirty, &mut self.keys_dirty,
                        ) {
                            ui::macros::MacroAction::ApplyMacrosAndKeys => {
                                let _ = storage::save_config(&self.cfg);
                                let commit_macros = !self.keys_dirty;
                                self.worker.send(WorkerCmd::WriteRegion { kind: RegionKind::Macros, data: self.dump.macros.clone(), commit: commit_macros });
                                if self.keys_dirty {
                                    self.worker.send(WorkerCmd::WriteRegion { kind: RegionKind::Keys, data: self.dump.keys.clone(), commit: true });
                                }
                            }
                            ui::macros::MacroAction::None => {}
                        }
                    }
                    NavTab::Lighting => match ui::lighting::show(
                        ui, &p, lang, &mut self.light_state, &mut self.dump, &paint_dragged,
                        &mut self.led_dirty, &mut self.colors_dirty,
                    ) {
                        ui::lighting::LightingAction::ApplyLed => self.worker.send(WorkerCmd::WriteRegion {
                            kind: RegionKind::Led, data: self.dump.led.clone(), commit: true,
                        }),
                        ui::lighting::LightingAction::ApplyColors => self.worker.send(WorkerCmd::WriteRegion {
                            kind: RegionKind::Colors, data: self.dump.colors.clone(), commit: true,
                        }),
                        ui::lighting::LightingAction::ApplyBoth => {
                            self.worker.send(WorkerCmd::WriteRegion { kind: RegionKind::Colors, data: self.dump.colors.clone(), commit: false });
                            self.worker.send(WorkerCmd::WriteRegion { kind: RegionKind::Led, data: self.dump.led.clone(), commit: true });
                        }
                        ui::lighting::LightingAction::None => {}
                    },
                    NavTab::Calibration => match ui::calibration::show(
                        ui, &p, lang, &mut self.calib_state, &self.sensors, &self.selected, self.stream_mode,
                    ) {
                        ui::calibration::CalibAction::StartCalibration => {
                            self.sensors.clear();
                            self.calib_state.total_packets = 0;
                            self.worker.send(WorkerCmd::SetStreamMode { mode: StreamMode::Calibration, save_calibration: false });
                        }
                        ui::calibration::CalibAction::SaveAndStop => {
                            self.worker.send(WorkerCmd::SetStreamMode { mode: StreamMode::Off, save_calibration: true });
                        }
                        ui::calibration::CalibAction::ClearCalibration => {
                            self.backup_if_enabled("before_clear_calib");
                            self.worker.send(WorkerCmd::Reset { arg: crate::device::protocol::reset_arg::CLEAR_CALIBRATION });
                        }
                        ui::calibration::CalibAction::None => {}
                    },
                    NavTab::Profiles => match ui::profiles::show(
                        ui, &p, lang, &mut self.prof_state, &self.dump, &self.cfg.macro_names,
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
                    },
                    NavTab::Settings => match ui::settings::show(
                        ui, &p, lang, &mut self.set_state, &mut self.dump, self.meta.as_ref(),
                        &mut self.cfg, &mut self.settings_dirty, &self.update_status,
                    ) {
                        ui::settings::SettingsAction::ApplySettings => self.worker.send(WorkerCmd::WriteRegion {
                            kind: RegionKind::Settings, data: self.dump.settings.clone(), commit: true,
                        }),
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
                        ui::settings::SettingsAction::CheckUpdates => {
                            self.update_status = UpdateStatus::Checking;
                            self.update_rx = Some(updater::spawn_check(false));
                        }
                        ui::settings::SettingsAction::InstallUpdate(info) => {
                            self.update_status = UpdateStatus::Downloading {
                                version: info.version.clone(),
                                downloaded: 0,
                                total: info.asset_size,
                            };
                            self.update_rx = Some(updater::spawn_install(info));
                        }
                        ui::settings::SettingsAction::None => {}
                    },
                    NavTab::Diagnostics => match ui::diagnostics::show(
                        ui, &p, lang, &mut self.diag_state, &self.dump, self.initial_dump.as_ref(), self.meta.as_ref(),
                    ) {
                        ui::diagnostics::DiagAction::RefreshAll => self.worker.send(WorkerCmd::ReadAll),
                        ui::diagnostics::DiagAction::ReadRegion(kind) => self.worker.send(WorkerCmd::ReadRegion(kind)),
                        ui::diagnostics::DiagAction::SendRaw(packet) => self.worker.send(WorkerCmd::SendRaw { packet }),
                        ui::diagnostics::DiagAction::None => {}
                    },
                }
            });

        // Subtle floating ephemeral toast — only visible briefly when an action completes!
        if let Some(toast) = &self.toast {
            if Instant::now() < toast.until {
                egui::Area::new(egui::Id::new("floating_toast"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -18.0))
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(p.surface_raised)
                            .stroke(Stroke::new(1.0_f32, toast.color))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(12, 7))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    status_dot(ui, toast.color, 6.0);
                                    ui.label(egui::RichText::new(&toast.text).size(12.0).color(p.text));
                                });
                            });
                    });
            }
        }

        self.handle_screenshot(ctx);
    }
}
