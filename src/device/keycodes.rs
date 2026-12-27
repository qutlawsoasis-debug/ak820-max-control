//! USB HID usage tables, consumer media codes, mouse buttons, modifiers, and Windows VK mapping.

#[derive(Debug, Clone, Copy)]
pub struct KeyOption {
    pub label: &'static str,
    pub code: u16,
}

#[derive(Debug, Clone, Copy)]
pub enum KeyGroupKind {
    Key,
    ModifierMask,
    Media,
    Mouse,
    Wheel,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyGroup {
    pub name_en: &'static str,
    pub name_ru: &'static str,
    pub kind: KeyGroupKind,
    pub keys: &'static [KeyOption],
}

pub const LETTERS: &[KeyOption] = &[
    KeyOption { label: "A", code: 0x04 }, KeyOption { label: "B", code: 0x05 },
    KeyOption { label: "C", code: 0x06 }, KeyOption { label: "D", code: 0x07 },
    KeyOption { label: "E", code: 0x08 }, KeyOption { label: "F", code: 0x09 },
    KeyOption { label: "G", code: 0x0A }, KeyOption { label: "H", code: 0x0B },
    KeyOption { label: "I", code: 0x0C }, KeyOption { label: "J", code: 0x0D },
    KeyOption { label: "K", code: 0x0E }, KeyOption { label: "L", code: 0x0F },
    KeyOption { label: "M", code: 0x10 }, KeyOption { label: "N", code: 0x11 },
    KeyOption { label: "O", code: 0x12 }, KeyOption { label: "P", code: 0x13 },
    KeyOption { label: "Q", code: 0x14 }, KeyOption { label: "R", code: 0x15 },
    KeyOption { label: "S", code: 0x16 }, KeyOption { label: "T", code: 0x17 },
    KeyOption { label: "U", code: 0x18 }, KeyOption { label: "V", code: 0x19 },
    KeyOption { label: "W", code: 0x1A }, KeyOption { label: "X", code: 0x1B },
    KeyOption { label: "Y", code: 0x1C }, KeyOption { label: "Z", code: 0x1D },
];

pub const NUMBERS: &[KeyOption] = &[
    KeyOption { label: "1", code: 0x1E }, KeyOption { label: "2", code: 0x1F },
    KeyOption { label: "3", code: 0x20 }, KeyOption { label: "4", code: 0x21 },
    KeyOption { label: "5", code: 0x22 }, KeyOption { label: "6", code: 0x23 },
    KeyOption { label: "7", code: 0x24 }, KeyOption { label: "8", code: 0x25 },
    KeyOption { label: "9", code: 0x26 }, KeyOption { label: "0", code: 0x27 },
];

pub const SYMBOLS: &[KeyOption] = &[
    KeyOption { label: "-", code: 0x2D }, KeyOption { label: "=", code: 0x2E },
    KeyOption { label: "[", code: 0x2F }, KeyOption { label: "]", code: 0x30 },
    KeyOption { label: "\\", code: 0x31 }, KeyOption { label: ";", code: 0x33 },
    KeyOption { label: "'", code: 0x34 }, KeyOption { label: "`", code: 0x35 },
    KeyOption { label: ",", code: 0x36 }, KeyOption { label: ".", code: 0x37 },
    KeyOption { label: "/", code: 0x38 }, KeyOption { label: "ISO \\", code: 0x64 },
];

pub const EDITING: &[KeyOption] = &[
    KeyOption { label: "Esc", code: 0x29 }, KeyOption { label: "Tab", code: 0x2B },
    KeyOption { label: "Caps", code: 0x39 }, KeyOption { label: "Enter", code: 0x28 },
    KeyOption { label: "Bksp", code: 0x2A }, KeyOption { label: "Space", code: 0x2C },
    KeyOption { label: "Ins", code: 0x49 }, KeyOption { label: "Del", code: 0x4C },
    KeyOption { label: "Home", code: 0x4A }, KeyOption { label: "End", code: 0x4D },
    KeyOption { label: "PgUp", code: 0x4B }, KeyOption { label: "PgDn", code: 0x4E },
    KeyOption { label: "Up", code: 0x52 }, KeyOption { label: "Down", code: 0x51 },
    KeyOption { label: "Left", code: 0x50 }, KeyOption { label: "Right", code: 0x4F },
    KeyOption { label: "PrtSc", code: 0x46 }, KeyOption { label: "ScrLk", code: 0x47 },
    KeyOption { label: "Pause", code: 0x48 }, KeyOption { label: "Menu", code: 0x65 },
];

pub const FUNCTION_KEYS: &[KeyOption] = &[
    KeyOption { label: "F1", code: 0x3A }, KeyOption { label: "F2", code: 0x3B },
    KeyOption { label: "F3", code: 0x3C }, KeyOption { label: "F4", code: 0x3D },
    KeyOption { label: "F5", code: 0x3E }, KeyOption { label: "F6", code: 0x3F },
    KeyOption { label: "F7", code: 0x40 }, KeyOption { label: "F8", code: 0x41 },
    KeyOption { label: "F9", code: 0x42 }, KeyOption { label: "F10", code: 0x43 },
    KeyOption { label: "F11", code: 0x44 }, KeyOption { label: "F12", code: 0x45 },
    KeyOption { label: "F13", code: 0x68 }, KeyOption { label: "F14", code: 0x69 },
    KeyOption { label: "F15", code: 0x6A }, KeyOption { label: "F16", code: 0x6B },
    KeyOption { label: "F17", code: 0x6C }, KeyOption { label: "F18", code: 0x6D },
    KeyOption { label: "F19", code: 0x6E }, KeyOption { label: "F20", code: 0x6F },
    KeyOption { label: "F21", code: 0x70 }, KeyOption { label: "F22", code: 0x71 },
    KeyOption { label: "F23", code: 0x72 }, KeyOption { label: "F24", code: 0x73 },
];

pub const NUMPAD: &[KeyOption] = &[
    KeyOption { label: "NumLk", code: 0x53 }, KeyOption { label: "N/", code: 0x54 },
    KeyOption { label: "N*", code: 0x55 }, KeyOption { label: "N-", code: 0x56 },
    KeyOption { label: "N+", code: 0x57 }, KeyOption { label: "NEnter", code: 0x58 },
    KeyOption { label: "N1", code: 0x59 }, KeyOption { label: "N2", code: 0x5A },
    KeyOption { label: "N3", code: 0x5B }, KeyOption { label: "N4", code: 0x5C },
    KeyOption { label: "N5", code: 0x5D }, KeyOption { label: "N6", code: 0x5E },
    KeyOption { label: "N7", code: 0x5F }, KeyOption { label: "N8", code: 0x60 },
    KeyOption { label: "N9", code: 0x61 }, KeyOption { label: "N0", code: 0x62 },
    KeyOption { label: "N.", code: 0x63 },
];

pub const MODIFIER_HID: &[KeyOption] = &[
    KeyOption { label: "L-Ctrl", code: 0xE0 }, KeyOption { label: "L-Shift", code: 0xE1 },
    KeyOption { label: "L-Alt", code: 0xE2 }, KeyOption { label: "L-Win", code: 0xE3 },
    KeyOption { label: "R-Ctrl", code: 0xE4 }, KeyOption { label: "R-Shift", code: 0xE5 },
    KeyOption { label: "R-Alt", code: 0xE6 }, KeyOption { label: "R-Win", code: 0xE7 },
];

pub const MODIFIER_MASKS: &[KeyOption] = &[
    KeyOption { label: "L-Ctrl", code: 0x01 }, KeyOption { label: "L-Shift", code: 0x02 },
    KeyOption { label: "L-Alt", code: 0x04 }, KeyOption { label: "L-Win", code: 0x08 },
    KeyOption { label: "R-Ctrl", code: 0x10 }, KeyOption { label: "R-Shift", code: 0x20 },
    KeyOption { label: "R-Alt", code: 0x40 }, KeyOption { label: "R-Win", code: 0x80 },
];

pub const MEDIA: &[KeyOption] = &[
    KeyOption { label: "Play/Pause", code: 0x00CD }, KeyOption { label: "Stop", code: 0x00B7 },
    KeyOption { label: "Prev", code: 0x00B6 }, KeyOption { label: "Next", code: 0x00B5 },
    KeyOption { label: "Vol +", code: 0x00E9 }, KeyOption { label: "Vol -", code: 0x00EA },
    KeyOption { label: "Mute", code: 0x00E2 }, KeyOption { label: "Media", code: 0x0183 },
    KeyOption { label: "Mail", code: 0x018A }, KeyOption { label: "Calc", code: 0x0192 },
    KeyOption { label: "My PC", code: 0x0194 }, KeyOption { label: "Search", code: 0x0221 },
    KeyOption { label: "Web Home", code: 0x0223 }, KeyOption { label: "Web Back", code: 0x0224 },
    KeyOption { label: "Web Fwd", code: 0x0225 }, KeyOption { label: "Refresh", code: 0x0227 },
    KeyOption { label: "Fav", code: 0x022A },
];

pub const MOUSE_BUTTONS: &[KeyOption] = &[
    KeyOption { label: "LMB", code: 1 }, KeyOption { label: "RMB", code: 2 },
    KeyOption { label: "MMB", code: 4 }, KeyOption { label: "Mouse 4", code: 8 },
    KeyOption { label: "Mouse 5", code: 16 },
];

pub const MOUSE_WHEEL: &[KeyOption] = &[
    KeyOption { label: "Wheel Up", code: 1 }, KeyOption { label: "Wheel Down", code: 255 },
];

pub const ALL_KEY_GROUPS: &[KeyGroup] = &[
    KeyGroup { name_en: "Letters", name_ru: "Буквы", kind: KeyGroupKind::Key, keys: LETTERS },
    KeyGroup { name_en: "Numbers", name_ru: "Цифры", kind: KeyGroupKind::Key, keys: NUMBERS },
    KeyGroup { name_en: "Symbols", name_ru: "Символы", kind: KeyGroupKind::Key, keys: SYMBOLS },
    KeyGroup { name_en: "Editing", name_ru: "Редактирование", kind: KeyGroupKind::Key, keys: EDITING },
    KeyGroup { name_en: "Function", name_ru: "Функциональные", kind: KeyGroupKind::Key, keys: FUNCTION_KEYS },
    KeyGroup { name_en: "Numpad", name_ru: "Numpad", kind: KeyGroupKind::Key, keys: NUMPAD },
    KeyGroup { name_en: "Modifiers", name_ru: "Модификаторы", kind: KeyGroupKind::ModifierMask, keys: MODIFIER_MASKS },
    KeyGroup { name_en: "Media", name_ru: "Медиа", kind: KeyGroupKind::Media, keys: MEDIA },
    KeyGroup { name_en: "Mouse", name_ru: "Мышь", kind: KeyGroupKind::Mouse, keys: MOUSE_BUTTONS },
    KeyGroup { name_en: "Wheel", name_ru: "Колесо", kind: KeyGroupKind::Wheel, keys: MOUSE_WHEEL },
];

pub const SINGLE_HID_GROUPS: &[KeyGroup] = &[
    KeyGroup { name_en: "Letters", name_ru: "Буквы", kind: KeyGroupKind::Key, keys: LETTERS },
    KeyGroup { name_en: "Numbers", name_ru: "Цифры", kind: KeyGroupKind::Key, keys: NUMBERS },
    KeyGroup { name_en: "Symbols", name_ru: "Символы", kind: KeyGroupKind::Key, keys: SYMBOLS },
    KeyGroup { name_en: "Editing", name_ru: "Редактирование", kind: KeyGroupKind::Key, keys: EDITING },
    KeyGroup { name_en: "Function", name_ru: "Функциональные", kind: KeyGroupKind::Key, keys: FUNCTION_KEYS },
    KeyGroup { name_en: "Numpad", name_ru: "Numpad", kind: KeyGroupKind::Key, keys: NUMPAD },
    KeyGroup { name_en: "Modifiers", name_ru: "Модификаторы", kind: KeyGroupKind::Key, keys: MODIFIER_HID },
];

pub fn hid_name(code: u8) -> String {
    if code == 0 {
        return "—".into();
    }
    let c = code as u16;
    for list in [LETTERS, NUMBERS, SYMBOLS, EDITING, FUNCTION_KEYS, NUMPAD, MODIFIER_HID] {
        if let Some(opt) = list.iter().find(|k| k.code == c) {
            return opt.label.to_string();
        }
    }
    format!("0x{code:02X}")
}

pub fn media_name(code: u16) -> String {
    if let Some(opt) = MEDIA.iter().find(|k| k.code == code) {
        return opt.label.to_string();
    }
    format!("Media 0x{code:03X}")
}

pub fn mouse_name(mask: u8) -> String {
    if let Some(opt) = MOUSE_BUTTONS.iter().find(|k| k.code == mask as u16) {
        return opt.label.to_string();
    }
    format!("Mouse {mask}")
}

pub fn modifier_names(mask: u8) -> Vec<&'static str> {
    const NAMES: [&str; 8] = ["Ctrl", "Shift", "Alt", "Win", "RCtrl", "RShift", "RAlt", "RWin"];
    (0..8).filter(|i| mask & (1 << i) != 0).map(|i| NAMES[i]).collect()
}

