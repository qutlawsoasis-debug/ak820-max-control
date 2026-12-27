#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod device;
mod i18n;
mod storage;
mod theme;
mod tray;
mod updater;
mod webview_app;

#[cfg(windows)]
fn attach_parent_console_for_cli() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn flag_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].clone())
}

fn normalize_tab(raw: &str) -> String {
    match raw.to_lowercase().as_str() {
        "act" | "actuation" | "performance" | "rt" => "actuation",
        "key" | "keymap" => "keymap",
        "adv" | "advanced" | "dks" | "socd" => "advanced",
        "mac" | "macro" | "macros" => "macros",
        "led" | "light" | "lighting" | "rgb" => "lighting",
        "cal" | "calib" | "calibration" => "calibration",
        "prof" | "profile" | "profiles" => "profiles",
        "sys" | "system" | "settings" | "diag" | "diagnostics" => "system",
        _ => "actuation",
    }
    .to_string()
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

    let opts = webview_app::LaunchOptions {
        start_demo: args.iter().any(|a| a == "--demo"),
        start_minimized: args.iter().any(|a| a == "--minimized"),
        auto_stream: args.iter().any(|a| a == "--stream"),
        restarted: args.iter().any(|a| a == "--restarted"),
        lang_override: flag_value(&args, "--lang").and_then(|s| match s.to_lowercase().as_str() {
            "en" => Some(i18n::Lang::En),
            "ru" => Some(i18n::Lang::Ru),
            _ => None,
        }),
        initial_tab: flag_value(&args, "--tab")
            .map(|s| normalize_tab(&s))
            .unwrap_or_else(|| "actuation".to_string()),
    };

    webview_app::run(opts)
}
