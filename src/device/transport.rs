//! HID transport abstraction: real cross-platform `hidapi` backend + deterministic in-memory demo transport.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};
use hidapi::{HidApi, HidDevice};

use super::catalog::{self, BULK_USAGE_PAGE, CONFIG_USAGE, CONFIG_USAGE_PAGE};
use super::layout;
use super::protocol::{
    self, cmd, parse_reply, strip_report_id, RegionDump, RegionKind, SensorSample, CHUNK_LEN,
    MAGIC_RX, REPORT_LEN, SETTINGS_WRITE_LEN,
};

#[derive(Debug, Clone)]
pub struct FoundDevice {
    #[allow(dead_code)]
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    pub manufacturer: String,
    pub product: String,
    pub release: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub interface_number: i32,
}

#[derive(Debug, Clone)]
pub struct ConnectedDeviceMeta {
    pub model_name: String,
    pub vid: u16,
    pub pid: u16,
    pub usb_manufacturer: String,
    pub usb_product: String,
    pub bcd_release: u16,
    #[allow(dead_code)]
    pub verified: bool,
    pub has_bulk_ff67: bool,
    pub is_demo: bool,
    #[allow(dead_code)]
    pub path: String,
    #[allow(dead_code)]
    pub all_interfaces: Vec<FoundDevice>,
}

pub trait HidTransport: Send {
    fn meta(&self) -> &ConnectedDeviceMeta;
    fn write_report(&mut self, report: &[u8; REPORT_LEN]) -> Result<()>;
    fn read_report_timeout(&mut self, timeout_ms: i32) -> Result<Option<[u8; REPORT_LEN]>>;
}

pub fn enumerate_interfaces(vid_filter: Option<(u16, u16)>) -> Result<Vec<FoundDevice>> {
    let api = HidApi::new().context("Failed to initialize hidapi")?;
    let mut out = Vec::new();
    for info in api.device_list() {
        let vid = info.vendor_id();
        let pid = info.product_id();
        let up = info.usage_page();
        if let Some((tv, tp)) = vid_filter {
            if vid != tv || pid != tp {
                continue;
            }
        } else if up != CONFIG_USAGE_PAGE {
            continue;
        }
        out.push(FoundDevice {
            path: info.path().to_string_lossy().into_owned(),
            vid,
            pid,
            manufacturer: info.manufacturer_string().unwrap_or("").to_string(),
            product: info.product_string().unwrap_or("").to_string(),
            release: info.release_number(),
            usage_page: up,
            usage: info.usage(),
            interface_number: info.interface_number(),
        });
    }
    Ok(out)
}

pub struct RealHidTransport {
    dev: HidDevice,
    meta: ConnectedDeviceMeta,
}

