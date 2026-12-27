//! Bilingual localization (English & Russian) with automatic OS locale detection.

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
            // Check Windows locale via environment/user preference fallback
            if let Ok(output) = std::process::Command::new("powershell")
                .args(["-NoProfile", "-Command", "(Get-Culture).TwoLetterISOLanguageName"])
                .output()
            {
                let s = String::from_utf8_lossy(&output.stdout).trim().to_lowercase();
                if s == "ru" {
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

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Ru => "RU",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Lang::En => Lang::Ru,
            Lang::Ru => Lang::En,
        }
    }
}
