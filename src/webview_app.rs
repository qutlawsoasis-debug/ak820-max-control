//! Native `tao` + `wry` WebView2 host for AK820 Control v0.4.0.
//! Zero Node/Electron overhead — embeds HTML/CSS/JS directly into the single binary.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use chrono::Local;
use serde::Deserialize;
use serde_json::{json, Value};
use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon, WindowBuilder};
use tray_icon::menu::MenuEvent;
use tray_icon::TrayIconEvent;
use wry::WebViewBuilder;

use crate::device::catalog;
use crate::device::protocol::{RegionDump, RegionKind, SensorSample};
use crate::device::transport::ConnectedDeviceMeta;
use crate::device::worker::{HidWorker, StreamMode, WorkerCmd, WorkerEvent};
use crate::i18n::Lang;
use crate::storage::{self, AppConfig, ProfileRecord};
use crate::tray::{AppTray, TrayAction};
use crate::updater::{self, ReleaseInfo, UpdateEvent, CURRENT_VERSION};

pub struct LaunchOptions {
    pub start_demo: bool,
    pub start_minimized: bool,
    pub auto_stream: bool,
    pub lang_override: Option<Lang>,
    pub initial_tab: String,
    pub restarted: bool,
}

enum UserEvent {
    Ipc(String),
    Worker(WorkerEvent),
    Update(UpdateEvent),
    MacroEvt { code: u8, down: bool, mouse: bool, delay: u16 },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd")]
enum IpcCmd {
    #[serde(rename = "ready")]
    Ready,
    #[serde(rename = "connect")]
    Connect,
    #[serde(rename = "connect_demo")]
    ConnectDemo,
    #[serde(rename = "read_all")]
    ReadAll,
    #[serde(rename = "write_region")]
    WriteRegion { kind: RegionKind, data: Vec<u8>, commit: bool },
    #[serde(rename = "set_stream")]
    SetStream { mode: String },
    #[serde(rename = "reset")]
    Reset { arg: u8 },
    #[serde(rename = "send_raw")]
    SendRaw { packet: Vec<u8> },
    #[serde(rename = "macro_record")]
    MacroRecord { active: bool },
    #[serde(rename = "save_macro_names")]
    SaveMacroNames { names: Vec<String> },
    #[serde(rename = "list_profiles")]
    ListProfiles,
    #[serde(rename = "save_profile")]
    SaveProfile {
        name: String,
        dump: RegionDump,
        #[serde(default, rename = "macroNames")]
        macro_names: Vec<String>,
    },
    #[serde(rename = "apply_profile")]
    ApplyProfile { name: String },
    #[serde(rename = "export_profile")]
    ExportProfile { name: String },
    #[serde(rename = "delete_profile")]
    DeleteProfile { name: String },
    #[serde(rename = "import_profile")]
    ImportProfile,
    #[serde(rename = "restore_backup")]
    RestoreBackup { path: String },
    #[serde(rename = "open_folder")]
    OpenFolder { which: String },
    #[serde(rename = "save_cfg")]
    SaveCfg { patch: Value },
    #[serde(rename = "set_autostart")]
    SetAutostart { enabled: bool },
    #[serde(rename = "check_updates")]
    CheckUpdates,
    #[serde(rename = "install_update")]
    InstallUpdate,
}

#[cfg(windows)]
pub struct SingleInstanceGuard(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                windows_sys::Win32::Foundation::CloseHandle(self.0);
            }
        }
    }
}

#[cfg(windows)]
fn acquire_single_instance(restarted: bool) -> Option<SingleInstanceGuard> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    let mutex_name: Vec<u16> = OsStr::new("Local\\AK820Control-Instance")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let deadline = if restarted {
        Instant::now() + Duration::from_secs(3)
    } else {
        Instant::now()
    };

    loop {
        let handle = unsafe { CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr()) };
        if handle.is_null() {
            return None;
        }
        let err = unsafe { GetLastError() };
        if err != ERROR_ALREADY_EXISTS {
            return Some(SingleInstanceGuard(handle));
        }
        unsafe { CloseHandle(handle) };
        if Instant::now() < deadline {
            thread::sleep(Duration::from_millis(100));
            continue;
        }
        // Bring existing instance to foreground instead of opening a second window fighting over 0xFF68.
        let title: Vec<u16> = OsStr::new("AK820 Control")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if !hwnd.is_null() {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
        }
        return None;
    }
}

