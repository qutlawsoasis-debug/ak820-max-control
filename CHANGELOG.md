# Changelog

## 0.1.0 (2026-12-27)

- Initial public release tested against real **AJAZZ AK820 MAX HE (`0C45:80B1`, firmware `v1.06`)** hardware.
- Native Rust GUI (`eframe`/`egui`) with dark & light themes and English / Russian localization.
- Interactive 82-key ANSI board with multi-select, drag-lasso, quick group selectors, live RGB preview, live Hall-effect travel bars, and calibration heatmap.
- **Actuation & Rapid Trigger** editor (0.01 mm precision, independent press/release sensitivity, linked toggle, continuous RT, bottom optimization, rampage flag, switch ID, live `0x66`/`0x67` switch travel gauge, quick presets).
- **Advanced Keys Studio**: SOCD / Snap Tap (all 4 modes), Rappy Snappy (RS), DKS (4-stage × 4-key depth matrix), Mod-Tap (MT), Toggle (TGL), max-40 slot counter.
- **Keymap & Fn Layer** editor with searchable picker (keyboard, modifier combos, media/consumer, mouse buttons, wheel, macros), swap helper, and diff highlights.
- **Macro Studio**: up to 100 macros, live keyboard & mouse recorder (Windows), event timeline editor, delay normalizer, exact memory bar, and automatic remap on delete.
- **RGB Lighting**: all 21 hardware effects + full Per-Key RGB painter (brush, hex input, swatches, group fills, gradients, Cyberpunk/Matrix/Sunset/Ice/FPS Focus themes).
- **Calibration & Sensor Diagnostics**: live `0x64`/`0x65` 82-key round-robin stream, rest/bottom/live ADC telemetry, drift warning (> 12 counts), safe clear calibration with auto-backup.
- **Hardware Settings**: polling rate (1K / 4K / 8K Hz), sleep timeout, top & bottom dead zones, stability mode, adaptive calibration, all-key wake, partial & full factory resets (`0x0F`) with auto-backup and confirmation.
- **Profiles & Backups**: host-side profiles with JSON import/export, automatic timestamped backups on first connect/reset/restore, system tray & Windows autostart support.
- **Diagnostics & Raw HID Console**: USB descriptors, decoded info, region hex inspector, raw `0xAA` packet sender, GitHub support report exporter.
- **Built-in CLI** (`list`, `info`, `dump`, `restore`, `led`, `rt`, `stream`, `raw`).