impl RealHidTransport {
    pub fn open_auto(target: Option<(u16, u16)>) -> Result<Self> {
        let api = HidApi::new().context("Failed to initialize hidapi")?;

        // Filter strictly by VID/PID/usage BEFORE reading USB string descriptors,
        // so unrelated/sleeping HID devices can never stall enumeration.
        let mut chosen_raw = None;
        let mut matching_raw = Vec::new();
        for info in api.device_list() {
            let vid = info.vendor_id();
            let pid = info.product_id();
            let is_match = if let Some((tv, tp)) = target {
                vid == tv && pid == tp
            } else {
                catalog::find_by_vid_pid(vid, pid).is_some()
            };
            if !is_match {
                continue;
            }
            let up = info.usage_page();
            let u = info.usage();
            let ifn = info.interface_number();
            matching_raw.push((
                info.path().to_string_lossy().into_owned(),
                vid,
                pid,
                info.release_number(),
                up,
                u,
                ifn,
            ));
            if (up == CONFIG_USAGE_PAGE && u == CONFIG_USAGE) || (up == 0 && ifn == 2) {
                let rank = if vid == 0x0C45 && pid == 0x80B1 { 0 } else { 1 };
                if chosen_raw.as_ref().map(|(r, _)| rank < *r).unwrap_or(true) {
                    chosen_raw = Some((rank, matching_raw.len() - 1));
                }
            }
        }

        let Some((_, idx)) = chosen_raw else {
            return Err(anyhow!(
                "No compatible keyboard found over USB (FF68:0061). Connect with the USB cable."
            ));
        };
        let (path, vid, pid, release, _, _, _) = matching_raw[idx].clone();

        let cpath = std::ffi::CString::new(path.as_str()).context("Invalid HID device path")?;
        let dev = api
            .open_path(&cpath)
            .with_context(|| format!("Failed to open HID device {:04X}:{:04X}", vid, pid))?;

        let usb_manufacturer = dev.get_manufacturer_string().ok().flatten().unwrap_or_default();
        let usb_product = dev.get_product_string().ok().flatten().unwrap_or_default();

        let matching_ifaces: Vec<FoundDevice> = matching_raw
            .into_iter()
            .filter(|(_, v, p, _, _, _, _)| *v == vid && *p == pid)
            .map(|(p, v, pd, rel, up, u, ifn)| FoundDevice {
                path: p,
                vid: v,
                pid: pd,
                manufacturer: usb_manufacturer.clone(),
                product: usb_product.clone(),
                release: rel,
                usage_page: up,
                usage: u,
                interface_number: ifn,
            })
            .collect();
        let has_bulk_ff67 = matching_ifaces
            .iter()
            .any(|d| d.usage_page == BULK_USAGE_PAGE || d.interface_number == 3);
        let model = catalog::find_by_vid_pid(vid, pid);

        let meta = ConnectedDeviceMeta {
            model_name: model
                .map(|m| m.name.to_string())
                .unwrap_or_else(|| {
                    if usb_product.is_empty() {
                        format!("Sonix HE {vid:04X}:{pid:04X}")
                    } else {
                        usb_product.clone()
                    }
                }),
            vid,
            pid,
            usb_manufacturer,
            usb_product,
            bcd_release: release,
            verified: model.map(|m| m.verified).unwrap_or(false),
            has_bulk_ff67,
            is_demo: false,
            path,
            all_interfaces: matching_ifaces,
        };
        Ok(Self { dev, meta })
    }
}

impl HidTransport for RealHidTransport {
    fn meta(&self) -> &ConnectedDeviceMeta {
        &self.meta
    }

    fn write_report(&mut self, report: &[u8; REPORT_LEN]) -> Result<()> {
        let written = self.dev.write(report).context("HID write failed")?;
        if written == 0 {
            return Err(anyhow!("HID write returned 0 bytes"));
        }
        Ok(())
    }

    fn read_report_timeout(&mut self, timeout_ms: i32) -> Result<Option<[u8; REPORT_LEN]>> {
        let mut buf = [0u8; REPORT_LEN];
        let n = self
            .dev
            .read_timeout(&mut buf, timeout_ms)
            .context("HID read failed")?;
        if n == 0 {
            return Ok(None);
        }
        if n == REPORT_LEN - 1 {
            // Some backends omit report ID 0 on input; normalize by shifting right.
            buf.copy_within(0..n, 1);
            buf[0] = 0;
        }
        Ok(Some(buf))
    }
}

/// Deterministic in-memory fake keyboard for offline testing, demos, and automated screenshots.
pub struct DemoTransport {
    meta: ConnectedDeviceMeta,
    dump: RegionDump,
    queue: VecDeque<[u8; REPORT_LEN]>,
    streaming: bool,
    sim_cursor: usize,
    phase: f32,
}

impl DemoTransport {
    pub fn new() -> Self {
        let dump = RegionDump::demo();
        let meta = ConnectedDeviceMeta {
            model_name: "AJAZZ AK820 MAX HE (Demo)".to_string(),
            vid: 0x0C45,
            pid: 0x80B1,
            usb_manufacturer: "KEYBOARD".to_string(),
            usb_product: "AK820MAX".to_string(),
            bcd_release: 0x0106,
            verified: true,
            has_bulk_ff67: true,
            is_demo: true,
            path: "demo://virtual-ak820max".to_string(),
            all_interfaces: vec![],
        };
        Self {
            meta,
            dump,
            queue: VecDeque::new(),
            streaming: false,
            sim_cursor: 0,
            phase: 0.0,
        }
    }

    fn push_reply(&mut self, command: u8, len: u8, offset: u16, payload: &[u8]) {
        let mut r = [0u8; REPORT_LEN];
        r[0] = 0;
        r[1] = MAGIC_RX;
        r[2] = command;
        r[3] = len;
        r[4] = (offset & 0xFF) as u8;
        r[5] = ((offset >> 8) & 0xFF) as u8;
        r[7] = 1;
        let n = payload.len().min(CHUNK_LEN);
        r[9..9 + n].copy_from_slice(&payload[..n]);
        self.queue.push_back(r);
    }

