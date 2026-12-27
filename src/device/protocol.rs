//! Pure, zero-I/O protocol codec for AJAZZ AK820 MAX HE (0C45:80B1) and compatible Sonix HE keyboards.
//!
//! Wire format over vendor HID interface `FF68:0061` (64-byte report + 1-byte report ID 0):
//!   byte 0     0xAA (host->dev) or 0x55 (dev->host)
//!   byte 1     command id
//!   byte 2     payload length (<= 56) or arg0 for single commands
//!   byte 3..4  offset u16 LE (region reads/writes)
//!   byte 5     0
//!   byte 6     last-packet flag (1 on final chunk)
//!   byte 7     0
//!   byte 8..63 payload (56 bytes)

use std::collections::{BTreeMap, HashSet};

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

use super::catalog::RtLimits;
use super::keycodes::{hid_name, media_name, modifier_names, mouse_name};
use super::layout;

pub const REPORT_LEN: usize = 65; // 1 byte report ID (0) + 64 bytes payload
pub const PACKET_LEN: usize = 64;
pub const HEADER_LEN: usize = 8;
pub const CHUNK_LEN: usize = PACKET_LEN - HEADER_LEN; // 56
pub const MAGIC_TX: u8 = 0xAA;
pub const MAGIC_RX: u8 = 0x55;

pub mod cmd {
    pub const COMMIT: u8 = 0x00;
    pub const RESET: u8 = 0x0F;
    pub const READ_INFO: u8 = 0x10;
    pub const READ_SETTINGS: u8 = 0x11;
    pub const READ_KEYS: u8 = 0x12;
    pub const READ_LED: u8 = 0x13;
    pub const READ_COLORS: u8 = 0x14;
    pub const READ_MACROS: u8 = 0x15;
    pub const READ_FN: u8 = 0x16;
    pub const READ_RT: u8 = 0x17;
    pub const READ_DKS: u8 = 0x18;
    pub const WRITE_SETTINGS: u8 = 0x21;
    pub const WRITE_KEYS: u8 = 0x22;
    pub const WRITE_LED: u8 = 0x23;
    pub const WRITE_COLORS: u8 = 0x24;
    pub const WRITE_MACROS: u8 = 0x25;
    pub const WRITE_FN: u8 = 0x26;
    pub const WRITE_RT: u8 = 0x27;
    pub const WRITE_DKS: u8 = 0x28;
    pub const READ_MUSIC: u8 = 0x32;
    pub const STATUS: u8 = 0x62;
    pub const CALIB_START: u8 = 0x64;
    pub const CALIB_END: u8 = 0x65;
    pub const SIM_START: u8 = 0x66;
    pub const SIM_STOP: u8 = 0x67;
    pub const KEY_STATUS: u8 = 0x68;
    pub const EVENT_SENSOR: u8 = 0xFB;
    #[allow(dead_code)]
    pub const EVENT_LINK: u8 = 0xFC;
}

pub mod reset_arg {
    pub const KEYS_RT_DKS: u8 = 0x01;
    pub const LED_COLORS: u8 = 0x02;
    pub const MACROS: u8 = 0x04;
    pub const CLEAR_CALIBRATION: u8 = 0x05;
    pub const FACTORY_ALL: u8 = 0xFF;
}

pub const SETTINGS_WRITE_LEN: usize = 16;
pub const MACRO_REGION_SIZE: usize = 4008;
pub const MACRO_INDEX_BYTES: usize = 400;
pub const MACRO_MAX: usize = 100;
pub const DKS_SLOTS: usize = 64;
pub const DKS_DEFAULT_POINTS: [u8; 4] = [16, 30, 30, 16];
pub const MAX_ADVANCED: usize = 40;
pub const CUSTOM_EFFECT_ID: u8 = 0x80;

pub const RT_FLAG_CONTINUOUS: u8 = 1 << 0;
pub const RT_FLAG_BOTTOM_OPT: u8 = 1 << 1;
pub const RT_FLAG_RAMPAGE: u8 = 1 << 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RegionKind {
    Info,
    Settings,
    Keys,
    Led,
    Colors,
    Macros,
    FnLayer,
    Rt,
    Dks,
    Music,
}

impl RegionKind {
    pub const ALL: &'static [RegionKind] = &[
        RegionKind::Info,
        RegionKind::Settings,
        RegionKind::Keys,
        RegionKind::Led,
        RegionKind::Colors,
        RegionKind::Macros,
        RegionKind::FnLayer,
        RegionKind::Rt,
        RegionKind::Dks,
        RegionKind::Music,
    ];

    pub fn name(self) -> &'static str {
        match self {
            RegionKind::Info => "info",
            RegionKind::Settings => "settings",
            RegionKind::Keys => "keys",
            RegionKind::Led => "led",
            RegionKind::Colors => "colors",
            RegionKind::Macros => "macros",
            RegionKind::FnLayer => "fn",
            RegionKind::Rt => "rt",
            RegionKind::Dks => "dks",
            RegionKind::Music => "music",
        }
    }

    pub fn read_cmd(self) -> u8 {
        match self {
            RegionKind::Info => cmd::READ_INFO,
            RegionKind::Settings => cmd::READ_SETTINGS,
            RegionKind::Keys => cmd::READ_KEYS,
            RegionKind::Led => cmd::READ_LED,
            RegionKind::Colors => cmd::READ_COLORS,
            RegionKind::Macros => cmd::READ_MACROS,
            RegionKind::FnLayer => cmd::READ_FN,
            RegionKind::Rt => cmd::READ_RT,
            RegionKind::Dks => cmd::READ_DKS,
            RegionKind::Music => cmd::READ_MUSIC,
        }
    }

    pub fn write_cmd(self) -> Option<u8> {
        match self {
            RegionKind::Info | RegionKind::Music => None,
            RegionKind::Settings => Some(cmd::WRITE_SETTINGS),
            RegionKind::Keys => Some(cmd::WRITE_KEYS),
            RegionKind::Led => Some(cmd::WRITE_LED),
            RegionKind::Colors => Some(cmd::WRITE_COLORS),
            RegionKind::Macros => Some(cmd::WRITE_MACROS),
            RegionKind::FnLayer => Some(cmd::WRITE_FN),
            RegionKind::Rt => Some(cmd::WRITE_RT),
            RegionKind::Dks => Some(cmd::WRITE_DKS),
        }
    }

    pub fn size(self) -> usize {
        match self {
            RegionKind::Info => 48,
            RegionKind::Settings => 32,
            RegionKind::Keys => 512,
            RegionKind::Led => 16,
            RegionKind::Colors => 512,
            RegionKind::Macros => MACRO_REGION_SIZE,
            RegionKind::FnLayer => 512,
            RegionKind::Rt => 1024,
            RegionKind::Dks => 1024,
            RegionKind::Music => 512,
        }
    }
}

