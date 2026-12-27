//! Optional system tray icon (Show / Quit) for background living.

use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum TrayAction {
    Show,
    Quit,
}

pub struct AppTray {
    _tray: TrayIcon,
    show_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
}

impl AppTray {
    pub fn try_create() -> Option<Self> {
        let icon_bytes = include_bytes!("../assets/app_icon.png");
        let img = image::load_from_memory(icon_bytes).ok()?.into_rgba8();
        let (w, h) = img.dimensions();
        let icon = Icon::from_rgba(img.into_raw(), w, h).ok()?;

        let menu = Menu::new();
        let show = MenuItem::new("Open AK820 Control", true, None);
        let quit = MenuItem::new("Quit", true, None);
        let show_id = show.id().clone();
        let quit_id = quit.id().clone();
        let _ = menu.append(&show);
        let _ = menu.append(&quit);

        let tray = TrayIconBuilder::new()
            .with_tooltip("AK820 Control")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .build()
            .ok()?;

        Some(Self { _tray: tray, show_id, quit_id })
    }

    pub fn poll(&self) -> Option<TrayAction> {
        while let Ok(evt) = MenuEvent::receiver().try_recv() {
            if evt.id == self.show_id {
                return Some(TrayAction::Show);
            }
            if evt.id == self.quit_id {
                return Some(TrayAction::Quit);
            }
        }
        while let Ok(evt) = TrayIconEvent::receiver().try_recv() {
            if matches!(evt, TrayIconEvent::DoubleClick { .. } | TrayIconEvent::Click { .. }) {
                return Some(TrayAction::Show);
            }
        }
        None
    }
}