    fn next_stream_packet(&mut self) -> [u8; REPORT_LEN] {
        let keys = layout::KEYS;
        let k = &keys[self.sim_cursor % keys.len()];
        self.sim_cursor = self.sim_cursor.wrapping_add(1);
        if self.sim_cursor % keys.len() == 0 {
            self.phase += 0.08;
        }
        let travel_f = match k.id {
            34 => ((self.phase * 1.4).sin() * 0.5 + 0.5) * 340.0, // W animated
            49 => ((self.phase * 1.1 + 1.2).sin() * 0.5 + 0.5) * 280.0, // A
            51 => ((self.phase * 1.1 + 4.3).sin() * 0.5 + 0.5) * 240.0, // D
            83 => ((self.phase * 0.6).sin().max(0.0)) * 340.0, // Space
            _ => (self.phase * 0.3 + k.id as f32).sin().abs() * 3.0,
        };
        let travel = travel_f.round() as u16;
        let rest_adc: u16 = 2490 + ((k.id as u16 * 13) % 55);
        let bottom_adc: u16 = 1360 + ((k.id as u16 * 17) % 80);
        let frac = (travel as f32 / 340.0).clamp(0.0, 1.0);
        let live_adc = (rest_adc as f32 - (rest_adc - bottom_adc) as f32 * frac) as u16;

        let mut r = [0u8; REPORT_LEN];
        r[1] = MAGIC_RX;
        r[2] = cmd::EVENT_SENSOR;
        r[3] = k.id;
        r[4] = if k.id == 106 { 0 } else { 1 }; // Show 1 uncalibrated key in demo
        r[5..7].copy_from_slice(&rest_adc.to_le_bytes());
        let bot_packed = bottom_adc | if k.id == 106 { 0 } else { 0x8000 };
        r[7..9].copy_from_slice(&bot_packed.to_le_bytes());
        r[9..11].copy_from_slice(&live_adc.to_le_bytes());
        r[11..13].copy_from_slice(&travel.to_le_bytes());
        r[13] = 34;
        r
    }
}

impl HidTransport for DemoTransport {
    fn meta(&self) -> &ConnectedDeviceMeta {
        &self.meta
    }

    fn write_report(&mut self, report: &[u8; REPORT_LEN]) -> Result<()> {
        let pkt = strip_report_id(report);
        let c = pkt[1];
        let len = pkt[2] as usize;
        let off = u16::from_le_bytes([pkt[3], pkt[4]]) as usize;
        match c {
            cmd::CALIB_START | cmd::SIM_START => {
                self.streaming = true;
                self.push_reply(c, 0, 0, &[]);
            }
            cmd::CALIB_END | cmd::SIM_STOP => {
                self.streaming = false;
                self.push_reply(c, 0, 0, &[]);
            }
            cmd::COMMIT | cmd::STATUS | cmd::KEY_STATUS => {
                self.push_reply(c, pkt[2], off as u16, &pkt[8..8 + len.min(CHUNK_LEN)]);
            }
            cmd::RESET => {
                let arg = pkt[2];
                if arg == 0xFF {
                    self.dump = RegionDump::empty();
                    self.dump.info = RegionDump::demo().info;
                }
                self.push_reply(c, arg, 0, &[]);
            }
            other => {
                if let Some(kind) = RegionKind::ALL.iter().copied().find(|k| k.read_cmd() == other) {
                    let slice = {
                        let src = self.dump.get(kind);
                        let end = (off + len).min(src.len());
                        if off < src.len() { src[off..end].to_vec() } else { Vec::new() }
                    };
                    self.push_reply(other, slice.len() as u8, off as u16, &slice);
                } else if let Some(kind) = RegionKind::ALL.iter().copied().find(|k| k.write_cmd() == Some(other)) {
                    let dst = self.dump.get_mut(kind);
                    let n = len.min(CHUNK_LEN).min(dst.len().saturating_sub(off));
                    if n > 0 {
                        dst[off..off + n].copy_from_slice(&pkt[8..8 + n]);
                    }
                    self.push_reply(other, len as u8, off as u16, &pkt[8..8 + n]);
                } else {
                    self.push_reply(other, pkt[2], off as u16, &pkt[8..8 + len.min(CHUNK_LEN)]);
                }
            }
        }
        Ok(())
    }