/// Build a 65-byte output report (byte 0 = HID report ID 0) for chunked reads/writes.
pub fn build_packet(command: u8, offset: u16, len: u8, last: bool, payload: &[u8]) -> [u8; REPORT_LEN] {
    let mut buf = [0u8; REPORT_LEN];
    buf[0] = 0x00;
    buf[1] = MAGIC_TX;
    buf[2] = command;
    buf[3] = len;
    buf[4] = (offset & 0xFF) as u8;
    buf[5] = ((offset >> 8) & 0xFF) as u8;
    buf[6] = 0x00;
    buf[7] = if last { 1 } else { 0 };
    let n = payload.len().min(CHUNK_LEN);
    buf[9..9 + n].copy_from_slice(&payload[..n]);
    buf
}

/// Build a 65-byte single-command packet where args start at packet byte 2 (report index 3).
pub fn build_command(command: u8, args: &[u8]) -> [u8; REPORT_LEN] {
    let mut buf = [0u8; REPORT_LEN];
    buf[0] = 0x00;
    buf[1] = MAGIC_TX;
    buf[2] = command;
    buf[7] = 0x01;
    let n = args.len().min(PACKET_LEN - 3);
    for (i, &a) in args[..n].iter().enumerate() {
        buf[3 + i] = a;
    }
    buf
}

/// Normalize a received HID packet by stripping leading report ID 0 if present.
pub fn strip_report_id(raw: &[u8]) -> &[u8] {
    if raw.len() >= 2 && raw[0] == 0x00 && raw[1] == MAGIC_RX {
        &raw[1..]
    } else if raw.len() == REPORT_LEN && raw[0] == 0x00 {
        &raw[1..]
    } else {
        raw
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedReply {
    pub cmd: u8,
    pub len: u8,
    pub offset: u16,
    pub payload: Vec<u8>,
}

pub fn parse_reply(raw: &[u8]) -> Option<ParsedReply> {
    let pkt = strip_report_id(raw);
    if pkt.len() < HEADER_LEN || pkt[0] != MAGIC_RX {
        return None;
    }
    let len = pkt[2];
    let offset = u16::from_le_bytes([pkt[3], pkt[4]]);
    let take = (len as usize).min(CHUNK_LEN).min(pkt.len().saturating_sub(HEADER_LEN));
    Some(ParsedReply {
        cmd: pkt[1],
        len,
        offset,
        payload: pkt[HEADER_LEN..HEADER_LEN + take].to_vec(),
    })
}

/// Live Hall-effect sensor packet (`55 FB ...`) emitted during calibration (`0x64`) or simulation (`0x66`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SensorSample {
    pub key_id: u8,
    pub calibrated: bool,
    pub rest_adc: u16,
    pub bottom_adc: u16,
    pub bottom_flag: bool,
    pub live_adc: u16,
    /// Travel in 0.01 mm (e.g. 120 = 1.20 mm).
    pub travel: u16,
    /// Full stroke in 0.1 mm (e.g. 34 = 3.4 mm).
    pub stroke_dmm: u8,
}

impl SensorSample {
    pub fn travel_mm(self) -> f32 {
        self.travel as f32 / 100.0
    }

    pub fn stroke_mm(self) -> f32 {
        self.stroke_dmm as f32 / 10.0
    }

    /// How many ADC counts below stored rest the key currently sits (positive = pressed/drifted down).
    pub fn drift_counts(self) -> i32 {
        self.rest_adc as i32 - self.live_adc as i32
    }
}

pub fn parse_sensor_sample(raw: &[u8]) -> Option<SensorSample> {
    let pkt = strip_report_id(raw);
    if pkt.len() < 13 || pkt[0] != MAGIC_RX || pkt[1] != cmd::EVENT_SENSOR {
        return None;
    }
    let key_id = pkt[2];
    if key_id >= 128 {
        return None;
    }
    let stroke_dmm = pkt[12];
    let travel = u16::from_le_bytes([pkt[10], pkt[11]]);
    if stroke_dmm == 0 || travel > 1000 {
        return None;
    }
    let bot_raw = u16::from_le_bytes([pkt[6], pkt[7]]);
    Some(SensorSample {
        key_id,
        calibrated: pkt[3] == 1,
        rest_adc: u16::from_le_bytes([pkt[4], pkt[5]]),
        bottom_adc: bot_raw & 0x7FFF,
        bottom_flag: (bot_raw & 0x8000) != 0,
        live_adc: u16::from_le_bytes([pkt[8], pkt[9]]),
        travel,
        stroke_dmm,
    })
}

/// Complete snapshot of all device memory regions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionDump {
    pub info: Vec<u8>,
    pub settings: Vec<u8>,
    pub keys: Vec<u8>,
    pub led: Vec<u8>,
    pub colors: Vec<u8>,
    pub macros: Vec<u8>,
    pub fn_layer: Vec<u8>,
    pub rt: Vec<u8>,
    pub dks: Vec<u8>,
    #[serde(default)]
    pub music: Vec<u8>,
}

