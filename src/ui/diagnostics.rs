//! Expert Diagnostics & Raw Protocol console: USB descriptors, decoded info,
//! region hex inspector, diff vs initial snapshot, raw 0xAA packet sender, and GitHub support report.

use eframe::egui;

use crate::device::protocol::{decode_info, hex_bytes, RegionDump, RegionKind};
use crate::device::transport::ConnectedDeviceMeta;
use crate::i18n::Lang;
use crate::theme::{card_frame, pill, Palette};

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

#[allow(clippy::too_many_arguments)]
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

    card_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(lang.t("Device Info & HID Descriptors", "Информация об устройстве и HID")).strong().size(14.5));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(lang.t("Copy Support Report", "Скопировать отчёт")).clicked() {
                    let report = build_support_report(meta, dump);
                    ui.ctx().copy_text(report);
                }
                if ui.small_button(lang.t("Re-read All Regions", "Перечитать все регионы")).clicked() {
                    action = DiagAction::RefreshAll;
                }
            });
        });
        ui.separator();

        ui.horizontal_wrapped(|ui| {
            if let Some(m) = meta {
                pill(ui, &format!("{:04X}:{:04X}", m.vid, m.pid), p.accent);
                pill(ui, if m.verified { lang.t("Verified HW", "Проверено") } else { lang.t("Compatible", "Совместимо") }, if m.verified { p.success } else { p.warning });
                ui.label(egui::RichText::new(format!("{} / {}  rev 0x{:04X}", m.usb_manufacturer, m.usb_product, m.bcd_release)).monospace().size(11.5));
            }
            ui.label(
                egui::RichText::new(format!(
                    "FW v{} (0x{:04X})  marker=0x{:02X}  macroCap={}B  mfr=0x{:04X}  hwProd=0x{:04X}  sw={}",
                    info.firmware, info.firmware_raw, info.flash_marker, info.macro_capacity, info.manufacturer_id, info.product_id_hw, info.switch_model
                ))
                .monospace()
                .size(11.5)
                .color(p.text_muted),
            );
        });
    });

    ui.add_space(6.0);

    ui.columns(2, |cols| {
        // Left: Region Hex Inspector
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(lang.t("Region Hex Inspector", "Дамп регионов памяти")).strong().size(13.5));
                if let Some(init) = initial_dump {
                    let diffs = dump.diff_regions(init);
                    if !diffs.is_empty() {
                        pill(ui, &format!("{} diff", diffs.len()), p.warning);
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                for &r in RegionKind::ALL {
                    let sel = state.selected_region == r;
                    if ui.selectable_label(sel, format!("0x{:02X} {}", r.read_cmd(), r.name())).clicked() {
                        state.selected_region = r;
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.small_button(lang.t("Read Region Now", "Считать регион")).clicked() {
                    action = DiagAction::ReadRegion(state.selected_region);
                }
                let data = dump.get(state.selected_region);
                ui.label(egui::RichText::new(format!("{} bytes", data.len())).monospace().size(11.0).color(p.text_muted));
            });
            ui.separator();
            let data = dump.get(state.selected_region);
            let mut text = String::new();
            for (row, chunk) in data.chunks(8).take(128).enumerate() {
                let hex = hex_bytes(chunk);
                let ascii: String = chunk.iter().map(|&b| if (0x20..=0x7E).contains(&b) { b as char } else { '.' }).collect();
                text.push_str(&format!("{:04X}:  {:<23}  {}\n", row * 8, hex, ascii));
            }
            if data.len() > 128 * 8 {
                text.push_str(&format!("... ({} more bytes)\n", data.len() - 128 * 8));
            }
            egui::ScrollArea::vertical().id_salt("diag_hex_scroll").max_height(260.0).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut text).font(egui::FontId::monospace(11.5)).desired_width(f32::INFINITY).interactive(false));
            });
        });

        // Right: Raw 0xAA Packet Console
        card_frame(p).show(&mut cols[1], |ui| {
            ui.label(egui::RichText::new(lang.t("Raw HID Packet Console (0xFF68)", "Сырая консоль HID (0xFF68)")).strong().size(13.5));
            ui.label(
                egui::RichText::new(lang.t(
                    "Expert tool: send custom 64-byte 0xAA reports directly. Byte 0 is forced to 0xAA.",
                    "Для опытных: отправка произвольных 64-байтных отчётов 0xAA напрямую в клавиатуру.",
                ))
                .size(11.0)
                .color(p.warning),
            );
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut state.raw_hex_input).font(egui::TextStyle::Monospace).desired_width(ui.available_width() - 80.0));
                if ui.button(lang.t("Send", "Отправить")).clicked() {
                    let mut pkt = [0u8; 64];
                    for (i, tok) in state.raw_hex_input.split_whitespace().take(64).enumerate() {
                        if let Ok(b) = u8::from_str_radix(tok.trim_start_matches("0x"), 16) {
                            pkt[i] = b;
                        }
                    }
                    pkt[0] = 0xAA;
                    state.raw_history.insert(0, (true, format!("TX 0x{:02X}", pkt[1]), hex_bytes(&pkt[..24])));
                    action = DiagAction::SendRaw(pkt);
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (lbl, cmd_hex) in [
                    ("Info (0x10)", "AA 10 30 00 00 00 01 00"),
                    ("Settings (0x11)", "AA 11 20 00 00 00 01 00"),
                    ("LED (0x13)", "AA 13 10 00 00 00 01 00"),
                    ("Status (0x62)", "AA 62 00 00 00 00 01 00"),
                ] {
                    if ui.small_button(lbl).clicked() {
                        state.raw_hex_input = cmd_hex.into();
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().id_salt("diag_raw_scroll").max_height(240.0).show(ui, |ui| {
                for (is_tx, summary, hex) in &state.raw_history {
                    let col = if *is_tx { p.accent } else { p.success };
                    ui.label(egui::RichText::new(summary).monospace().strong().size(11.0).color(col));
                    ui.label(egui::RichText::new(hex).monospace().size(10.5).color(p.text_muted));
                }
            });
        });
    });

    action
}

fn build_support_report(meta: Option<&ConnectedDeviceMeta>, dump: &RegionDump) -> String {
    let info = decode_info(&dump.info);
    let mut s = String::new();
    s.push_str("### AK820 Control Support Report\n");
    if let Some(m) = meta {
        s.push_str(&format!("- Device: {} ({:04X}:{:04X})\n", m.model_name, m.vid, m.pid));
        s.push_str(&format!("- USB Strings: {} / {} (bcdDevice 0x{:04X})\n", m.usb_manufacturer, m.usb_product, m.bcd_release));
        s.push_str(&format!("- Bulk 0xFF67: {}\n", m.has_bulk_ff67));
        s.push_str(&format!("- Interfaces: {}\n", m.all_interfaces.len()));
    }
    s.push_str(&format!("- Firmware: v{} (raw 0x{:04X})\n", info.firmware, info.firmware_raw));
    s.push_str(&format!("- Info (0x10): `{}`\n", hex_bytes(&dump.info[..24])));
    s.push_str(&format!("- Settings (0x11): `{}`\n", hex_bytes(&dump.settings[..16])));
    s.push_str(&format!("- LED (0x13): `{}`\n", hex_bytes(&dump.led)));
    s
}