fn bundled_html() -> String {
    let html = include_str!("../assets/ui/index.html");
    let css = include_str!("../assets/ui/style.css");
    let js = include_str!("../assets/ui/app.js");
    html.replace(
        r#"<link rel="stylesheet" href="style.css" />"#,
        &format!("<style>{css}</style>"),
    )
    .replace(
        r#"<script src="app.js"></script>"#,
        &format!("<script>{js}</script>"),
    )
}

fn load_window_icon() -> Option<Icon> {
    let bytes = include_bytes!("../assets/app_icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn push_js(webview: &wry::WebView, payload: Value) {
    let json = match serde_json::to_string(&payload) {
        Ok(s) => s,
        Err(_) => return,
    };
    let script = format!("window.__ak820 && window.__ak820({json});");
    let _ = webview.evaluate_script(&script);
}

fn cfg_json(cfg: &AppConfig) -> Value {
    json!({
        "lang": match cfg.lang { Lang::En => "En", Lang::Ru => "Ru" },
        "auto_backup": cfg.auto_backup,
        "close_to_tray": cfg.close_to_tray,
        "check_updates": cfg.check_updates,
        "start_in_demo": cfg.start_in_demo,
        "color_order": cfg.color_order,
        "dark_mode": cfg.dark_mode,
        "autostart": storage::is_autostart_enabled(),
    })
}

fn meta_json(meta: &ConnectedDeviceMeta) -> Value {
    json!({
        "model_name": meta.model_name,
        "vid": meta.vid,
        "pid": meta.pid,
        "usb_manufacturer": meta.usb_manufacturer,
        "usb_product": meta.usb_product,
        "bcd_release": meta.bcd_release,
        "has_bulk_ff67": meta.has_bulk_ff67,
        "is_demo": meta.is_demo,
    })
}

fn limits_for(meta: &ConnectedDeviceMeta) -> catalog::RtLimits {
    catalog::find_by_vid_pid(meta.vid, meta.pid)
        .map(|m| m.limits)
        .unwrap_or_default()
}

fn sensor_json(s: &SensorSample) -> Value {
    json!({
        "key_id": s.key_id,
        "calibrated": s.calibrated,
        "rest_adc": s.rest_adc,
        "bottom_adc": s.bottom_adc,
        "bottom_flag": s.bottom_flag,
        "live_adc": s.live_adc,
        "travel": s.travel,
        "stroke_dmm": s.stroke_dmm,
    })
}

fn region_kind_str(kind: RegionKind) -> &'static str {
    match kind {
        RegionKind::Rt => "Rt",
        RegionKind::Keys => "Keys",
        RegionKind::FnLayer => "FnLayer",
        RegionKind::Dks => "Dks",
        RegionKind::Macros => "Macros",
        RegionKind::Led => "Led",
        RegionKind::Colors => "Colors",
        RegionKind::Settings => "Settings",
        RegionKind::Info => "Info",
        RegionKind::Music => "Music",
    }
}

fn spawn_update_relay(
    rx: std::sync::mpsc::Receiver<UpdateEvent>,
    proxy: EventLoopProxy<UserEvent>,
) {
    thread::Builder::new()
        .name("ak820-update-relay".into())
        .spawn(move || {
            for evt in rx {
                if proxy.send_event(UserEvent::Update(evt)).is_err() {
                    break;
                }
            }
        })
        .ok();
}