    fn read_report_timeout(&mut self, timeout_ms: i32) -> Result<Option<[u8; REPORT_LEN]>> {
        if let Some(r) = self.queue.pop_front() {
            return Ok(Some(r));
        }
        if self.streaming {
            if timeout_ms > 0 {
                std::thread::sleep(Duration::from_millis(1));
            }
            return Ok(Some(self.next_stream_packet()));
        }
        Ok(None)
    }
}

// ---------- High-level protocol helpers over any HidTransport ----------

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct PacketLogEntry {
    pub tx: bool,
    pub cmd: u8,
    pub offset: u16,
    pub len: u8,
    pub hex: String,
}

fn await_reply(
    tr: &mut dyn HidTransport,
    expected_cmd: u8,
    expected_offset: u16,
    timeout: Duration,
) -> Result<[u8; REPORT_LEN]> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if let Some(raw) = tr.read_report_timeout(25)? {
            if let Some(parsed) = parse_reply(&raw) {
                if parsed.cmd == expected_cmd && parsed.offset == expected_offset {
                    return Ok(raw);
                }
            }
        }
    }
    Err(anyhow!(
        "Timed out waiting for reply to cmd 0x{expected_cmd:02X} (offset {expected_offset})"
    ))
}

pub fn read_region(
    tr: &mut dyn HidTransport,
    kind: RegionKind,
    log: Option<&mut Vec<PacketLogEntry>>,
) -> Result<Vec<u8>> {
    let total = kind.size();
    let mut out = Vec::with_capacity(total);
    let mut off = 0usize;
    let mut log = log;
    while off < total {
        let chunk = (total - off).min(CHUNK_LEN);
        let last = off + chunk >= total;
        let tx = protocol::build_packet(kind.read_cmd(), off as u16, chunk as u8, last, &[]);
        if let Some(l) = log.as_deref_mut() {
            l.push(PacketLogEntry {
                tx: true,
                cmd: kind.read_cmd(),
                offset: off as u16,
                len: chunk as u8,
                hex: protocol::hex_bytes(&tx[1..17]),
            });
        }
        let mut attempt = 0;
        let rx = loop {
            attempt += 1;
            tr.write_report(&tx)?;
            match await_reply(tr, kind.read_cmd(), off as u16, Duration::from_millis(900)) {
                Ok(r) => break r,
                Err(_) if attempt < 3 => continue,
                Err(e) => return Err(e),
            }
        };
        if let Some(l) = log.as_deref_mut() {
            l.push(PacketLogEntry {
                tx: false,
                cmd: kind.read_cmd(),
                offset: off as u16,
                len: chunk as u8,
                hex: protocol::hex_bytes(&rx[1..17]),
            });
        }
        let parsed = parse_reply(&rx).ok_or_else(|| anyhow!("Invalid reply"))?;
        let copy_len = chunk.min(parsed.payload.len());
        out.extend_from_slice(&parsed.payload[..copy_len]);
        if copy_len < chunk {
            out.resize(off + chunk, 0);
        }
        // Early stop on empty macro region past the 400-byte index table.
        if kind == RegionKind::Macros && off >= 400 && parsed.payload.iter().all(|&b| b == 0) {
            out.resize(total, 0);
            break;
        }
        off += chunk;
    }
    Ok(out)
}

pub fn read_all_regions(tr: &mut dyn HidTransport) -> Result<RegionDump> {
    Ok(RegionDump {
        info: read_region(tr, RegionKind::Info, None)?,
        settings: read_region(tr, RegionKind::Settings, None)?,
        keys: read_region(tr, RegionKind::Keys, None)?,
        led: read_region(tr, RegionKind::Led, None)?,
        colors: read_region(tr, RegionKind::Colors, None)?,
        macros: read_region(tr, RegionKind::Macros, None)?,
        fn_layer: read_region(tr, RegionKind::FnLayer, None)?,
        rt: read_region(tr, RegionKind::Rt, None)?,
        dks: read_region(tr, RegionKind::Dks, None)?,
        // Music region (0x32) is unused on AK820 MAX HE v1.06; read on demand in Diagnostics.
        music: vec![0; RegionKind::Music.size()],
    })
}