/// Windows virtual-key code -> (hid_usage, is_mouse_button).
#[cfg(windows)]
pub fn vk_poll_list() -> &'static [(i32, u8, bool)] {
    &[
        // Mouse
        (0x01, 1, true), (0x02, 2, true), (0x04, 4, true), (0x05, 8, true), (0x06, 16, true),
        // Letters
        (0x41, 0x04, false), (0x42, 0x05, false), (0x43, 0x06, false), (0x44, 0x07, false),
        (0x45, 0x08, false), (0x46, 0x09, false), (0x47, 0x0A, false), (0x48, 0x0B, false),
        (0x49, 0x0C, false), (0x4A, 0x0D, false), (0x4B, 0x0E, false), (0x4C, 0x0F, false),
        (0x4D, 0x10, false), (0x4E, 0x11, false), (0x4F, 0x12, false), (0x50, 0x13, false),
        (0x51, 0x14, false), (0x52, 0x15, false), (0x53, 0x16, false), (0x54, 0x17, false),
        (0x55, 0x18, false), (0x56, 0x19, false), (0x57, 0x1A, false), (0x58, 0x1B, false),
        (0x59, 0x1C, false), (0x5A, 0x1D, false),
        // Digits
        (0x31, 0x1E, false), (0x32, 0x1F, false), (0x33, 0x20, false), (0x34, 0x21, false),
        (0x35, 0x22, false), (0x36, 0x23, false), (0x37, 0x24, false), (0x38, 0x25, false),
        (0x39, 0x26, false), (0x30, 0x27, false),
        // Control & editing
        (0x0D, 0x28, false), (0x1B, 0x29, false), (0x08, 0x2A, false), (0x09, 0x2B, false),
        (0x20, 0x2C, false), (0xBD, 0x2D, false), (0xBB, 0x2E, false), (0xDB, 0x2F, false),
        (0xDD, 0x30, false), (0xDC, 0x31, false), (0xBA, 0x33, false), (0xDE, 0x34, false),
        (0xC0, 0x35, false), (0xBC, 0x36, false), (0xBE, 0x37, false), (0xBF, 0x38, false),
        (0x14, 0x39, false),
        // Function keys
        (0x70, 0x3A, false), (0x71, 0x3B, false), (0x72, 0x3C, false), (0x73, 0x3D, false),
        (0x74, 0x3E, false), (0x75, 0x3F, false), (0x76, 0x40, false), (0x77, 0x41, false),
        (0x78, 0x42, false), (0x79, 0x43, false), (0x7A, 0x44, false), (0x7B, 0x45, false),
        // Navigation
        (0x2C, 0x46, false), (0x91, 0x47, false), (0x13, 0x48, false), (0x2D, 0x49, false),
        (0x24, 0x4A, false), (0x21, 0x4B, false), (0x2E, 0x4C, false), (0x23, 0x4D, false),
        (0x22, 0x4E, false), (0x27, 0x4F, false), (0x25, 0x50, false), (0x28, 0x51, false),
        (0x26, 0x52, false),
        // Modifiers
        (0xA2, 0xE0, false), (0xA0, 0xE1, false), (0xA4, 0xE2, false), (0x5B, 0xE3, false),
        (0xA3, 0xE4, false), (0xA1, 0xE5, false), (0xA5, 0xE6, false), (0x5C, 0xE7, false),
    ]
}
