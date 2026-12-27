//! Full command-line interface built into the same executable (`ak820-max-control.exe <subcommand>`).

use anyhow::{bail, Result};

use crate::device::protocol::{
    self, cmd, decode_info, decode_led, decode_rt, decode_settings, encode_led, hex_bytes,
    KeyRt, RegionKind, RT_FLAG_CONTINUOUS,
};
use crate::device::transport::{
    self, enumerate_interfaces, HidTransport, RealHidTransport,
};
use crate::device::{catalog, layout};

pub fn is_cli_invocation(args: &[String]) -> bool {
    let Some(first) = args.get(1) else { return false };
    !first.starts_with("--screenshot")
        && !first.starts_with("--demo")
        && !first.starts_with("--minimized")
        && !first.starts_with("--tab")
        && !first.starts_with("--lang")
        && !first.starts_with("--stream")
}

pub fn run(args: &[String]) -> Result<()> {
    let sub = args.get(1).map(String::as_str).unwrap_or("help");
    match sub {
        "help" | "-h" | "--help" => {
            print_help();
            Ok(())
        }
        "list" => {
            let devs = enumerate_interfaces(Some((0x0C45, 0x80B1)))
                .unwrap_or_default();
            if devs.is_empty() {
                println!("No 0C45:80B1 devices found; listing all 0xFF68 vendor interfaces:");
                for d in enumerate_interfaces(None)? {
                    if d.usage_page == catalog::CONFIG_USAGE_PAGE {
                        println!(
                            "  {:04X}:{:04X}  {} / {}  IF={} UP=0x{:04X} U=0x{:04X}",
                            d.vid, d.pid, d.manufacturer, d.product, d.interface_number, d.usage_page, d.usage
                        );
                    }
                }
            } else {
                for d in devs {
                    println!(
                        "  {:04X}:{:04X}  {} / {}  IF={} UP=0x{:04X} U=0x{:04X} rev=0x{:04X}",
                        d.vid, d.pid, d.manufacturer, d.product, d.interface_number, d.usage_page, d.usage, d.release
                    );
                }
            }
            Ok(())
        }
        "info" => {
            let mut tr = RealHidTransport::open_auto(None)?;
            let meta = tr.meta().clone();
            let raw = transport::read_region(&mut tr, RegionKind::Info, None)?;
            let info = decode_info(&raw);
            let s_raw = transport::read_region(&mut tr, RegionKind::Settings, None)?;
            let s = decode_settings(&s_raw);
            let l_raw = transport::read_region(&mut tr, RegionKind::Led, None)?;
            let led = decode_led(&l_raw);
            println!("Model:         {} ({:04X}:{:04X})", meta.model_name, meta.vid, meta.pid);
            println!("USB Strings:   {} / {} (bcdDevice 0x{:04X})", meta.usb_manufacturer, meta.usb_product, meta.bcd_release);
            println!("Firmware:      v{} (raw 0x{:04X}, flash marker 0x{:02X})", info.firmware, info.firmware_raw, info.flash_marker);
            println!("Macro Cap:     {} bytes", info.macro_capacity);
            println!("Switch Model:  {}", info.switch_model);
            println!("Bulk 0xFF67:   {} (tftMaxFrames={}, tftDir={})", meta.has_bulk_ff67, info.tft_max_frames, info.tft_direction);
            println!("Polling:       {} ({})", s.polling_label(), s.polling);
            println!("Sleep:         {} min", s.sleep_minutes);
            println!("Dead Zones:    top {:.2} mm / bottom {:.2} mm", s.top_dead_zone as f32 / 100.0, s.bottom_dead_zone as f32 / 100.0);
            println!("Flags:         stability={} adaptive_calib={} all_key_wake={}", s.stability, s.adaptive_calibration, s.all_key_wake);
            println!("LED:           effect=0x{:02X} ({}) rgb=#{:02X}{:02X}{:02X} br={} spd={} dir={} rainbow={}",
                led.effect, protocol::effect_def(led.effect).name_en, led.r, led.g, led.b, led.brightness, led.speed, led.direction, led.rainbow);
            Ok(())
        }
        "dump" => {
            let out = args.get(2).map(String::as_str).unwrap_or("ak820_dump.json");
            let mut tr = RealHidTransport::open_auto(None)?;
            let dump = transport::read_all_regions(&mut tr)?;
            let json = serde_json::to_string_pretty(&dump)?;
            std::fs::write(out, json)?;
            println!("Saved full device dump to {out}");
            Ok(())
        }
        "restore" => {
            let Some(path) = args.get(2) else {
                bail!("Usage: restore <dump.json>");
            };
            let dump: protocol::RegionDump = serde_json::from_str(&std::fs::read_to_string(path)?)?;
            let mut tr = RealHidTransport::open_auto(None)?;
            for kind in [
                RegionKind::Settings,
                RegionKind::Keys,
                RegionKind::Led,
                RegionKind::Colors,
                RegionKind::Macros,
                RegionKind::Rt,
                RegionKind::Dks,
            ] {
                transport::write_region(&mut tr, kind, dump.get(kind), false)?;
                println!("Restored {}", kind.name());
            }
            transport::send_command(&mut tr, cmd::COMMIT, &[])?;
            println!("Committed all regions.");
            Ok(())
        }
        "led" => {
            let Some(mode_arg) = args.get(2) else {
                bail!("Usage: led <effect_id_or_name> [RRGGBB] [brightness 1-5] [speed 1-5] [rainbow 0|1]");
            };
            let effect = parse_effect(mode_arg)?;
            let (r, g, b) = if let Some(hex) = args.get(3) { parse_hex_rgb(hex)? } else { (0x26, 0xD6, 0xF5) };
            let brightness = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(5);
            let speed = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(3);
            let rainbow = args.get(6).map(|s| s == "1" || s == "true").unwrap_or(false);
            let mut tr = RealHidTransport::open_auto(None)?;
            let prev = transport::read_region(&mut tr, RegionKind::Led, None)?;
            let next = encode_led(&prev, protocol::LedState { effect, r, g, b, rainbow, brightness, speed, direction: 0 });
            transport::write_region(&mut tr, RegionKind::Led, &next, true)?;
            println!("LED updated: effect=0x{effect:02X} #{r:02X}{g:02X}{b:02X} br={brightness} spd={speed}");
            Ok(())
        }
        "rt" => {
            let mut tr = RealHidTransport::open_auto(None)?;
            let limits = catalog::find_by_vid_pid(tr.meta().vid, tr.meta().pid)
                .map(|m| m.limits)
                .unwrap_or_default();
            let raw = transport::read_region(&mut tr, RegionKind::Rt, None)?;
            if let (Some(act_s), Some(press_s)) = (args.get(2), args.get(3)) {
                let act: u16 = (act_s.parse::<f32>()? * 100.0).round() as u16;
                let press: u16 = (press_s.parse::<f32>()? * 100.0).round() as u16;
                let rel: u16 = args
                    .get(4)
                    .map(|s| s.parse::<f32>().map(|v| (v * 100.0).round() as u16))
                    .transpose()?
                    .unwrap_or(press);
                let mut next = raw.clone();
                for id in layout::all_ids() {
                    let cur = decode_rt(&next, id, limits);
                    protocol::set_rt(
                        &mut next,
                        id,
                        KeyRt {
                            switch_type: cur.switch_type,
                            flags: cur.flags | RT_FLAG_CONTINUOUS,
                            actuation: act,
                            press,
                            release: rel,
                        },
                        limits,
                    );
                }
                transport::write_region(&mut tr, RegionKind::Rt, &next, true)?;
                println!("Set all 82 keys: actuation={:.2}mm press={:.2}mm release={:.2}mm", act as f32 / 100.0, press as f32 / 100.0, rel as f32 / 100.0);
            } else {
                for &id in layout::WASD_IDS {
                    let k = decode_rt(&raw, id, limits);
                    println!(
                        "{:<5} (id={id:>3}): act={:.2}mm press={:.2}mm release={:.2}mm flags=0x{:02X} sw={}",
                        layout::key_label(id),
                        k.actuation as f32 / 100.0,
                        k.press as f32 / 100.0,
                        k.release as f32 / 100.0,
                        k.flags,
                        k.switch_type
                    );
                }
            }
            Ok(())
        }
        "stream" => {
            let count: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
            let calib = args.get(3).map(|s| s == "calib").unwrap_or(false);
            let (start_c, stop_c) = if calib { (cmd::CALIB_START, cmd::CALIB_END) } else { (cmd::SIM_START, cmd::SIM_STOP) };
            let mut tr = RealHidTransport::open_auto(None)?;
            tr.write_report(&protocol::build_command(start_c, &[]))?;
            let samples = transport::parse_stream_batch(&mut tr, count, 1000)?;
            println!("Mode={} received {} samples:", if calib { "calib(0x64)" } else { "sim(0x66)" }, samples.len());
            for s in samples {
                println!(
                    "  {:<5} (id={:>3}) cal={} rest={} bot={} live={} travel={:.2}mm stroke={:.1}mm",
                    layout::key_label(s.key_id), s.key_id, s.calibrated, s.rest_adc, s.bottom_adc, s.live_adc, s.travel_mm(), s.stroke_mm()
                );
            }
            let _ = tr.write_report(&protocol::build_command(stop_c, &[]));
            for _ in 0..80 {
                match tr.read_report_timeout(5) {
                    Ok(Some(rx)) if rx[1] == 0x55 && rx[2] == stop_c => break,
                    Ok(Some(_)) => {}
                    _ => break,
                }
            }
            Ok(())
        }
        "raw" => {
            let hex_str = args[2..].join(" ");
            let mut bytes = [0u8; 64];
            for (i, tok) in hex_str.split_whitespace().take(64).enumerate() {
                bytes[i] = u8::from_str_radix(tok.trim_start_matches("0x"), 16)?;
            }
            let mut tr = RealHidTransport::open_auto(None)?;
            let rx = transport::send_raw_report(&mut tr, bytes)?;
            println!("RX: {}", hex_bytes(&rx[1..]));
            Ok(())
        }
        other => {
            eprintln!("Unknown command: {other}");
            print_help();
            Ok(())
        }
    }
}

