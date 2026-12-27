# Changelog

## 0.5.0 (2026-12-27)

### Plain, clear UI overhaul + real hardware fixes
- Rebuilt the frontend into a **simple, flat, shadow-free desktop utility** (plain white/gray `#FFFFFF` / `#F5F6F8`, standard `#2563EB` blue accent, no decorative bevels, no 82 orange dots, no clipped header/tabs even at `960px` width).
- **Actuation live monitor now starts automatically (`0x66`)** when opening the tab (no hidden button to click first) and restarts cleanly after saving RT changes. Fixed bogus firmware step-tracker readings above full stroke (`3.98 / 3.4 mm`) by falling back to raw ADC ratio (`rest_adc / bottom_adc / live_adc`).
- **Lighting fixes:**
  - Replaced misleading `#1A1A18` swatch (which lit real LEDs dim warm yellow!) with true `#000000` (OFF).
  - Clicking or dragging on keys on the Lighting tab paints immediately — no hidden separate brush toggle.
  - Added **RGB channel order selector (`RGB` / `GRB` / `BGR` / `RBG` / `GBR` / `BRG`, persisted in `config.json`)** plus a one-click **`Test R / G / B`** button (`F1–F4` red, `F5–F8` green, `F9–F12` blue) to verify LED channel order on any hardware revision.
- **Calibration fixes:**
  - Eliminated wild 82-key ADC flicker by throttling repaints to ~15 FPS and showing live travel `mm` only while a key is actively pressed (`> 0.20 mm`).
  - Explicitly lists which keys are not calibrated yet (amber).
  - Clears stale pressed bars when stopping calibration.
- Completed plain Russian localization across all tabs (no leftover English labels).

## 0.4.0 (2026-12-27)

### Complete UI & architecture overhaul
- Replaced `eframe`/`egui` with native Rust **`wry` + `tao`** using the system **WebView2** runtime (zero Node/Electron bloat; HTML/CSS/SVG/JS bundled into a single self-contained executable).
- Redesigned in a clean light industrial style inspired by Braun / Teenage Engineering / Apple: warm matte anodized-aluminum chassis (`#EAE9E4` / `#F4F3EF`), sculpted PBT keycaps with directional shadows, hairline dividers, calm neutral `Saved` state, and signal-orange (`#E85A1A`) accent reserved for unsaved changes and active states.
- Added an animated **SVG cutaway Hall-effect switch monitor** with dynamic spring compression, actuation marker, sparkline trace, and automatic key-following (`0x66`/`0x67` streams the most recently moved key).
- Every tab (`Actuation`, `Keymap`, `Advanced`, `Macros`, `Lighting`, `Calibration`, `Profiles`, `System`) now fits cleanly above the fold at `1240×860` with full EN/RU localization.

### Hardware reliability & bug fixes
- Added **`write_region_verified`** (write → commit → readback verification) for all writable memory regions (`0x21`, `0x22`, `0x23`, `0x24`, `0x27`, `0x28`).
- Handled the **`0C45:80B1` v1.06 LED readback quirk**: `0x13` always returns `FF FF FF` / `b8=1` even after valid writes; effect RGB & rainbow preference are now preserved locally while verifying effect/brightness/speed/direction bytes `0, 9, 10, 11`.
- Added a **Windows single-instance named mutex** (`Local\AK820Control-Instance`) so two windows never fight over `0xFF68` (with `--restarted` handoff for seamless self-updates).
- Fixed macro naming off-by-one when creating a new macro.
- Updated Linux CI/release workflows with `libwebkit2gtk-4.1-dev`, `libsoup-3.0-dev`, and `libjavascriptcoregtk-4.1-dev`.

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