pub fn write_region(
    tr: &mut dyn HidTransport,
    kind: RegionKind,
    data: &[u8],
    commit: bool,
) -> Result<()> {
    let write_cmd = kind
        .write_cmd()
        .ok_or_else(|| anyhow!("Region {} is read-only", kind.name()))?;
    let total = match kind {
        RegionKind::Settings => SETTINGS_WRITE_LEN.min(data.len()),
        _ => kind.size().min(data.len()),
    };
    let mut off = 0usize;
    while off < total {
        let chunk = (total - off).min(CHUNK_LEN);
        let last = off + chunk >= total;
        let tx = protocol::build_packet(write_cmd, off as u16, chunk as u8, last, &data[off..off + chunk]);
        let mut attempt = 0;
        loop {
            attempt += 1;
            tr.write_report(&tx)?;
            match await_reply(tr, write_cmd, off as u16, Duration::from_millis(1200)) {
                Ok(_) => break,
                Err(_) if attempt < 3 => continue,
                Err(e) => return Err(e),
            }
        }
        off += chunk;
    }
    if commit {
        send_command(tr, cmd::COMMIT, &[])?;
    }
    Ok(())
}

/// Write a region, commit, and read back key bytes to verify hardware acceptance.
pub fn write_region_verified(
    tr: &mut dyn HidTransport,
    kind: RegionKind,
    data: &[u8],
    commit: bool,
) -> Result<bool> {
    write_region(tr, kind, data, commit)?;
    // Firmware quirk on 0C45:80B1 v1.06: LED (0x13) always reads RGB as FF FF FF / b8=1,
    // so only verify effect/brightness/speed/direction for LED.
    let readback = read_region(tr, kind, None)?;
    let ok = match kind {
        RegionKind::Led => {
            readback.first() == data.first()
                && readback.get(9) == data.get(9)
                && readback.get(10) == data.get(10)
                && readback.get(11) == data.get(11)
        }
        RegionKind::Settings => {
            let n = SETTINGS_WRITE_LEN.min(data.len()).min(readback.len());
            readback[..n] == data[..n]
        }
        _ => {
            let n = data.len().min(readback.len());
            readback[..n] == data[..n]
        }
    };
    Ok(ok)
}

pub fn send_command(tr: &mut dyn HidTransport, command: u8, args: &[u8]) -> Result<[u8; REPORT_LEN]> {
    let tx = protocol::build_command(command, args);
    tr.write_report(&tx)?;
    await_reply(tr, command, u16::from_le_bytes([args.first().copied().unwrap_or(0), args.get(1).copied().unwrap_or(0)]), Duration::from_millis(1200))
        .or_else(|_| await_reply(tr, command, 0, Duration::from_millis(600)))
        .or_else(|_| {
            // Single-commands echo args starting at byte 2 (so len=arg0, offset=arg1|arg2<<8)
            let off = u16::from_le_bytes([args.get(1).copied().unwrap_or(0), args.get(2).copied().unwrap_or(0)]);
            await_reply(tr, command, off, Duration::from_millis(400))
        })
}

pub fn send_raw_report(tr: &mut dyn HidTransport, mut raw64: [u8; 64]) -> Result<[u8; REPORT_LEN]> {
    raw64[0] = 0xAA;
    let mut tx = [0u8; REPORT_LEN];
    tx[0] = 0x00;
    tx[1..].copy_from_slice(&raw64);
    tr.write_report(&tx)?;
    let deadline = Instant::now() + Duration::from_millis(1000);
    while Instant::now() < deadline {
        if let Some(rx) = tr.read_report_timeout(30)? {
            let pkt = strip_report_id(&rx);
            if pkt[0] == MAGIC_RX && pkt[1] == raw64[1] {
                return Ok(rx);
            }
        }
    }
    Err(anyhow!("No reply for raw command 0x{:02X}", raw64[1]))
}

pub fn parse_stream_batch(tr: &mut dyn HidTransport, max_packets: usize, timeout_ms: i32) -> Result<Vec<SensorSample>> {
    let mut out = Vec::new();
    let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(0) as u64);
    let mut skipped = 0usize;
    while out.len() < max_packets && skipped < 32 {
        let t = if out.is_empty() {
            deadline.saturating_duration_since(Instant::now()).as_millis() as i32
        } else {
            2
        };
        if out.is_empty() && t <= 0 && skipped > 0 {
            break;
        }
        match tr.read_report_timeout(t.max(0))? {
            Some(raw) => {
                if let Some(s) = protocol::parse_sensor_sample(&raw) {
                    out.push(s);
                } else {
                    skipped += 1;
                }
            }
            None => break,
        }
    }
    Ok(out)
}
