//! Physical 82-key ANSI layout for AJAZZ AK820 MAX HE (0C45:80B1).
//! Every single key index (82 total) was verified directly against the device's `rt.bin` flash dump.

#[derive(Debug, Clone, Copy)]
pub struct KeyDef {
    /// Device matrix index (0..127) used across keymap, colors, RT, and sensor stream.
    pub id: u8,
    /// Primary keycap legend.
    pub label: &'static str,
    /// Secondary legend (top-left shifted symbol, if any).
    #[allow(dead_code)]
    pub sub: &'static str,
    /// Native USB HID usage code (0 for Fn).
    pub hid: u8,
    /// Left position in standard 1U keycap units.
    pub x: f32,
    /// Top position in standard 1U keycap units.
    pub y: f32,
    /// Width in 1U keycap units.
    pub w: f32,
    /// Height in 1U keycap units.
    pub h: f32,
    /// Row index (0..=5).
    pub row: u8,
}

pub const BOARD_WIDTH_U: f32 = 15.5;
pub const BOARD_HEIGHT_U: f32 = 6.25;

pub const KEYS: &[KeyDef] = &[
    // Row 0: Esc, F1-F12, Del
    KeyDef { id: 0, label: "Esc", sub: "", hid: 0x29, x: 0.0, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 1, label: "F1", sub: "", hid: 0x3A, x: 1.25, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 2, label: "F2", sub: "", hid: 0x3B, x: 2.25, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 3, label: "F3", sub: "", hid: 0x3C, x: 3.25, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 4, label: "F4", sub: "", hid: 0x3D, x: 4.25, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 5, label: "F5", sub: "", hid: 0x3E, x: 5.5, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 6, label: "F6", sub: "", hid: 0x3F, x: 6.5, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 7, label: "F7", sub: "", hid: 0x40, x: 7.5, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 8, label: "F8", sub: "", hid: 0x41, x: 8.5, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 9, label: "F9", sub: "", hid: 0x42, x: 9.75, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 10, label: "F10", sub: "", hid: 0x43, x: 10.75, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 11, label: "F11", sub: "", hid: 0x44, x: 11.75, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 12, label: "F12", sub: "", hid: 0x45, x: 12.75, y: 0.0, w: 1.0, h: 1.0, row: 0 },
    KeyDef { id: 106, label: "Del", sub: "", hid: 0x4C, x: 14.5, y: 0.0, w: 1.0, h: 1.0, row: 0 },

    // Row 1: Numbers
    KeyDef { id: 16, label: "`", sub: "~", hid: 0x35, x: 0.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 17, label: "1", sub: "!", hid: 0x1E, x: 1.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 18, label: "2", sub: "@", hid: 0x1F, x: 2.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 19, label: "3", sub: "#", hid: 0x20, x: 3.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 20, label: "4", sub: "$", hid: 0x21, x: 4.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 21, label: "5", sub: "%", hid: 0x22, x: 5.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 22, label: "6", sub: "^", hid: 0x23, x: 6.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 23, label: "7", sub: "&", hid: 0x24, x: 7.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 24, label: "8", sub: "*", hid: 0x25, x: 8.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 25, label: "9", sub: "(", hid: 0x26, x: 9.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 26, label: "0", sub: ")", hid: 0x27, x: 10.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 27, label: "-", sub: "_", hid: 0x2D, x: 11.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 28, label: "=", sub: "+", hid: 0x2E, x: 12.0, y: 1.25, w: 1.0, h: 1.0, row: 1 },
    KeyDef { id: 92, label: "Bksp", sub: "", hid: 0x2A, x: 13.0, y: 1.25, w: 1.5, h: 1.0, row: 1 },
    KeyDef { id: 104, label: "Home", sub: "", hid: 0x4A, x: 14.5, y: 1.25, w: 1.0, h: 1.0, row: 1 },

    // Row 2: QWERTY
    KeyDef { id: 32, label: "Tab", sub: "", hid: 0x2B, x: 0.0, y: 2.25, w: 1.25, h: 1.0, row: 2 },
    KeyDef { id: 33, label: "Q", sub: "", hid: 0x14, x: 1.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 34, label: "W", sub: "", hid: 0x1A, x: 2.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 35, label: "E", sub: "", hid: 0x08, x: 3.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 36, label: "R", sub: "", hid: 0x15, x: 4.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 37, label: "T", sub: "", hid: 0x17, x: 5.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 38, label: "Y", sub: "", hid: 0x1C, x: 6.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 39, label: "U", sub: "", hid: 0x18, x: 7.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 40, label: "I", sub: "", hid: 0x0C, x: 8.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 41, label: "O", sub: "", hid: 0x12, x: 9.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 42, label: "P", sub: "", hid: 0x13, x: 10.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 43, label: "[", sub: "{", hid: 0x2F, x: 11.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 44, label: "]", sub: "}", hid: 0x30, x: 12.25, y: 2.25, w: 1.0, h: 1.0, row: 2 },
    KeyDef { id: 60, label: "\\", sub: "|", hid: 0x31, x: 13.25, y: 2.25, w: 1.25, h: 1.0, row: 2 },
    KeyDef { id: 105, label: "PgUp", sub: "", hid: 0x4B, x: 14.5, y: 2.25, w: 1.0, h: 1.0, row: 2 },

    // Row 3: ASDF
    KeyDef { id: 48, label: "Caps", sub: "", hid: 0x39, x: 0.0, y: 3.25, w: 1.75, h: 1.0, row: 3 },
    KeyDef { id: 49, label: "A", sub: "", hid: 0x04, x: 1.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 50, label: "S", sub: "", hid: 0x16, x: 2.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 51, label: "D", sub: "", hid: 0x07, x: 3.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 52, label: "F", sub: "", hid: 0x09, x: 4.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 53, label: "G", sub: "", hid: 0x0A, x: 5.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 54, label: "H", sub: "", hid: 0x0B, x: 6.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 55, label: "J", sub: "", hid: 0x0D, x: 7.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 56, label: "K", sub: "", hid: 0x0E, x: 8.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 57, label: "L", sub: "", hid: 0x0F, x: 9.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 58, label: ";", sub: ":", hid: 0x33, x: 10.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 59, label: "'", sub: "\"", hid: 0x34, x: 11.75, y: 3.25, w: 1.0, h: 1.0, row: 3 },
    KeyDef { id: 76, label: "Enter", sub: "", hid: 0x28, x: 12.75, y: 3.25, w: 1.75, h: 1.0, row: 3 },
    KeyDef { id: 108, label: "PgDn", sub: "", hid: 0x4E, x: 14.5, y: 3.25, w: 1.0, h: 1.0, row: 3 },

    // Row 4: ZXCV
    KeyDef { id: 64, label: "Shift", sub: "", hid: 0xE1, x: 0.0, y: 4.25, w: 2.0, h: 1.0, row: 4 },
    KeyDef { id: 65, label: "Z", sub: "", hid: 0x1D, x: 2.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 66, label: "X", sub: "", hid: 0x1B, x: 3.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 67, label: "C", sub: "", hid: 0x06, x: 4.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 68, label: "V", sub: "", hid: 0x19, x: 5.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 69, label: "B", sub: "", hid: 0x05, x: 6.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 70, label: "N", sub: "", hid: 0x11, x: 7.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 71, label: "M", sub: "", hid: 0x10, x: 8.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 72, label: ",", sub: "<", hid: 0x36, x: 9.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 73, label: ".", sub: ">", hid: 0x37, x: 10.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 74, label: "/", sub: "?", hid: 0x38, x: 11.0, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 75, label: "Shift", sub: "", hid: 0xE5, x: 12.0, y: 4.25, w: 1.5, h: 1.0, row: 4 },
    KeyDef { id: 90, label: "↑", sub: "", hid: 0x52, x: 13.5, y: 4.25, w: 1.0, h: 1.0, row: 4 },
    KeyDef { id: 107, label: "End", sub: "", hid: 0x4D, x: 14.5, y: 4.25, w: 1.0, h: 1.0, row: 4 },

    // Row 5: Bottom row
    KeyDef { id: 80, label: "Ctrl", sub: "", hid: 0xE0, x: 0.0, y: 5.25, w: 1.0, h: 1.0, row: 5 },
    KeyDef { id: 81, label: "Win", sub: "", hid: 0xE3, x: 1.0, y: 5.25, w: 1.0, h: 1.0, row: 5 },
    KeyDef { id: 82, label: "Alt", sub: "", hid: 0xE2, x: 2.0, y: 5.25, w: 1.0, h: 1.0, row: 5 },
    KeyDef { id: 83, label: "Space", sub: "", hid: 0x2C, x: 3.0, y: 5.25, w: 6.25, h: 1.0, row: 5 },
    KeyDef { id: 84, label: "Alt", sub: "", hid: 0xE6, x: 9.25, y: 5.25, w: 1.0, h: 1.0, row: 5 },
    KeyDef { id: 85, label: "Fn", sub: "", hid: 0x00, x: 10.25, y: 5.25, w: 1.0, h: 1.0, row: 5 },
    KeyDef { id: 87, label: "Ctrl", sub: "", hid: 0xE4, x: 11.25, y: 5.25, w: 1.25, h: 1.0, row: 5 },
    KeyDef { id: 88, label: "←", sub: "", hid: 0x50, x: 12.5, y: 5.25, w: 1.0, h: 1.0, row: 5 },
    KeyDef { id: 89, label: "↓", sub: "", hid: 0x51, x: 13.5, y: 5.25, w: 1.0, h: 1.0, row: 5 },
    KeyDef { id: 91, label: "→", sub: "", hid: 0x4F, x: 14.5, y: 5.25, w: 1.0, h: 1.0, row: 5 },
];

pub fn key_by_id(id: u8) -> Option<&'static KeyDef> {
    KEYS.iter().find(|k| k.id == id)
}

pub fn key_label(id: u8) -> &'static str {
    key_by_id(id).map(|k| k.label).unwrap_or("?")
}

pub fn all_ids() -> Vec<u8> {
    KEYS.iter().map(|k| k.id).collect()
}

pub const WASD_IDS: &[u8] = &[34, 49, 50, 51];
pub const ARROW_IDS: &[u8] = &[90, 88, 89, 91];
pub const NAV_IDS: &[u8] = &[106, 104, 105, 108, 107];
pub const FROW_IDS: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
pub const NUMBER_IDS: &[u8] = &[17, 18, 19, 20, 21, 22, 23, 24, 25, 26];
pub const ALPHA_IDS: &[u8] = &[
    33, 34, 35, 36, 37, 38, 39, 40, 41, 42,
    49, 50, 51, 52, 53, 54, 55, 56, 57,
    65, 66, 67, 68, 69, 70, 71,
];
pub const MOD_IDS: &[u8] = &[48, 64, 75, 80, 81, 82, 84, 85, 87];
