<p align="center">
  <img src="assets/app_icon.png" width="88" alt="AK820 Control Icon" />
</p>

<h1 align="center">AK820 Control</h1>

<p align="center">
  Fast, native, open-source configurator & CLI for the <strong>AJAZZ AK820 MAX HE</strong> (<code>0C45:80B1</code>) and compatible Sonix Hall-Effect keyboards.<br/>
  <strong>English</strong> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <img src="docs/screenshots/actuation_en.png" width="860" alt="AK820 Control — Actuation & Rapid Trigger" />
</p>

## Why AK820 Control?

The stock web driver is clunky, online-only, and inconvenient for daily tuning. **AK820 Control** is a lightweight native Rust configurator + CLI powered by `wry` + `tao` and the OS WebView2/WebKitGTK runtime (zero Node/Electron bloat — single self-contained executable) with a plain, straightforward desktop interface. It exposes everything the keyboard firmware allows programmatically — with verified readbacks, automatic live key monitoring, RGB channel-order calibration, and automatic backups before destructive actions.

## Features

| Area | What you can configure |
|---|---|
| **Actuation & Rapid Trigger** | Per-key, multi-select, drag-lasso, or group actuation (`0.10–3.40 mm`, `0.01 mm` steps), independent or linked RT press/release sensitivity, Continuous RT, Bottom-out optimization, Rampage flag, switch profile ID, quick presets (Ultra FPS / Valorant & CS2 / Balanced / Typing / Deep Safe), and live `0x66`/`0x67` switch-travel visualizer. |
| **Advanced Keys (max 40)** | **SOCD / Snap Tap** (Last input wins, Key 1 prio, Key 2 prio, Neutral), **Rappy Snappy (RS)**, **Dynamic Keystroke (DKS)** 4-stage × 4-key depth matrix (`0.1 mm` steps), **Mod-Tap (MT)** (`10–1000 ms`), and **Toggle (TGL)**. |
| **Keymap & Fn Layer** | Full base layer (`0x12`/`0x22`) and Fn layer (`0x16`/`0x26`) remapping with searchable picker: keyboard keys, modifier combinations, consumer/media keys, mouse buttons, scroll wheel, macros, swap-2-keys helper, and layer reset. |
| **Macro Studio** | Up to 100 macros with exact memory meter, live global keyboard & mouse recorder (Windows), event timeline editor, bulk delay normalization, and direct key binding (`Once` / `Repeat N` / `Toggle`). |
| **RGB Lighting** | All **21 hardware effects** (brightness 1–5, speed 1–5, direction, rainbow, color picker) with real-time animated preview, plus a full **Per-Key RGB painter** (brush, hex input, swatches, group fills, linear gradients, Cyberpunk / Matrix / Sunset / Ice / FPS Focus presets). |
| **Calibration & Telemetry** | Live `0x64`/`0x65` 82-key round-robin sensor stream showing rest ADC, bottom ADC, live ADC, span, travel mm, calibration status heatmap, and rest-drift warnings (`> 12` counts). |
| **Profiles & Auto-Backups** | Host-side profiles (keys + RT + DKS + RGB + macros + settings) with JSON import/export, plus automatic timestamped backups on first connect and before every reset or restore. |
| **Hardware Settings** | USB polling rate (`1000` / `4000` / `8000 Hz`), sleep timeout (`0–30 min`), top & bottom dead zones (`0.00–1.00 mm`), stability mode, adaptive calibration, all-key wake, partial/full resets (`0x0F`), single-instance lock, EN/RU toggle, system tray, Windows autostart. |
| **Diagnostics & Raw HID** | USB/HID descriptors, decoded Device Info (`0x10`), region hex inspector with diff indicator, raw `0xAA` packet sender, and one-click GitHub Support Report copy. |
| **Auto-Updater** | Background GitHub Releases check (toggleable), one-click download with progress bar, strict **SHA-256 verification**, atomic binary swap, and auto-restart. |
| **Built-in CLI** | Script everything from the same binary (`list`, `info`, `dump`, `restore`, `led`, `rt`, `stream`, `raw`). |