impl RegionDump {
    pub fn empty() -> Self {
        Self {
            info: vec![0; RegionKind::Info.size()],
            settings: vec![0; RegionKind::Settings.size()],
            keys: vec![0; RegionKind::Keys.size()],
            led: vec![0; RegionKind::Led.size()],
            colors: vec![0; RegionKind::Colors.size()],
            macros: vec![0; RegionKind::Macros.size()],
            fn_layer: vec![0; RegionKind::FnLayer.size()],
            rt: vec![0; RegionKind::Rt.size()],
            dks: vec![0; RegionKind::Dks.size()],
            music: vec![0; RegionKind::Music.size()],
        }
    }

    /// Creates a realistic default snapshot matching the factory/captured AK820 MAX HE (0C45:80B1).
    pub fn demo() -> Self {
        let mut d = Self::empty();
        // Info matching real AK820 MAX HE v1.06
        let info_bytes = [
            0x00, 0x00, 0x00, 0x92, 0x45, 0x0C, 0xB1, 0x80, 0x06, 0x01, 0x00, 0x00,
            0x66, 0x01, 0x08, 0x0A, 0x20, 0x10, 0x00, 0x00, 0x05, 0x00,
        ];
        d.info[..info_bytes.len()].copy_from_slice(&info_bytes);
        // Settings: 5 min sleep, 8K polling, 0.30mm/0.30mm dead zones, stability ON, adaptive calib ON
        d.settings[3] = 5;
        d.settings[5] = 6;
        d.settings[8] = 30;
        d.settings[9] = 30;
        d.settings[11] = 1;
        d.settings[14] = 1;
        // LED: Wave effect, cyan accent, brightness 5, speed 3
        d.led[0] = 0x0B;
        d.led[1] = 0x2E;
        d.led[2] = 0xD3;
        d.led[3] = 0xF2;
        d.led[4] = 0xFF;
        d.led[8] = 0x01;
        d.led[9] = 0x05;
        d.led[10] = 0x03;
        d.led[14] = 0xAA;
        d.led[15] = 0x55;
        // RT: all 82 physical keys initialized, WASD tuned for competitive gaming
        for &id in layout::all_ids().iter() {
            let o = id as usize * 8;
            d.rt[o] = 3;
            d.rt[o + 1] = RT_FLAG_CONTINUOUS;
            let (act, sens): (u16, u16) = if layout::WASD_IDS.contains(&id) {
                (10, 8)
            } else {
                (120, 16)
            };
            d.rt[o + 2..o + 4].copy_from_slice(&act.to_le_bytes());
            d.rt[o + 4..o + 6].copy_from_slice(&sens.to_le_bytes());
            d.rt[o + 6..o + 8].copy_from_slice(&sens.to_le_bytes());
        }
        // Per-key colors default cyberpunk palette
        for k in layout::KEYS {
            let rgb = if layout::WASD_IDS.contains(&k.id) {
                [0x00, 0xE5, 0xFF]
            } else if layout::ARROW_IDS.contains(&k.id) {
                [0xFF, 0x2E, 0x97]
            } else if k.row == 0 {
                [0x5E, 0x6A, 0xFF]
            } else {
                [0x1A, 0x4C, 0x8F]
            };
            set_key_color(&mut d.colors, k.id, rgb);
        }
        // One sample SOCD pair on A/D so Advanced Keys UI looks alive in demo
        let socd = encode_binding(&Binding::Socd { mode: 3, key1: 0x04, key2: 0x07 });
        d.keys[49 * 4..49 * 4 + 4].copy_from_slice(&socd);
        d.keys[51 * 4..51 * 4 + 4].copy_from_slice(&socd);
        // One sample DKS on Shift (id 64)
        let dks_slot = DksSlot {
            points: [10, 28, 28, 10],
            keys: [0xE1, 0x06, 0, 0], // LShift / C
            actions: [
                [DksAction::Hold, DksAction::Hold, DksAction::None, DksAction::None],
                [DksAction::None, DksAction::Tap, DksAction::None, DksAction::None],
                [DksAction::None; 4],
                [DksAction::None; 4],
            ],
        };
        set_dks_slot(&mut d.dks, 1, Some(&dks_slot), 34);
        d.keys[64 * 4..64 * 4 + 4].copy_from_slice(&encode_binding(&Binding::Dks { slot: 1 }));
        // One sample macro
        let sample_macros = vec![vec![
            MacroEvent { code: 0xE0, down: true, mouse: false, delay: 10 },
            MacroEvent { code: 0x06, down: true, mouse: false, delay: 20 },
            MacroEvent { code: 0x06, down: false, mouse: false, delay: 15 },
            MacroEvent { code: 0xE0, down: false, mouse: false, delay: 0 },
        ]];
        if let Ok(encoded) = encode_macros(&sample_macros, MACRO_REGION_SIZE) {
            d.macros = encoded;
        }
        d
    }

    pub fn get(&self, kind: RegionKind) -> &[u8] {
        match kind {
            RegionKind::Info => &self.info,
            RegionKind::Settings => &self.settings,
            RegionKind::Keys => &self.keys,
            RegionKind::Led => &self.led,
            RegionKind::Colors => &self.colors,
            RegionKind::Macros => &self.macros,
            RegionKind::FnLayer => &self.fn_layer,
            RegionKind::Rt => &self.rt,
            RegionKind::Dks => &self.dks,
            RegionKind::Music => &self.music,
        }
    }

    pub fn get_mut(&mut self, kind: RegionKind) -> &mut Vec<u8> {
        match kind {
            RegionKind::Info => &mut self.info,
            RegionKind::Settings => &mut self.settings,
            RegionKind::Keys => &mut self.keys,
            RegionKind::Led => &mut self.led,
            RegionKind::Colors => &mut self.colors,
            RegionKind::Macros => &mut self.macros,
            RegionKind::FnLayer => &mut self.fn_layer,
            RegionKind::Rt => &mut self.rt,
            RegionKind::Dks => &mut self.dks,
            RegionKind::Music => &mut self.music,
        }
    }

