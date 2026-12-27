# Changelog

## 0.3.0 (2026-12-27)

### Added
- **GitHub auto-updater** with strict **SHA-256 verification** (`ureq` + `rustls` + `sha2`).
- Checks GitHub Releases automatically in the background on startup (toggleable in **Settings → Updates**).
- One-click **Update** button in the top bar (shown only when a newer release exists) and **Settings → Updates** card with live download progress bar, release notes link, atomic executable swap, automatic restart, and `.old` cleanup on next launch.
- Dynamic sidebar version label driven from `CARGO_PKG_VERSION`.

## 0.2.0 (2026-12-27)

### Bug fixes
- **No console window on Windows:** compiled with `windows_subsystem = "windows"` and `AttachConsole(ATTACH_PARENT_PROCESS)` for CLI invocations.
- **Instant hardware connection (fixed 15 s stall):** `hidapi` now filters by VID/PID/UsagePage *before* querying USB string descriptors, preventing sleeping/unrelated HID devices from stalling startup.
- **Faster startup read:** early-stops reading empty macro pages past the 400-byte index table and defers unused `0x32` music region read to Diagnostics.
- **Zero fake data on startup:** removed demo fallback during initial connection; shows a clean connecting state until real hardware responds.
- **Instant native locale detection:** replaced PowerShell subprocess call with Win32 `GetUserDefaultLocaleName`.

### Design overhaul
- Rebuilt UI in a restrained matte-carbon neutral palette (`#0F0F11` / `#18181B` / hairline `#2C2C31`, single steel-blue accent `#4F8EF7`), plus clean neutral light theme.
- Loaded `Segoe UI Semibold` alongside regular and monospace fonts for clear typographic hierarchy.
- Removed glowing neon borders, unicode emoji clutter from the sidebar, badge/pill soup, permanent bottom status bar, and repeated `RT` text on every keycap.
- Added custom tactile filled precision sliders with `−`/`+` step buttons and smooth toggle switches.
- Cleaner physical PBT-style 82-key ANSI render with subtle `2px` bottom indicator bars and crisp key legends.
- Fixed clipped bottom controls so every panel fits comfortably inside `1240×820`.

## 0.1.0 (2026-12-27)

- Initial public release tested against real **AJAZZ AK820 MAX HE (`0C45:80B1`, firmware `v1.06`)** hardware.
