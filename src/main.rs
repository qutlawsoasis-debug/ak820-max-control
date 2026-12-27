#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cli;
mod device;
mod i18n;
mod storage;
mod theme;
mod tray;
mod ui;
mod updater;

use std::path::PathBuf;

use app::{Ak820App, NavTab};
use eframe::egui::{self, IconData};

#[cfg(windows)]
fn attach_parent_console_for_cli() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn load_icon() -> Option<IconData> {
    let bytes = include_bytes!("../assets/app_icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn flag_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].clone())
}

fn main() -> anyhow::Result<()> {
    updater::cleanup_old_binary();
    let args: Vec<String> = std::env::args().collect();

    if cli::is_cli_invocation(&args) {
        #[cfg(windows)]
        attach_parent_console_for_cli();
        env_logger::init();
        return cli::run(&args);
    }
    env_logger::init();

    let start_demo = args.iter().any(|a| a == "--demo");
    let start_minimized = args.iter().any(|a| a == "--minimized");
    let auto_stream = args.iter().any(|a| a == "--stream");
    let lang_override = flag_value(&args, "--lang").and_then(|s| match s.to_lowercase().as_str() {
        "en" => Some(i18n::Lang::En),
        "ru" => Some(i18n::Lang::Ru),
        _ => None,
    });
    let initial_tab = flag_value(&args, "--tab")
        .map(|s| NavTab::from_slug(&s))
        .unwrap_or(NavTab::Performance);
    let screenshot_path = flag_value(&args, "--screenshot").map(PathBuf::from);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("AK820 Control")
        .with_inner_size([1240.0, 820.0])
        .with_min_inner_size([1020.0, 720.0])
        .with_visible(!start_minimized);

    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "AK820 Control",
        options,
        Box::new(move |cc| {
            Ok(Box::new(Ak820App::new(
                cc,
                start_demo,
                initial_tab,
                screenshot_path,
                lang_override,
                auto_stream,
            )))
        }),
    )
    .map_err(|e| anyhow::anyhow!("eframe failed: {e}"))?;

    Ok(())
}