    /// Returns the list of writable regions that differ between `self` and `other`.
    pub fn diff_regions(&self, other: &RegionDump) -> Vec<RegionKind> {
        [
            RegionKind::Settings,
            RegionKind::Keys,
            RegionKind::Led,
            RegionKind::Colors,
            RegionKind::Macros,
            RegionKind::FnLayer,
            RegionKind::Rt,
            RegionKind::Dks,
        ]
        .into_iter()
        .filter(|&k| self.get(k) != other.get(k))
        .collect()
    }
}

// ---------- Device Info (0x10) ----------

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeviceInfo {
    pub vid: u16,
    pub pid: u16,
    pub firmware: String,
    pub firmware_raw: u16,
    pub flash_marker: u8,
    pub macro_capacity: usize,
    pub manufacturer_id: u16,
    pub product_id_hw: u16,
    pub battery: u8,
    pub switch_model: u8,
    pub tft_max_frames: u16,
    pub tft_direction: u8,
}

pub fn decode_info(buf: &[u8]) -> DeviceInfo {
    let get = |i: usize| buf.get(i).copied().unwrap_or(0);
    let b8 = get(8);
    let b9 = get(9);
    let fw_num = (b8 & 0x0F) as u16 + 10 * ((b8 >> 4) as u16) + 100 * (b9 as u16);
    DeviceInfo {
        vid: u16::from_le_bytes([get(4), get(5)]),
        pid: u16::from_le_bytes([get(6), get(7)]),
        firmware: format!("{}.{:02}", fw_num / 100, fw_num % 100),
        firmware_raw: u16::from_le_bytes([b8, b9]),
        flash_marker: get(3),
        macro_capacity: get(2) as usize + (((get(3) & 0x7F) as usize) << 8),
        manufacturer_id: u16::from_le_bytes([get(12), get(13)]),
        product_id_hw: u16::from_le_bytes([get(14), get(15)]),
        battery: get(17),
        switch_model: get(20),
        tft_max_frames: u16::from_le_bytes([get(22), get(23)]),
        tft_direction: get(28),
    }
}

// ---------- Keyboard Settings (0x11 / 0x21) ----------

pub const POLLING_RATES: &[(u8, &str)] = &[(3, "1000 Hz"), (5, "4000 Hz"), (6, "8000 Hz")];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub sleep_minutes: u8,
    pub polling: u8,
    /// Top dead zone in 0.01 mm (byte 8).
    pub top_dead_zone: u8,
    /// Bottom dead zone in 0.01 mm (byte 9).
    pub bottom_dead_zone: u8,
    pub stability: bool,
    pub adaptive_calibration: bool,
    pub all_key_wake: bool,
}

impl Settings {
    pub fn polling_label(self) -> &'static str {
        POLLING_RATES
            .iter()
            .find(|(v, _)| *v == self.polling)
            .map(|(_, l)| *l)
            .unwrap_or("Unknown")
    }
}

pub fn decode_settings(buf: &[u8]) -> Settings {
    let get = |i: usize| buf.get(i).copied().unwrap_or(0);
    Settings {
        sleep_minutes: get(3),
        polling: get(5),
        top_dead_zone: get(8),
        bottom_dead_zone: get(9),
        stability: get(11) == 1,
        adaptive_calibration: get(14) == 1,
        all_key_wake: get(15) == 1,
    }
}

pub fn encode_settings(prev: &[u8], s: Settings) -> Vec<u8> {
    let mut out = prev.to_vec();
    if out.len() < RegionKind::Settings.size() {
        out.resize(RegionKind::Settings.size(), 0);
    }
    out[3] = s.sleep_minutes.min(30);
    if POLLING_RATES.iter().any(|(v, _)| *v == s.polling) {
        out[5] = s.polling;
    }
    out[8] = s.top_dead_zone.min(100);
    out[9] = s.bottom_dead_zone.min(100);
    out[11] = u8::from(s.stability);
    out[14] = u8::from(s.adaptive_calibration);
    out[15] = u8::from(s.all_key_wake);
    out
}

// ---------- Key Bindings (0x12 / 0x22, 0x16 / 0x26) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Binding {
    Default,
    Key { mods: u8, code: u8 },
    Media { usage: u16 },
    Mouse { button: u8 },
    Wheel { dir: u8 }, // 1 = up, 255 = down
    Macro { index: u8, mode: u8, repeat: u8 }, // mode: 0 once, 1 repeat N, 2 toggle
    Dks { slot: u8 },
    ModTap { hold: u8, tap: u8, ms: u16 },
    Toggle { code: u8 },
    Socd { mode: u8, key1: u8, key2: u8 },
    Rs { key1: u8, key2: u8 },
    Unknown([u8; 4]),
}

impl Binding {
    pub fn is_advanced(&self) -> bool {
        matches!(
            self,
            Binding::Dks { .. }
                | Binding::ModTap { .. }
                | Binding::Toggle { .. }
                | Binding::Socd { .. }
                | Binding::Rs { .. }
        )
    }

    pub fn short_label(&self) -> Option<String> {
        match self {
            Binding::Default => None,
            Binding::Key { mods, code } => {
                let mut parts: Vec<String> =
                    modifier_names(*mods).into_iter().map(str::to_string).collect();
                if *code != 0 {
                    parts.push(hid_name(*code));
                }
                if parts.is_empty() {
                    Some("None".into())
                } else {
                    Some(parts.join("+"))
                }
            }
            Binding::Media { usage } => Some(media_name(*usage)),
            Binding::Mouse { button } => Some(mouse_name(*button)),
            Binding::Wheel { dir } => Some(if *dir == 1 { "Whl↑" } else { "Whl↓" }.into()),
            Binding::Macro { index, .. } => Some(format!("M{}", index + 1)),
            Binding::Dks { .. } => Some("DKS".into()),
            Binding::ModTap { hold, tap, .. } => Some(format!("MT {}/{}", hid_name(*hold), hid_name(*tap))),
            Binding::Toggle { code } => Some(format!("TGL {}", hid_name(*code))),
            Binding::Socd { .. } => Some("SOCD".into()),
            Binding::Rs { .. } => Some("RS".into()),
            Binding::Unknown(_) => Some("?".into()),
        }
    }

