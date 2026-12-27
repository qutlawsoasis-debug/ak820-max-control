//! Bilingual localization (English & Russian) with instant native OS locale detection.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub fn detect() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(var) {
                if val.to_lowercase().starts_with("ru") {
                    return Lang::Ru;
                }
            }
        }
        #[cfg(windows)]
        {
            // Instant Win32 API call — zero subprocess spawning, zero console flash.
            let mut buf = [0u16; 85];
            let len = unsafe {
                windows_sys::Win32::Globalization::GetUserDefaultLocaleName(
                    buf.as_mut_ptr(),
                    buf.len() as i32,
                )
            };
            if len > 0 {
                let s = String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]);
                if s.to_lowercase().starts_with("ru") {
                    return Lang::Ru;
                }
            }
        }
        Lang::En
    }

    #[inline]
    pub fn t<'a>(self, en: &'a str, ru: &'a str) -> &'a str {
        match self {
            Lang::En => en,
            Lang::Ru => ru,
        }
    }

    #[allow(dead_code)]
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Ru => "RU",
        }
    }
}
