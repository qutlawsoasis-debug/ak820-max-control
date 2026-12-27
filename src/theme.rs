//! Modern matte-graphite dark & clean light themes + Cyrillic-ready system font loading.

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Margin, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub card_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_dim: Color32,
    pub accent_text: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub keycap_top: Color32,
    pub keycap_bottom: Color32,
    pub keycap_border: Color32,
    pub keycap_selected: Color32,
    pub board_case: Color32,
    pub board_inner: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(13, 17, 24),
            sidebar: Color32::from_rgb(18, 23, 33),
            card: Color32::from_rgb(23, 29, 41),
            card_alt: Color32::from_rgb(30, 38, 53),
            border: Color32::from_rgb(44, 55, 76),
            text: Color32::from_rgb(232, 238, 247),
            text_muted: Color32::from_rgb(142, 157, 182),
            accent: Color32::from_rgb(38, 214, 245),
            accent_dim: Color32::from_rgba_unmultiplied(38, 214, 245, 42),
            accent_text: Color32::from_rgb(9, 18, 26),
            success: Color32::from_rgb(56, 214, 138),
            warning: Color32::from_rgb(250, 190, 56),
            danger: Color32::from_rgb(245, 92, 108),
            keycap_top: Color32::from_rgb(42, 51, 68),
            keycap_bottom: Color32::from_rgb(28, 34, 47),
            keycap_border: Color32::from_rgb(63, 77, 102),
            keycap_selected: Color32::from_rgb(38, 214, 245),
            board_case: Color32::from_rgb(18, 22, 31),
            board_inner: Color32::from_rgb(11, 14, 20),
        }
    }

    pub fn light() -> Self {
        Self {
            bg: Color32::from_rgb(242, 245, 250),
            sidebar: Color32::from_rgb(252, 253, 255),
            card: Color32::from_rgb(255, 255, 255),
            card_alt: Color32::from_rgb(234, 240, 248),
            border: Color32::from_rgb(210, 219, 232),
            text: Color32::from_rgb(20, 26, 38),
            text_muted: Color32::from_rgb(96, 110, 134),
            accent: Color32::from_rgb(0, 148, 184),
            accent_dim: Color32::from_rgba_unmultiplied(0, 148, 184, 34),
            accent_text: Color32::WHITE,
            success: Color32::from_rgb(22, 163, 98),
            warning: Color32::from_rgb(209, 135, 10),
            danger: Color32::from_rgb(214, 58, 72),
            keycap_top: Color32::from_rgb(250, 252, 255),
            keycap_bottom: Color32::from_rgb(228, 234, 243),
            keycap_border: Color32::from_rgb(192, 204, 222),
            keycap_selected: Color32::from_rgb(0, 148, 184),
            board_case: Color32::from_rgb(220, 227, 238),
            board_inner: Color32::from_rgb(202, 211, 225),
        }
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let p = Palette::for_mode(mode);
    let mut visuals = match mode {
        ThemeMode::Dark => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.card;
    visuals.extreme_bg_color = p.board_inner;
    visuals.faint_bg_color = p.card_alt;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.selection.bg_fill = p.accent_dim;
    visuals.selection.stroke = Stroke::new(1.5_f32, p.accent);

    visuals.widgets.noninteractive.bg_fill = p.card;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = p.card_alt;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = p.accent_dim;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = p.accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, p.text);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    match mode {
        ThemeMode::Dark => ctx.set_theme(egui::Theme::Dark),
        ThemeMode::Light => ctx.set_theme(egui::Theme::Light),
    }
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(7.0, 6.0);
    style.spacing.button_padding = egui::vec2(11.0, 5.0);
    style.spacing.window_margin = Margin::same(12);
    ctx.set_style(style);
}

/// Loads clean system fonts with full Cyrillic & Unicode symbol coverage (Windows Segoe UI + Consolas).
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let ui_candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ];
    for path in ui_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("system_ui".into(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "system_ui".into());
            break;
        }
    }

    let mono_candidates = [
        r"C:\Windows\Fonts\consola.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("system_mono".into(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "system_mono".into());
            break;
        }
    }

    // Add Segoe UI Symbol fallback for crisp arrows/glyphs on Windows.
    let sym_candidates = [r"C:\Windows\Fonts\seguisym.ttf"];
    for path in sym_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("system_sym".into(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .push("system_sym".into());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

pub fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
}

pub fn subtle_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.card_alt)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
}

pub fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36);
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, color))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).color(color).size(11.5).strong());
        });
}