    pub fn badge_tag(&self) -> Option<&'static str> {
        match self {
            Binding::Default => None,
            Binding::Key { .. } | Binding::Media { .. } | Binding::Mouse { .. } | Binding::Wheel { .. } => Some("RM"),
            Binding::Macro { .. } => Some("M"),
            Binding::Dks { .. } => Some("DKS"),
            Binding::ModTap { .. } => Some("MT"),
            Binding::Toggle { .. } => Some("TGL"),
            Binding::Socd { .. } => Some("SOCD"),
            Binding::Rs { .. } => Some("RS"),
            Binding::Unknown(_) => Some("?"),
        }
    }
}

pub fn decode_binding(buf: &[u8], key_id: u8) -> Binding {
    let o = key_id as usize * 4;
    if o + 4 > buf.len() {
        return Binding::Default;
    }
    let [t, a, b, c] = [buf[o], buf[o + 1], buf[o + 2], buf[o + 3]];
    match t {
        0 => Binding::Default,
        1 => {
            if a == 3 {
                Binding::Wheel { dir: if b == 255 { 255 } else { 1 } }
            } else {
                Binding::Mouse { button: b }
            }
        }
        2 => Binding::Key { mods: a, code: b },
        3 => Binding::Media { usage: u16::from_le_bytes([a, b]) },
        6 => Binding::Macro { index: a, mode: b.min(2), repeat: c },
        8 => Binding::Dks { slot: a },
        9 => Binding::ModTap { hold: a, tap: b, ms: (c as u16) * 10 },
        10 => Binding::Toggle { code: a },
        11 => Binding::Socd { mode: a, key1: b, key2: c },
        12 => Binding::Rs { key1: b, key2: c },
        _ => Binding::Unknown([t, a, b, c]),
    }
}

pub fn encode_binding(b: &Binding) -> [u8; 4] {
    match *b {
        Binding::Default => [0, 0, 0, 0],
        Binding::Key { mods, code } => [2, mods, code, 0],
        Binding::Media { usage } => [3, (usage & 0xFF) as u8, (usage >> 8) as u8, 0],
        Binding::Mouse { button } => [1, 1, button, 0],
        Binding::Wheel { dir } => [1, 3, dir, 0],
        Binding::Macro { index, mode, repeat } => {
            [6, index, mode.min(2), if mode == 1 { repeat.max(1) } else { 0 }]
        }
        Binding::Dks { slot } => [8, slot, 0, 0],
        Binding::ModTap { hold, tap, ms } => [9, hold, tap, (ms / 10).clamp(1, 255) as u8],
        Binding::Toggle { code } => [10, code, 0, 0],
        Binding::Socd { mode, key1, key2 } => [11, mode, key1, key2],
        Binding::Rs { key1, key2 } => [12, 0, key1, key2],
        Binding::Unknown(bytes) => bytes,
    }
}

pub fn set_binding(buf: &mut [u8], key_id: u8, b: &Binding) {
    let o = key_id as usize * 4;
    if o + 4 <= buf.len() {
        buf[o..o + 4].copy_from_slice(&encode_binding(b));
    }
}

// ---------- Rapid Trigger (0x17 / 0x27) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyRt {
    pub switch_type: u8,
    pub flags: u8,
    /// Actuation point in 0.01 mm.
    pub actuation: u16,
    /// Press RT sensitivity in 0.01 mm (0 = off).
    pub press: u16,
    /// Release RT sensitivity in 0.01 mm (0 = off).
    pub release: u16,
}

impl KeyRt {
    pub fn rt_enabled(self) -> bool {
        self.press > 0 && self.release > 0
    }
    pub fn continuous(self) -> bool {
        self.flags & RT_FLAG_CONTINUOUS != 0
    }
    pub fn bottom_opt(self) -> bool {
        self.flags & RT_FLAG_BOTTOM_OPT != 0
    }
    pub fn rampage(self) -> bool {
        self.flags & RT_FLAG_RAMPAGE != 0
    }
}

pub fn decode_rt(buf: &[u8], key_id: u8, limits: RtLimits) -> KeyRt {
    let o = key_id as usize * 8;
    if o + 8 > buf.len() {
        return KeyRt {
            switch_type: 0,
            flags: 0,
            actuation: limits.actuation_default,
            press: 0,
            release: 0,
        };
    }
    let raw_act = u16::from_le_bytes([buf[o + 2], buf[o + 3]]);
    KeyRt {
        switch_type: buf[o],
        flags: buf[o + 1],
        actuation: if raw_act == 0 { limits.zero_actuation } else { raw_act },
        press: u16::from_le_bytes([buf[o + 4], buf[o + 5]]),
        release: u16::from_le_bytes([buf[o + 6], buf[o + 7]]),
    }
}

pub fn set_rt(buf: &mut [u8], key_id: u8, k: KeyRt, limits: RtLimits) {
    let o = key_id as usize * 8;
    if o + 8 > buf.len() {
        return;
    }
    buf[o] = k.switch_type;
    buf[o + 1] = k.flags & 0x07;
    let act = k.actuation.clamp(limits.actuation_min, limits.actuation_max);
    let press = if k.press == 0 { 0 } else { k.press.clamp(limits.sens_min, limits.sens_max) };
    let release = if k.release == 0 { 0 } else { k.release.clamp(limits.sens_min, limits.sens_max) };
    buf[o + 2..o + 4].copy_from_slice(&act.to_le_bytes());
    buf[o + 4..o + 6].copy_from_slice(&press.to_le_bytes());
    buf[o + 6..o + 8].copy_from_slice(&release.to_le_bytes());
}

// ---------- LED (0x13 / 0x23) ----------

#[derive(Debug, Clone, Copy)]
pub struct EffectDef {
    pub id: u8,
    pub name_en: &'static str,
    pub name_ru: &'static str,
    pub has_color: bool,
    pub has_speed: bool,
    pub has_direction: bool,
}