<p align="center">
  <img src="docs/screenshots/lighting.png" width="49%" alt="RGB Lighting & Per-Key Painter" />
  <img src="docs/screenshots/advanced.png" width="49%" alt="SOCD / RS / DKS Advanced Keys" />
</p>

<p align="center">
  <img src="docs/screenshots/calibration.png" width="49%" alt="Magnetic Sensor Calibration" />
  <img src="docs/screenshots/system.png" width="49%" alt="System Settings & Raw HID Diagnostics" />
</p>

## Supported Hardware

| Model | USB ID | Status |
|---|---|---|
| **AJAZZ AK820 MAX HE** | `0C45:80B1` | **Verified on real hardware** (fw `v1.06`, 82 keys, 3.40 mm travel) |
| AJAZZ AK820 MAX HE variants | `0C45:8033`, `8044`, `8070`, `809B`, `80A0`, `80A5` | Compatible (same `0xFF68` protocol — feedback welcome!) |
| AJAZZ AK680 MAX HE | `0C45:80B2` | Compatible |
| AJAZZ AK980 MAX HE | `0C45:8043` | Compatible |

> **USB cable required.** Configuration, Rapid Trigger, and live sensor streaming run over the wired `0xFF68` vendor HID interface.
>
> Have another revision or PID? Open **Diagnostics → Copy Support Report** and submit a [Device Support issue](.github/ISSUE_TEMPLATE/device_support.md).

## CLI Usage

```bash
ak820-max-control                         # Launch GUI
ak820-max-control --demo                  # Launch GUI without hardware (virtual AK820 MAX HE)
ak820-max-control list                    # List matching HID interfaces
ak820-max-control info                    # Print firmware, polling, dead zones, LED state
ak820-max-control dump backup.json        # Full snapshot of all keyboard memory regions
ak820-max-control restore backup.json     # Restore snapshot & commit
ak820-max-control led wave 26D6F5 5 3 1   # Effect, hex color, brightness, speed, rainbow
ak820-max-control rt                      # Show WASD actuation & RT values
ak820-max-control rt 0.10 0.08 0.08       # Set all 82 keys (act, press, release in mm)
ak820-max-control stream 40               # Stream 40 live Hall-effect sensor packets
ak820-max-control raw AA 10 30 00 00 00 01 00
```

## Build from Source

```bash
git clone https://github.com/qutlawsoasis-debug/ak820-max-control.git
cd ak820-max-control
cargo test
cargo build --release
```

### Linux build dependencies & USB permissions (udev)

```bash
sudo apt-get install -y libudev-dev libhidapi-dev pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libxkbcommon-dev libssl-dev
```

```udev
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0c45", ATTRS{idProduct}=="80b1", TAG+="uaccess"
```

Reload with `sudo udevadm control --reload-rules && sudo udevadm trigger` and replug.

## Protocol & Safety Notes

- Settings are only written to onboard flash when you click **Apply / Save**, preventing unnecessary flash wear.
- On some Sonix HE firmware revisions, Fn-layer overrides (`0x16`/`0x26`) and certain settings bytes (e.g. polling/sleep flags) are stored in flash but may be ignored by firmware.
- Full verified wire-protocol documentation lives in [docs/PROTOCOL.md](docs/PROTOCOL.md).

## Acknowledgments

Built with community protocol research from:
- [shybruh/FightingControlCenter-FCC](https://github.com/shybruh/FightingControlCenter-FCC)
- [VanshajR/depthpad](https://github.com/VanshajR/depthpad)
- [baloghd/ak820max-rgb](https://github.com/baloghd/ak820max-rgb)
- [fromagge/ak820-screen](https://github.com/fromagge/ak820-screen)

Unofficial open-source project; not affiliated with AJAZZ or Sonix Technology.

## License

[MIT](LICENSE)