fn spawn_macro_recorder(active: Arc<AtomicBool>, proxy: EventLoopProxy<UserEvent>) {
    thread::Builder::new()
        .name("ak820-macro-rec".into())
        .spawn(move || {
            #[cfg(windows)]
            {
                use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
                let mut prev_states: HashMap<i32, bool> = HashMap::new();
                // Snapshot keys currently held down so the click on "Record" doesn't get captured.
                for &(vk, _, _) in crate::device::keycodes::vk_poll_list() {
                    let down = unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 };
                    prev_states.insert(vk, down);
                }
                let mut last_evt: Option<Instant> = None;
                while active.load(Ordering::Relaxed) {
                    let now = Instant::now();
                    for &(vk, hid, is_mouse) in crate::device::keycodes::vk_poll_list() {
                        let down = unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 };
                        let prev = prev_states.insert(vk, down).unwrap_or(false);
                        if down != prev {
                            let delay = last_evt
                                .map(|t| now.duration_since(t).as_millis().min(5000) as u16)
                                .unwrap_or(0);
                            last_evt = Some(now);
                            if proxy
                                .send_event(UserEvent::MacroEvt {
                                    code: hid,
                                    down,
                                    mouse: is_mouse,
                                    delay,
                                })
                                .is_err()
                            {
                                return;
                            }
                        }
                    }
                    thread::sleep(Duration::from_millis(8));
                }
            }
            #[cfg(not(windows))]
            {
                let _ = (active, proxy);
            }
        })
        .ok();
}

fn profiles_payload() -> Value {
    json!({
        "type": "profiles",
        "profiles": storage::load_profiles(),
        "backups": storage::list_backups(),
    })
}

fn maybe_auto_backup(
    cfg: &AppConfig,
    label: &str,
    meta: Option<&ConnectedDeviceMeta>,
    dump: Option<&RegionDump>,
) {
    if !cfg.auto_backup {
        return;
    }
    if let (Some(m), Some(d)) = (meta, dump) {
        if !m.is_demo {
            let _ = storage::create_backup(label, m.vid, m.pid, d);
        }
    }
}