pub const EFFECTS: &[EffectDef] = &[
    EffectDef { id: 0x00, name_en: "Off", name_ru: "Выкл", has_color: false, has_speed: false, has_direction: false },
    EffectDef { id: 0x01, name_en: "Static", name_ru: "Статика", has_color: true, has_speed: false, has_direction: false },
    EffectDef { id: 0x07, name_en: "Breathing", name_ru: "Дыхание", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x08, name_en: "Spectrum cycle", name_ru: "Спектр", has_color: false, has_speed: true, has_direction: false },
    EffectDef { id: 0x06, name_en: "Bloom", name_ru: "Цветение", has_color: false, has_speed: true, has_direction: false },
    EffectDef { id: 0x0B, name_en: "Wave", name_ru: "Волна", has_color: true, has_speed: true, has_direction: true },
    EffectDef { id: 0x10, name_en: "Endless flow", name_ru: "Поток", has_color: true, has_speed: true, has_direction: true },
    EffectDef { id: 0x0A, name_en: "Crosslines", name_ru: "Пересечение", has_color: true, has_speed: true, has_direction: true },
    EffectDef { id: 0x0C, name_en: "Winding peaks", name_ru: "Пики", has_color: true, has_speed: true, has_direction: true },
    EffectDef { id: 0x12, name_en: "Slanted rain", name_ru: "Косой дождь", has_color: true, has_speed: true, has_direction: true },
    EffectDef { id: 0x09, name_en: "Fountain", name_ru: "Фонтан", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x11, name_en: "Layered ridges", name_ru: "Хребты", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x13, name_en: "Back & forth", name_ru: "Маятник", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x04, name_en: "Starry sky", name_ru: "Звёзды", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x05, name_en: "Snowfall", name_ru: "Снегопад", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x02, name_en: "Reactive on", name_ru: "Реактив (вкл)", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x03, name_en: "Reactive off", name_ru: "Реактив (выкл)", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x0D, name_en: "Reactive burst", name_ru: "Вспышка", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x0E, name_en: "Reactive cross", name_ru: "Крест", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: 0x0F, name_en: "Ripple", name_ru: "Рябь", has_color: true, has_speed: true, has_direction: false },
    EffectDef { id: CUSTOM_EFFECT_ID, name_en: "Custom per-key", name_ru: "Поклавишная RGB", has_color: false, has_speed: false, has_direction: false },
];

pub fn effect_def(id: u8) -> &'static EffectDef {
    let norm = if id == 0x14 { CUSTOM_EFFECT_ID } else { id };
    EFFECTS.iter().find(|e| e.id == norm).unwrap_or(&EFFECTS[1])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedState {
    pub effect: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub rainbow: bool,
    pub brightness: u8, // 1..=5
    pub speed: u8,      // 1..=5
    pub direction: u8,  // 0/1
}

pub fn decode_led(buf: &[u8]) -> LedState {
    let get = |i: usize| buf.get(i).copied().unwrap_or(0);
    LedState {
        effect: get(0),
        r: get(1),
        g: get(2),
        b: get(3),
        rainbow: get(8) == 1,
        brightness: get(9).clamp(1, 5),
        speed: get(10).clamp(1, 5),
        direction: u8::from(get(11) != 0),
    }
}

pub fn encode_led(prev: &[u8], l: LedState) -> Vec<u8> {
    let mut out = prev.to_vec();
    if out.len() < RegionKind::Led.size() {
        out.resize(RegionKind::Led.size(), 0);
    }
    out[0] = l.effect;
    out[1] = l.r;
    out[2] = l.g;
    out[3] = l.b;
    out[4] = 0xFF;
    out[8] = u8::from(l.rainbow);
    out[9] = l.brightness.clamp(1, 5);
    out[10] = l.speed.clamp(1, 5);
    out[11] = u8::from(l.direction != 0);
    out[14] = 0xAA;
    out[15] = 0x55;
    out
}

// ---------- Per-Key RGB (0x14 / 0x24) ----------

pub fn decode_key_color(buf: &[u8], key_id: u8) -> [u8; 3] {
    let o = key_id as usize * 4;
    if o + 4 > buf.len() {
        return [0, 0, 0];
    }
    [buf[o + 1], buf[o + 2], buf[o + 3]]
}

pub fn set_key_color(buf: &mut [u8], key_id: u8, rgb: [u8; 3]) {
    if key_id >= 126 {
        return;
    }
    let o = key_id as usize * 4;
    if o + 4 <= buf.len() {
        buf[o] = key_id;
        buf[o + 1] = rgb[0];
        buf[o + 2] = rgb[1];
        buf[o + 3] = rgb[2];
    }
}

// ---------- DKS (0x18 / 0x28, 64 slots × 16 bytes, slot 0 reserved) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DksAction {
    None,
    Tap,
    Hold,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DksSlot {
    /// 4 trigger points in 0.1 mm: [press start, bottom, lift from bottom, full release].
    pub points: [u8; 4],
    /// Up to 4 HID usages (0 = empty).
    pub keys: [u8; 4],
    /// `actions[key_idx][stage_idx]`.
    pub actions: [[DksAction; 4]; 4],
}

impl Default for DksSlot {
    fn default() -> Self {
        Self {
            points: DKS_DEFAULT_POINTS,
            keys: [0; 4],
            actions: [[DksAction::None; 4]; 4],
        }
    }
}

pub fn dks_slot_used(buf: &[u8], slot: u8) -> bool {
    let o = slot as usize * 16;
    if o + 4 > buf.len() {
        return false;
    }
    buf[o..o + 4].iter().any(|&b| b != 0)
}

