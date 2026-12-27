//! Diagnostics & raw HID protocol console.

use eframe::egui;

use crate::device::protocol::{decode_info, hex_bytes, RegionDump, RegionKind};
use crate::device::transport::ConnectedDeviceMeta;
use crate::i18n::Lang;
use crate::theme::{section_frame, Palette};
use crate::ui::widgets::{chip, divider, heading, primary_button};

pub struct DiagnosticsState {
    pub selected_region: RegionKind,
    pub raw_hex_input: String,
    pub raw_history: Vec<(bool, String, String)>,
}

impl Default for DiagnosticsState {
    fn default() -> Self {
        Self {
            selected_region: RegionKind::Info,
            raw_hex_input: "AA 10 30 00 00 00 01 00".into(),
            raw_history: Vec::new(),
        }
    }
}

pub enum DiagAction {
    None,
    RefreshAll,
    ReadRegion(RegionKind),
    SendRaw([u8; 64]),
}

pub fn show(
    ui: &mut egui::Ui,
    p: &Palette,
    lang: Lang,
    state: &mut DiagnosticsState,
    dump: &RegionDump,
    initial_dump: Option<&RegionDump>,
    meta: Option<&ConnectedDeviceMeta>,
) -> DiagAction {
    let mut action = DiagAction::None;
    let info = decode_info(&dump.info);

    section_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            heading(ui, p, lang.t("Device info", "Сведения об устройстве"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if chip(ui, p, lang.t("Copy report", "Копировать отчёт"), false).clicked() {
                    ui.ctx().copy_text(build_support_report(meta, dump));
                }
                if chip(ui, p, lang.t("Re-read all", "Перечитать всё"), false).clicked() {
                    action = DiagAction::RefreshAll;
                }
            });
        });
        divider(ui, p);
        let meta_line = if let Some(m) = meta {
            format!("{:04X}:{:04X}  ·  {} / {}  ·  rev 0x{:04X}", m.vid, m.pid, m.usb_manufacturer, m.usb_product, m.bcd_release)
        } else {
            "—".into()
        };
        ui.label(egui::RichText::new(format!("{meta_line}  ·  FW v{}  ·  marker 0x{:02X}  ·  macroCap {} B  ·  sw {}", info.firmware, info.flash_marker, info.macro_capacity, info.switch_model)).font(egui::FontId::monospace(11.5)).color(p.text_secondary));
    });

    ui.add_space(8.0);

    ui.columns(2, |cols| {
        section_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                heading(ui, p, lang.t("Memory regions", "Регионы памяти"));
                if let Some(init) = initial_dump {
                    let diffs = dump.diff_regions(init);
                    if !diffs.is_empty() {
                        ui.label(egui::RichText::new(format!("({} changed)", diffs.len())).size(11.5).color(p.amber));
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if chip(ui, p, lang.t("Read", "Считать"), false).clicked() {
                        action = DiagAction::ReadRegion(state.selected_region);
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                for &r in RegionKind::ALL {
                    if chip(ui, p, &format!("0x{:02X} {}", r.read_cmd(), r.name()), state.selected_region == r).clicked() {
                        state.selected_region = r;
                    }
                }
            });
            divider(ui, p);
            let data = dump.get(state.selected_region);
            let mut text = String::new();
            for (row, chunk) in data.chunks(8).take(128).enumerate() {
                let hex = hex_bytes(chunk);
                let ascii: String = chunk.iter().map(|&b| if (0x20..=0x7E).contains(&b) { b as char } else { '.' }).collect();
                text.push_str(&format!("{:04X}  {:<23}  {}\n", row * 8, hex, ascii));
            }
            if data.len() > 128 * 8 {
                text.push_str(&format!("... (+{} bytes)\n", data.len() - 128 * 8));
            }
            egui::ScrollArea::vertical().id_salt("diag_hex_v2").max_height(360.0).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut text).font(egui::FontId::monospace(11.5)).desired_width(f32::INFINITY).interactive(false));
            });
        });

        section_frame(p).show(&mut cols[1], |ui| {
            heading(ui, p, lang.t("Raw HID console", "Консоль HID"));
            ui.label(egui::RichText::new(lang.t("Send 64-byte 0xAA reports directly over 0xFF68.", "Отправка 64-байтных отчётов 0xAA по интерфейсу 0xFF68.")).size(11.5).color(p.text_muted));
            divider(ui, p);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut state.raw_hex_input).font(egui::FontId::monospace(11.5)).desired_width(ui.available_width() - 80.0));
                if primary_button(ui, p, lang.t("Send", "Отправить"), true).clicked() {
                    let mut pkt = [0u8; 64];
                    for (i, tok) in state.raw_hex_input.split_whitespace().take(64).enumerate() {
                        if let Ok(b) = u8::from_str_radix(tok.trim_start_matches("0x"), 16) { pkt[i] = b; }
                    }
                    pkt[0] = 0xAA;
                    state.raw_history.insert(0, (true, format!("TX 0x{:02X}", pkt[1]), hex_bytes(&pkt[..24])));
                    action = DiagAction::SendRaw(pkt);
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (lbl, hex) in [
                    ("0x10 Info", "AA 10 30 00 00 00 01 00"),
                    ("0x11 Settings", "AA 11 20 00 00 00 01 00"),
                    ("0x13 LED", "AA 13 10 00 00 00 01 00"),
                    ("0x62 Status", "AA 62 00 00 00 00 01 00"),
                ] {
                    if chip(ui, p, lbl, false).clicked() { state.raw_hex_input = hex.into(); }
                }
            });
            divider(ui, p);
            egui::ScrollArea::vertical().id_salt("diag_raw_v2").max_height(310.0).show(ui, |ui| {
                for (is_tx, summary, hex) in &state.raw_history {
                    ui.label(egui::RichText::new(summary).font(egui::FontId::monospace(11.0)).color(if *is_tx { p.accent } else { p.green }));
                    ui.label(egui::RichText::new(hex).font(egui::FontId::monospace(10.5)).color(p.text_muted));
                }
            });
        });
    });

    action
}

fn build_support_report(meta: Option<&ConnectedDeviceMeta>, dump: &RegionDump) -> String {
    let info = decode_info(&dump.info);
    let mut s = String::from("### AK820 Control Support Report\n");
    if let Some(m) = meta {
        s.push_str(&format!("- Device: {} ({:04X}:{:04X})\n", m.model_name, m.vid, m.pid));
        s.push_str(&format!("- USB Strings: {} / {} (bcdDevice 0x{:04X})\n", m.usb_manufacturer, m.usb_product, m.bcd_release));
        s.push_str(&format!("- Bulk 0xFF67: {}\n", m.has_bulk_ff67));
    }
    s.push_str(&format!("- Firmware: v{} (raw 0x{:04X})\n", info.firmware, info.firmware_raw));
    s.push_str(&format!("- Info (0x10): `{}`\n", hex_bytes(&dump.info[..24])));
    s.push_str(&format!("- Settings (0x11): `{}`\n", hex_bytes(&dump.settings[..16])));
    s.push_str(&format!("- LED (0x13): `{}`\n", hex_bytes(&dump.led)));
    s
}
