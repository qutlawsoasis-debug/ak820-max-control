//! Refined matte-carbon dark & clean neutral light themes with real font weight hierarchy.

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
    pub surface: Color32,
    pub surface_raised: Color32,
    pub hairline: Color32,
    pub text: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_text: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub red: Color32,
    pub chassis: Color32,
    pub plate: Color32,
    pub key_face: Color32,
    pub key_skirt: Color32,
    pub key_border: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(15, 15, 17),             // #0F0F11 matte carbon
            sidebar: Color32::from_rgb(19, 19, 22),        // #131316
            surface: Color32::from_rgb(24, 24, 27),        // #18181B
            surface_raised: Color32::from_rgb(33, 33, 37), // #212125
            hairline: Color32::from_rgb(44, 44, 49),       // #2C2C31
            text: Color32::from_rgb(244, 244, 245),        // #F4F4F5
            text_secondary: Color32::from_rgb(168, 168, 176),
            text_muted: Color32::from_rgb(113, 113, 122),
            accent: Color32::from_rgb(79, 142, 247),       // restrained steel blue
            accent_soft: Color32::from_rgba_unmultiplied(79, 142, 247, 32),
            accent_text: Color32::WHITE,
            green: Color32::from_rgb(52, 199, 119),
            amber: Color32::from_rgb(234, 179, 8),
            red: Color32::from_rgb(239, 68, 68),
            chassis: Color32::from_rgb(22, 22, 25),
            plate: Color32::from_rgb(13, 13, 15),
            key_face: Color32::from_rgb(38, 38, 43),
            key_skirt: Color32::from_rgb(24, 24, 28),
            key_border: Color32::from_rgb(54, 54, 60),
        }
    }

    pub fn light() -> Self {
        Self {
            bg: Color32::from_rgb(246, 246, 248),
            sidebar: Color32::from_rgb(252, 252, 253),
            surface: Color32::WHITE,
            surface_raised: Color32::from_rgb(240, 240, 244),
            hairline: Color32::from_rgb(222, 222, 228),
            text: Color32::from_rgb(24, 24, 27),
            text_secondary: Color32::from_rgb(82, 82, 91),
            text_muted: Color32::from_rgb(124, 124, 134),
            accent: Color32::from_rgb(37, 99, 235),
            accent_soft: Color32::from_rgba_unmultiplied(37, 99, 235, 24),
            accent_text: Color32::WHITE,
            green: Color32::from_rgb(22, 163, 74),
            amber: Color32::from_rgb(202, 138, 4),
            red: Color32::from_rgb(220, 38, 38),
            chassis: Color32::from_rgb(224, 224, 230),
            plate: Color32::from_rgb(206, 206, 214),
            key_face: Color32::from_rgb(253, 253, 255),
            key_skirt: Color32::from_rgb(228, 228, 234),
            key_border: Color32::from_rgb(198, 198, 208),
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
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.plate;
    visuals.faint_bg_color = p.surface_raised;
    visuals.window_stroke = Stroke::new(1.0_f32, p.hairline);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.hairline);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = p.surface_raised;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.hairline);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(
        p.text.r(),
        p.text.g(),
        p.text.b(),
        if mode == ThemeMode::Dark { 18 } else { 12 },
    );
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(p.text.r(), p.text.g(), p.text.b(), 60));
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = p.accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, p.text);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    match mode {
        ThemeMode::Dark => ctx.set_theme(egui::Theme::Dark),
        ThemeMode::Light => ctx.set_theme(egui::Theme::Light),
    }
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.window_margin = Margin::same(12);
    ctx.set_style(style);
}

/// Loads regular + semibold system UI fonts and monospace font with full Cyrillic coverage.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    for path in [
        r"C:\Windows\Fonts\segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("ui_regular".into(), FontData::from_owned(bytes).into());
            fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "ui_regular".into());
            break;
        }
    }

    for path in [
        r"C:\Windows\Fonts\seguisb.ttf",
        r"C:\Windows\Fonts\segoeuib.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("ui_semibold".into(), FontData::from_owned(bytes).into());
            fonts.families.insert(FontFamily::Name("semibold".into()), vec!["ui_semibold".into()]);
            break;
        }
    }

    for path in [
        r"C:\Windows\Fonts\consola.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("mono".into(), FontData::from_owned(bytes).into());
            fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "mono".into());
            break;
        }
    }

    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\seguisym.ttf") {
        fonts.font_data.insert("sym".into(), FontData::from_owned(bytes).into());
        fonts.families.entry(FontFamily::Proportional).or_default().push("sym".into());
    }

    ctx.set_fonts(fonts);
}

pub fn semibold_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn section_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.hairline))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(14))
}

pub fn row_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.bg)
        .stroke(Stroke::new(1.0_f32, p.hairline))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(10, 7))
}