pub fn decode_dks_slot(buf: &[u8], slot: u8) -> DksSlot {
    let o = slot as usize * 16;
    if o + 16 > buf.len() {
        return DksSlot::default();
    }
    let mut actions = [[DksAction::None; 4]; 4];
    for m in 0..4 {
        for j in 0..4 {
            let b = buf[o + 12 + j];
            actions[m][j] = if b & (1 << (m + 4)) != 0 {
                DksAction::Hold
            } else if b & (1 << m) != 0 {
                DksAction::Tap
            } else {
                DksAction::None
            };
        }
    }
    DksSlot {
        points: [buf[o], buf[o + 1], buf[o + 2], buf[o + 3]],
        keys: [buf[o + 5], buf[o + 7], buf[o + 9], buf[o + 11]],
        actions,
    }
}

pub fn set_dks_slot(buf: &mut [u8], slot: u8, data: Option<&DksSlot>, max_dmm: u8) {
    let o = slot as usize * 16;
    if o + 16 > buf.len() {
        return;
    }
    buf[o..o + 16].fill(0);
    let Some(s) = data else { return };
    let hi = max_dmm.max(1);
    for (i, &p) in s.points.iter().enumerate() {
        buf[o + i] = p.clamp(1, hi);
    }
    for (i, &k) in s.keys.iter().enumerate() {
        buf[o + 5 + i * 2] = k;
    }
    for m in 0..4 {
        if s.keys[m] == 0 {
            continue;
        }
        for j in 0..4 {
            match s.actions[m][j] {
                DksAction::Hold if j < 3 => buf[o + 12 + j] |= 1 << (m + 4),
                DksAction::Hold | DksAction::Tap => buf[o + 12 + j] |= 1 << m,
                DksAction::None => {}
            }
        }
    }
}

pub fn free_dks_slot(buf: &[u8]) -> Option<u8> {
    (1..DKS_SLOTS as u8).find(|&s| !dks_slot_used(buf, s))
}

// ---------- Advanced Keys helper ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvancedEntry {
    pub key_ids: Vec<u8>,
    pub binding: Binding,
    pub dks: Option<DksSlot>,
}

pub fn list_advanced(keys: &[u8], dks: &[u8]) -> Vec<AdvancedEntry> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for k in layout::KEYS {
        if seen.contains(&k.id) {
            continue;
        }
        let b = decode_binding(keys, k.id);
        if !b.is_advanced() {
            continue;
        }
        let mut ids = vec![k.id];
        if matches!(b, Binding::Rs { .. } | Binding::Socd { .. }) {
            let enc = encode_binding(&b);
            for other in layout::KEYS {
                if other.id != k.id && !seen.contains(&other.id) {
                    let o = other.id as usize * 4;
                    if o + 4 <= keys.len() && keys[o..o + 4] == enc {
                        ids.push(other.id);
                        break;
                    }
                }
            }
        }
        for &id in &ids {
            seen.insert(id);
        }
        let slot = match b {
            Binding::Dks { slot } => Some(decode_dks_slot(dks, slot)),
            _ => None,
        };
        out.push(AdvancedEntry { key_ids: ids, binding: b, dks: slot });
    }
    out
}

pub fn clear_advanced(keys: &mut [u8], dks: &mut [u8], target_ids: &[u8]) {
    let entries = list_advanced(keys, dks);
    let mut to_reset = HashSet::new();
    for &id in target_ids {
        to_reset.insert(id);
        for e in &entries {
            if e.key_ids.contains(&id) {
                if let Binding::Dks { slot } = e.binding {
                    set_dks_slot(dks, slot, None, 34);
                }
                for &pid in &e.key_ids {
                    to_reset.insert(pid);
                }
            }
        }
    }
    for id in to_reset {
        set_binding(keys, id, &Binding::Default);
    }
}

// ---------- Macros (0x15 / 0x25) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroEvent {
    pub code: u8,
    pub down: bool,
    pub mouse: bool,
    pub delay: u16,
}

pub fn decode_macros(buf: &[u8]) -> Vec<Vec<MacroEvent>> {
    let mut out = Vec::new();
    for i in 0..MACRO_MAX {
        let p = i * 4;
        if p + 4 > buf.len() {
            break;
        }
        let addr = u32::from_le_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]) as usize;
        if addr == 0 || addr + 4 > buf.len() {
            break;
        }
        let count = (u16::from_le_bytes([buf[addr], buf[addr + 1]]) as usize) / 2;
        let mut events = Vec::with_capacity(count);
        for r in 0..count {
            let o = addr + 4 + r * 4;
            if o + 4 > buf.len() {
                break;
            }
            let flags = buf[o + 3];
            events.push(MacroEvent {
                delay: u16::from_le_bytes([buf[o], buf[o + 1]]),
                code: buf[o + 2],
                down: flags & 0x80 != 0,
                mouse: flags & 0x20 == 0,
            });
        }
        out.push(events);
    }
    out
}

pub fn macro_bytes_used(macros: &[Vec<MacroEvent>]) -> usize {
    MACRO_INDEX_BYTES + macros.iter().map(|m| 4 + m.len() * 4).sum::<usize>()
}

pub fn encode_macros(macros: &[Vec<MacroEvent>], capacity: usize) -> Result<Vec<u8>> {
    let limit = capacity.min(MACRO_REGION_SIZE);
    if macros.len() > MACRO_MAX {
        bail!("Maximum {MACRO_MAX} macros exceeded");
    }
    let used = macro_bytes_used(macros);
    if used > limit {
        bail!("Macro data ({used} bytes) exceeds device capacity ({limit} bytes)");
    }
    let mut out = vec![0u8; MACRO_REGION_SIZE];
    let mut addr = MACRO_INDEX_BYTES;
    for (i, events) in macros.iter().enumerate() {
        let p = i * 4;
        out[p..p + 4].copy_from_slice(&(addr as u32).to_le_bytes());
        let n = (events.len() * 2) as u16;
        out[addr..addr + 2].copy_from_slice(&n.to_le_bytes());
        for (r, e) in events.iter().enumerate() {
            let o = addr + 4 + r * 4;
            out[o..o + 2].copy_from_slice(&e.delay.to_le_bytes());
            out[o + 2] = e.code;
            out[o + 3] = (if e.down { 0x80 } else { 0 }) | (if e.mouse { 0x10 } else { 0x30 });
        }
        addr += 4 + events.len() * 4;
    }
    Ok(out)
}