fn parse_effect(s: &str) -> Result<u8> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return Ok(u8::from_str_radix(hex, 16)?);
    }
    if let Ok(n) = s.parse::<u8>() {
        return Ok(n);
    }
    let low = s.to_lowercase();
    for e in protocol::EFFECTS {
        if e.name_en.to_lowercase().contains(&low) || e.name_ru.to_lowercase().contains(&low) {
            return Ok(e.id);
        }
    }
    bail!("Unknown LED effect: {s}")
}

fn parse_hex_rgb(s: &str) -> Result<(u8, u8, u8)> {
    let h = s.trim_start_matches('#');
    if h.len() != 6 {
        bail!("Expected RRGGBB hex color, got {s}");
    }
    Ok((
        u8::from_str_radix(&h[0..2], 16)?,
        u8::from_str_radix(&h[2..4], 16)?,
        u8::from_str_radix(&h[4..6], 16)?,
    ))
}

fn print_help() {
    println!(
        "AK820 Control CLI (AJAZZ AK820 MAX HE / Sonix HE)\n\
         Usage:\n\
         \x20 ak820-max-control                         Launch GUI\n\
         \x20 ak820-max-control --demo                  Launch GUI in virtual demo mode\n\
         \x20 ak820-max-control list                    List matching HID interfaces\n\
         \x20 ak820-max-control info                    Show firmware, polling, RT & LED info\n\
         \x20 ak820-max-control dump [file.json]        Save full keyboard snapshot\n\
         \x20 ak820-max-control restore <file.json>     Restore snapshot to keyboard\n\
         \x20 ak820-max-control led <fx> [RRGGBB] [br] [spd] [rainbow]\n\
         \x20 ak820-max-control rt [act_mm] [press_mm] [rel_mm]\n\
         \x20 ak820-max-control stream [count]          Read live Hall-effect travel packets\n\
         \x20 ak820-max-control raw <hex bytes...>      Send raw 0xAA report and print reply"
    );
}
