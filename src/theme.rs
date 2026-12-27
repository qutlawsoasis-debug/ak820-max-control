//! Simple theme enum kept for persisted config compatibility (light industrial default).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    Dark,
    #[default]
    Light,
}