pub fn remap_macro_bindings(keys: &mut [u8], f: impl Fn(u8) -> Option<u8>) {
    for id in 0..128usize {
        let o = id * 4;
        if o + 4 > keys.len() || keys[o] != 6 {
            continue;
        }
        match f(keys[o + 1]) {
            Some(next) => keys[o + 1] = next,
            None => keys[o..o + 4].fill(0),
        }
    }
}

/// Counts keys per binding type for compact status displays.
pub fn binding_stats(keys: &[u8]) -> BTreeMap<&'static str, usize> {
    let mut map = BTreeMap::new();
    for k in layout::KEYS {
        if let Some(tag) = decode_binding(keys, k.id).badge_tag() {
            *map.entry(tag).or_insert(0) += 1;
        }
    }
    map
}

pub fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_matches_real_ak820max_80b1_capture() {
        let raw: [u8; 48] = [
            0x00, 0x00, 0x00, 0x92, 0x45, 0x0C, 0xB1, 0x80, 0x06, 0x01, 0x00, 0x00,
            0x66, 0x01, 0x08, 0x0A, 0x20, 0x10, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        let info = decode_info(&raw);
        assert_eq!(info.vid, 0x0C45);
        assert_eq!(info.pid, 0x80B1);
        assert_eq!(info.firmware, "1.06");
        assert_eq!(info.flash_marker, 0x92);
        assert_eq!(info.macro_capacity, 4608);
        assert_eq!(info.switch_model, 5);
        assert_eq!(info.tft_max_frames, 0);
    }

    #[test]
    fn settings_roundtrip_preserves_unknown_bytes() {
        let mut raw = vec![0u8; 32];
        raw[0] = 0xDE;
        raw[7] = 0xAD;
        raw[20] = 0xBE;
        let s = Settings {
            sleep_minutes: 15,
            polling: 6,
            top_dead_zone: 20,
            bottom_dead_zone: 30,
            stability: true,
            adaptive_calibration: false,
            all_key_wake: true,
        };
        let enc = encode_settings(&raw, s);
        assert_eq!(enc[0], 0xDE);
        assert_eq!(enc[7], 0xAD);
        assert_eq!(enc[20], 0xBE);
        assert_eq!(decode_settings(&enc), s);
    }

    #[test]
    fn rt_roundtrip_and_zero_fallback() {
        let limits = RtLimits::default();
        let mut buf = vec![0u8; 1024];
        assert_eq!(decode_rt(&buf, 34, limits).actuation, 150);
        let target = KeyRt {
            switch_type: 3,
            flags: RT_FLAG_CONTINUOUS | RT_FLAG_BOTTOM_OPT,
            actuation: 10,
            press: 8,
            release: 12,
        };
        set_rt(&mut buf, 34, target, limits);
        assert_eq!(decode_rt(&buf, 34, limits), target);
    }

    #[test]
    fn dks_roundtrip_and_hold_rule() {
        let mut buf = vec![0u8; 1024];
        let slot = DksSlot {
            points: [12, 30, 28, 10],
            keys: [0x04, 0x07, 0xE1, 0],
            actions: [
                [DksAction::Hold, DksAction::None, DksAction::Tap, DksAction::Hold],
                [DksAction::None, DksAction::Tap, DksAction::None, DksAction::None],
                [DksAction::Hold, DksAction::Hold, DksAction::None, DksAction::None],
                [DksAction::None; 4],
            ],
        };
        set_dks_slot(&mut buf, 1, Some(&slot), 34);
        let dec = decode_dks_slot(&buf, 1);
        assert_eq!(dec.points, [12, 30, 28, 10]);
        assert_eq!(dec.keys, [0x04, 0x07, 0xE1, 0]);
        // Stage 3 (last stage) cannot hold, downgrades to tap.
        assert_eq!(dec.actions[0][0], DksAction::Hold);
        assert_eq!(dec.actions[0][3], DksAction::Tap);
        assert_eq!(free_dks_slot(&buf), Some(2));
    }

    #[test]
    fn macros_roundtrip_and_remap() {
        let ms = vec![
            vec![MacroEvent { code: 0x04, down: true, mouse: false, delay: 12 }],
            vec![MacroEvent { code: 1, down: true, mouse: true, delay: 50 }],
        ];
        let enc = encode_macros(&ms, 4008).unwrap();
        assert_eq!(decode_macros(&enc), ms);

        let mut keys = vec![0u8; 512];
        set_binding(&mut keys, 10, &Binding::Macro { index: 0, mode: 0, repeat: 0 });
        set_binding(&mut keys, 11, &Binding::Macro { index: 1, mode: 1, repeat: 5 });
        remap_macro_bindings(&mut keys, |i| if i == 0 { None } else { Some(i - 1) });
        assert_eq!(decode_binding(&keys, 10), Binding::Default);
        assert_eq!(decode_binding(&keys, 11), Binding::Macro { index: 0, mode: 1, repeat: 5 });
    }

    #[test]
    fn sensor_sample_matches_real_capture() {
        let pkt: [u8; 16] = [
            0x00, 0x55, 0xFB, 49, 1, 0xFC, 0x08, 0xA6, 0x85, 0xA7, 0x05, 0x8E, 0x01, 34, 0, 0,
        ];
        let s = parse_sensor_sample(&pkt).unwrap();
        assert_eq!(s.key_id, 49);
        assert!(s.calibrated);
        assert_eq!(s.rest_adc, 2300);
        assert_eq!(s.bottom_adc, 1446);
        assert!(s.bottom_flag);
        assert_eq!(s.live_adc, 1447);
        assert_eq!(s.travel, 398);
        assert_eq!(s.stroke_dmm, 34);
    }

    #[test]
    fn layout_has_82_unique_keys() {
        assert_eq!(layout::KEYS.len(), 82);
        let ids: HashSet<u8> = layout::KEYS.iter().map(|k| k.id).collect();
        assert_eq!(ids.len(), 82);
    }
}