pub fn run(opts: LaunchOptions) -> Result<()> {
    #[cfg(windows)]
    let _instance_guard = if !opts.start_demo {
        match acquire_single_instance(opts.restarted) {
            Some(g) => Some(g),
            None => return Ok(()),
        }
    } else {
        None
    };

    let mut cfg = storage::load_config();
    if let Some(lang) = opts.lang_override {
        cfg.lang = lang;
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut window_builder = WindowBuilder::new()
        .with_title("AK820 Control")
        .with_inner_size(LogicalSize::new(1240.0, 860.0))
        .with_min_inner_size(LogicalSize::new(980.0, 680.0))
        .with_visible(!opts.start_minimized);
    if let Some(icon) = load_window_icon() {
        window_builder = window_builder.with_window_icon(Some(icon));
    }
    let window = window_builder
        .build(&event_loop)
        .map_err(|e| anyhow!("Failed to create window: {e}"))?;

    let ipc_proxy = proxy.clone();
    let builder = WebViewBuilder::new()
        .with_html(bundled_html())
        .with_background_color((245, 246, 248, 255))
        .with_devtools(cfg!(debug_assertions))
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        });

    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;

        let vbox = window
            .default_vbox()
            .ok_or_else(|| anyhow!("Window has no GTK container"))?;
        builder
            .build_gtk(vbox)
            .map_err(|e| anyhow!("Failed to initialize WebKitGTK: {e}"))?
    };

    #[cfg(not(target_os = "linux"))]
    let webview = builder
        .build(&window)
        .map_err(|e| anyhow!("Failed to initialize WebView2: {e}"))?;

    let tray = AppTray::try_create();

    let mut worker = Some(HidWorker::spawn(false));
    let worker_proxy = proxy.clone();
    let (_, dummy_rx) = std::sync::mpsc::channel();
    if let Some(w) = worker.as_mut() {
        let rx = std::mem::replace(&mut w.rx, dummy_rx);
        thread::Builder::new()
            .name("ak820-worker-relay".into())
            .spawn(move || {
                for evt in rx {
                    if worker_proxy.send_event(UserEvent::Worker(evt)).is_err() {
                        break;
                    }
                }
            })
            .ok();
    }

    let mut current_meta: Option<ConnectedDeviceMeta> = None;
    let mut current_dump: Option<RegionDump> = None;
    let mut did_initial_backup = false;
    let mut did_auto_stream = false;
    let mut pending_reload_after_apply = false;
    let mut last_release: Option<ReleaseInfo> = None;
    let mut macro_rec_flag: Option<Arc<AtomicBool>> = None;

    let mut initial_tab = opts.initial_tab;
    let start_demo = opts.start_demo || cfg.start_in_demo;
    let auto_stream = opts.auto_stream;
    let update_proxy = proxy.clone();
    let tray_poll_interval = Duration::from_millis(120);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + tray_poll_interval);

        // Drain tray actions cheaply on wakeup.
        if let Some(t) = tray.as_ref() {
            if let Some(action) = t.poll() {
                match action {
                    TrayAction::Show => {
                        window.set_visible(true);
                        window.set_focus();
                    }
                    TrayAction::Quit => {
                        if let Some(flag) = macro_rec_flag.take() {
                            flag.store(false, Ordering::Relaxed);
                        }
                        worker.take();
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                }
            }
        }
        // Keep MenuEvent / TrayIconEvent queues from backing up if tray creation failed.
        if tray.is_none() {
            while MenuEvent::receiver().try_recv().is_ok() {}
            while TrayIconEvent::receiver().try_recv().is_ok() {}
        }

        match event {
            Event::NewEvents(StartCause::Init) => {}
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if cfg.close_to_tray && tray.is_some() {
                    window.set_visible(false);
                } else {
                    if let Some(flag) = macro_rec_flag.take() {
                        flag.store(false, Ordering::Relaxed);
                    }
                    worker.take();
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(ue) => match ue {
                UserEvent::Ipc(raw) => {
                    let Ok(cmd) = serde_json::from_str::<IpcCmd>(&raw) else {
                        log::warn!("Unknown IPC message: {raw}");
                        return;
                    };
                    match cmd {
                        IpcCmd::Ready => {
                            push_js(
                                &webview,
                                json!({
                                    "type": "init",
                                    "lang": match cfg.lang { Lang::En => "en", Lang::Ru => "ru" },
                                    "tab": initial_tab,
                                    "cfg": cfg_json(&cfg),
                                    "version": CURRENT_VERSION,
                                    "macroNames": cfg.macro_names,
                                    "profiles": storage::load_profiles(),
                                    "backups": storage::list_backups(),
                                }),
                            );
                            initial_tab = String::new();
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::ConnectAuto { demo: start_demo, target: None });
                            }
                            if cfg.check_updates && !start_demo {
                                let rx = updater::spawn_check(true);
                                spawn_update_relay(rx, update_proxy.clone());
                            }
                        }
                        IpcCmd::Connect => {
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::ConnectAuto { demo: false, target: None });
                            }
                        }
                        IpcCmd::ConnectDemo => {
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::ConnectAuto { demo: true, target: None });
                            }
                        }
                        IpcCmd::ReadAll => {
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::ReadAll);
                            }
                        }
                        IpcCmd::WriteRegion { kind, data, commit } => {
                            if let Some(d) = current_dump.as_mut() {
                                match kind {
                                    RegionKind::Rt => d.rt = data.clone(),
                                    RegionKind::Keys => d.keys = data.clone(),
                                    RegionKind::FnLayer => d.fn_layer = data.clone(),
                                    RegionKind::Dks => d.dks = data.clone(),
                                    RegionKind::Macros => d.macros = data.clone(),
                                    RegionKind::Led => d.led = data.clone(),
                                    RegionKind::Colors => d.colors = data.clone(),
                                    RegionKind::Settings => d.settings = data.clone(),
                                    _ => {}
                                }
                            }
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::WriteRegion { kind, data, commit });
                            }
                        }
                        IpcCmd::SetStream { mode } => {
                            let sm = match mode.as_str() {
                                "sim" => StreamMode::Simulation,
                                "calib" => StreamMode::Calibration,
                                _ => StreamMode::Off,
                            };
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::SetStreamMode {
                                    mode: sm,
                                    save_calibration: sm == StreamMode::Off,
                                });
                            }
                        }
                        IpcCmd::Reset { arg } => {
                            maybe_auto_backup(&cfg, "pre_reset", current_meta.as_ref(), current_dump.as_ref());
                            push_js(&webview, profiles_payload());
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::Reset { arg });
                            }
                        }
                        IpcCmd::SendRaw { packet } => {
                            let mut pkt = [0u8; 64];
                            for (i, b) in packet.iter().take(64).enumerate() {
                                pkt[i] = *b;
                            }
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::SendRaw { packet: pkt });
                            }
                        }
                        IpcCmd::MacroRecord { active } => {
                            if let Some(prev) = macro_rec_flag.take() {
                                prev.store(false, Ordering::Relaxed);
                            }
                            if active {
                                let flag = Arc::new(AtomicBool::new(true));
                                macro_rec_flag = Some(flag.clone());
                                spawn_macro_recorder(flag, proxy.clone());
                            }
                        }
                        IpcCmd::SaveMacroNames { names } => {
                            cfg.macro_names = names;
                            let _ = storage::save_config(&cfg);
                        }
                        IpcCmd::ListProfiles => {
                            push_js(&webview, profiles_payload());
                        }
                        IpcCmd::SaveProfile { name, dump, macro_names } => {
                            let rec = ProfileRecord {
                                name: name.trim().to_string(),
                                created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
                                note: String::new(),
                                dump,
                                macro_names,
                            };
                            match storage::save_profile(&rec) {
                                Ok(_) => {
                                    push_js(&webview, profiles_payload());
                                    push_js(&webview, json!({ "type": "toast", "text": cfg.lang.t("Profile saved", "Профиль сохранён"), "err": false }));
                                }
                                Err(e) => {
                                    push_js(&webview, json!({ "type": "toast", "text": e.to_string(), "err": true }));
                                }
                            }
                        }
                        IpcCmd::ApplyProfile { name } => {
                            if let Some(rec) = storage::load_profiles().into_iter().find(|p| p.name == name) {
                                maybe_auto_backup(&cfg, "pre_profile", current_meta.as_ref(), current_dump.as_ref());
                                if !rec.macro_names.is_empty() {
                                    cfg.macro_names = rec.macro_names.clone();
                                    let _ = storage::save_config(&cfg);
                                }
                                pending_reload_after_apply = true;
                                if let Some(w) = worker.as_ref() {
                                    w.send(WorkerCmd::ApplyFullProfile { dump: rec.dump });
                                }
                            } else {
                                push_js(&webview, json!({ "type": "toast", "text": "Profile not found", "err": true }));
                            }
                        }
                        IpcCmd::ExportProfile { name } => {
                            if let Some(rec) = storage::load_profiles().into_iter().find(|p| p.name == name) {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("JSON", &["json"])
                                    .set_file_name(&format!("{name}.json"))
                                    .save_file()
                                {
                                    match serde_json::to_string_pretty(&rec).map_err(anyhow::Error::from).and_then(|s| {
                                        std::fs::write(&path, s).map_err(anyhow::Error::from)
                                    }) {
                                        Ok(_) => push_js(&webview, json!({ "type": "toast", "text": cfg.lang.t("Profile exported", "Профиль экспортирован"), "err": false })),
                                        Err(e) => push_js(&webview, json!({ "type": "toast", "text": e.to_string(), "err": true })),
                                    }
                                }
                            }
                        }
                        IpcCmd::DeleteProfile { name } => {
                            let _ = storage::delete_profile(&name);
                            push_js(&webview, profiles_payload());
                        }
                        IpcCmd::ImportProfile => {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("JSON", &["json"])
                                .pick_file()
                            {
                                let res = std::fs::read_to_string(&path)
                                    .map_err(anyhow::Error::from)
                                    .and_then(|txt| {
                                        if let Ok(rec) = serde_json::from_str::<ProfileRecord>(&txt) {
                                            return Ok(rec);
                                        }
                                        let dump: RegionDump = serde_json::from_str(&txt)?;
                                        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Imported");
                                        Ok(ProfileRecord {
                                            name: stem.to_string(),
                                            created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
                                            note: String::new(),
                                            dump,
                                            macro_names: vec![],
                                        })
                                    })
                                    .and_then(|rec| storage::save_profile(&rec));
                                match res {
                                    Ok(_) => {
                                        push_js(&webview, profiles_payload());
                                        push_js(&webview, json!({ "type": "toast", "text": cfg.lang.t("Profile imported", "Профиль импортирован"), "err": false }));
                                    }
                                    Err(e) => push_js(&webview, json!({ "type": "toast", "text": e.to_string(), "err": true })),
                                }
                            }
                        }
                        IpcCmd::RestoreBackup { path } => {
                            match storage::load_backup(&PathBuf::from(&path)) {
                                Ok(dump) => {
                                    maybe_auto_backup(&cfg, "pre_restore", current_meta.as_ref(), current_dump.as_ref());
                                    pending_reload_after_apply = true;
                                    if let Some(w) = worker.as_ref() {
                                        w.send(WorkerCmd::ApplyFullProfile { dump });
                                    }
                                }
                                Err(e) => push_js(&webview, json!({ "type": "toast", "text": e.to_string(), "err": true })),
                            }
                        }
                        IpcCmd::OpenFolder { which } => {
                            let dir = if which == "backups" {
                                storage::backups_dir()
                            } else {
                                storage::profiles_dir()
                            };
                            let _ = storage::ensure_dirs();
                            storage::open_folder(&dir);
                        }
                        IpcCmd::SaveCfg { patch } => {
                            if let Some(obj) = patch.as_object() {
                                if let Some(l) = obj.get("lang").and_then(|v| v.as_str()) {
                                    cfg.lang = if l.eq_ignore_ascii_case("ru") { Lang::Ru } else { Lang::En };
                                }
                                if let Some(b) = obj.get("auto_backup").and_then(|v| v.as_bool()) {
                                    cfg.auto_backup = b;
                                }
                                if let Some(b) = obj.get("close_to_tray").and_then(|v| v.as_bool()) {
                                    cfg.close_to_tray = b;
                                }
                                if let Some(b) = obj.get("check_updates").and_then(|v| v.as_bool()) {
                                    cfg.check_updates = b;
                                }
                                if let Some(b) = obj.get("start_in_demo").and_then(|v| v.as_bool()) {
                                    cfg.start_in_demo = b;
                                }
                                if let Some(co) = obj.get("color_order").and_then(|v| v.as_str()) {
                                    let norm = co.to_lowercase();
                                    if matches!(norm.as_str(), "rgb" | "grb" | "bgr" | "rbg" | "gbr" | "brg") {
                                        cfg.color_order = norm;
                                    }
                                }
                                if let Some(b) = obj.get("dark_mode").and_then(|v| v.as_bool()) {
                                    cfg.dark_mode = Some(b);
                                }
                                let _ = storage::save_config(&cfg);
                            }
                        }
                        IpcCmd::SetAutostart { enabled } => {
                            if let Err(e) = storage::set_autostart(enabled) {
                                push_js(&webview, json!({ "type": "toast", "text": e.to_string(), "err": true }));
                            }
                        }
                        IpcCmd::CheckUpdates => {
                            let rx = updater::spawn_check(false);
                            spawn_update_relay(rx, update_proxy.clone());
                        }
                        IpcCmd::InstallUpdate => {
                            if let Some(info) = last_release.clone() {
                                let rx = updater::spawn_install(info);
                                spawn_update_relay(rx, update_proxy.clone());
                            } else {
                                push_js(&webview, json!({ "type": "toast", "text": "No update metadata cached", "err": true }));
                            }
                        }
                    }
                }
                UserEvent::Worker(we) => match we {
                    WorkerEvent::Connected { meta, dump } => {
                        if !did_initial_backup && !meta.is_demo && cfg.auto_backup {
                            did_initial_backup = true;
                            let _ = storage::create_backup("initial_connect", meta.vid, meta.pid, &dump);
                            push_js(&webview, profiles_payload());
                        }
                        let limits = limits_for(&meta);
                        push_js(
                            &webview,
                            json!({
                                "type": "connected",
                                "meta": meta_json(&meta),
                                "dump": dump,
                                "limits": limits,
                            }),
                        );
                        current_meta = Some(meta);
                        current_dump = Some(dump);
                        if auto_stream && !did_auto_stream {
                            did_auto_stream = true;
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::SetStreamMode {
                                    mode: StreamMode::Simulation,
                                    save_calibration: false,
                                });
                            }
                        }
                    }
                    WorkerEvent::Disconnected { reason } => {
                        current_meta = None;
                        push_js(&webview, json!({ "type": "disconnected", "reason": reason }));
                    }
                    WorkerEvent::RegionRead { kind, data } => {
                        if let Some(d) = current_dump.as_mut() {
                            match kind {
                                RegionKind::Info => d.info = data,
                                RegionKind::Settings => d.settings = data,
                                RegionKind::Keys => d.keys = data,
                                RegionKind::Led => d.led = data,
                                RegionKind::Colors => d.colors = data,
                                RegionKind::Macros => d.macros = data,
                                RegionKind::FnLayer => d.fn_layer = data,
                                RegionKind::Rt => d.rt = data,
                                RegionKind::Dks => d.dks = data,
                                RegionKind::Music => d.music = data,
                            }
                            if let Some(meta) = current_meta.as_ref() {
                                push_js(&webview, json!({
                                    "type": "connected",
                                    "meta": meta_json(meta),
                                    "dump": d.clone(),
                                    "limits": limits_for(meta),
                                }));
                            }
                        }
                    }
                    WorkerEvent::AllRead(dump) => {
                        if let Some(meta) = current_meta.as_ref() {
                            push_js(&webview, json!({
                                "type": "connected",
                                "meta": meta_json(meta),
                                "dump": dump,
                                "limits": limits_for(meta),
                            }));
                        }
                        current_dump = Some(dump);
                    }
                    WorkerEvent::WriteDone { kind, ok, verified, message } => {
                        push_js(&webview, json!({
                            "type": "write_done",
                            "kind": region_kind_str(kind),
                            "ok": ok,
                            "verified": verified,
                            "message": message,
                        }));
                    }
                    WorkerEvent::ProfileApplied { ok, message } => {
                        push_js(&webview, json!({ "type": "toast", "text": message, "err": !ok }));
                        if ok && pending_reload_after_apply {
                            pending_reload_after_apply = false;
                            if let Some(w) = worker.as_ref() {
                                w.send(WorkerCmd::ReadAll);
                            }
                        } else {
                            pending_reload_after_apply = false;
                        }
                    }
                    WorkerEvent::ResetDone { ok, message } => {
                        push_js(&webview, json!({ "type": "toast", "text": message, "err": !ok }));
                    }
                    WorkerEvent::StreamChanged(mode) => {
                        let m = match mode {
                            StreamMode::Off => "off",
                            StreamMode::Simulation => "sim",
                            StreamMode::Calibration => "calib",
                        };
                        push_js(&webview, json!({ "type": "stream_changed", "mode": m }));
                    }
                    WorkerEvent::SensorBatch(batch) => {
                        let items: Vec<Value> = batch.iter().map(sensor_json).collect();
                        push_js(&webview, json!({ "type": "sensors", "batch": items }));
                    }
                    WorkerEvent::RawResult { ok, summary, hex } => {
                        push_js(&webview, json!({ "type": "raw_result", "ok": ok, "summary": summary, "hex": hex }));
                    }
                    WorkerEvent::Error(msg) => {
                        push_js(&webview, json!({ "type": "toast", "text": msg, "err": true }));
                    }
                },
                UserEvent::MacroEvt { code, down, mouse, delay } => {
                    push_js(&webview, json!({
                        "type": "macro_evt",
                        "code": code,
                        "down": down,
                        "mouse": mouse,
                        "delay": delay,
                    }));
                }
                UserEvent::Update(ue) => match ue {
                    UpdateEvent::Checking => {
                        push_js(&webview, json!({ "type": "update", "state": "checking" }));
                    }
                    UpdateEvent::UpToDate(_) => {
                        push_js(&webview, json!({ "type": "update", "state": "up_to_date" }));
                    }
                    UpdateEvent::Available(info) => {
                        let payload = json!({
                            "type": "update",
                            "state": "available",
                            "info": {
                                "version": info.version,
                                "tag": info.tag,
                                "html_url": info.html_url,
                                "asset_size": info.asset_size,
                                "notes": info.notes,
                            }
                        });
                        last_release = Some(info);
                        push_js(&webview, payload);
                    }
                    UpdateEvent::Progress { downloaded, total } => {
                        push_js(&webview, json!({
                            "type": "update",
                            "state": "progress",
                            "downloaded": downloaded,
                            "total": total,
                        }));
                    }
                    UpdateEvent::Restarting => {
                        push_js(&webview, json!({ "type": "toast", "text": cfg.lang.t("Restarting with update…", "Перезапуск с обновлением…"), "err": false }));
                        if let Some(flag) = macro_rec_flag.take() {
                            flag.store(false, Ordering::Relaxed);
                        }
                        worker.take();
                        *control_flow = ControlFlow::Exit;
                    }
                    UpdateEvent::Error(msg) => {
                        push_js(&webview, json!({ "type": "update", "state": "error", "message": msg }));
                    }
                },
            },
            _ => {}
        }
    });
}
