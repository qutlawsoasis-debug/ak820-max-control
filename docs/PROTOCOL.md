# AJAZZ AK820 MAX HE (`0C45:80B1`) — Verified HID Protocol

Verified directly against live hardware on **2026-12-27**:

| Field | Observed Value |
|---|---|
| Vendor ID | `0x0C45` (Sonix Technology) |
| Product ID | `0x80B1` |
| `bcdDevice` / Firmware | `0x0106` (`v1.06`) |
| USB Manufacturer / Product | `KEYBOARD` / `AK820MAX` |
| Config Interface | `MI_02`, Usage Page `0xFF68`, Usage `0x0061`, In `65 B`, Out `65 B`, Feat `0 B` |
| Bulk Interface | `MI_03`, Usage Page `0xFF67`, Usage `0x0061`, In `0 B`, Out `4097 B`, Feat `65 B` |
| Active Key Matrix | **82 keys** (`0..12, 16..28, 32..44, 48..60, 64..76, 80..85, 87..92, 104..108`) |
| Switch Stroke | `3.4 mm` (`stroke_dmm = 34`) |

## Framing

All packets on `0xFF68` are 64-byte reports preceded by HID report ID `0x00` (65 bytes total on Windows):

```text
byte 0       0xAA (host → keyboard) / 0x55 (keyboard → host)
byte 1       cmd
byte 2       payload length (<= 56) or arg0 for single commands
byte 3..4    offset (u16 LE)
byte 5       0x00
byte 6       last-packet flag (1 on final chunk)
byte 7       0x00
byte 8..63   payload (up to 56 bytes)
```

## Memory Regions

| Region | Read | Write | Size | Verified on `0C45:80B1` v1.06 |
|---|---|---|---|---|
| Device Info | `0x10` | — | 48 B | Yes (`[3]=0x92`, `[4..5]=0x0C45`, `[6..7]=0x80B1`, `[8..9]=0x0106`, `[20]=0x05`) |
| Settings | `0x11` | `0x21` | 32 B (16 written) | Yes (`[3]=sleep`, `[5]=polling`, `[8]=top_dz`, `[9]=bot_dz`, `[11]=stability`, `[14]=adaptive`, `[15]=all_wake`) |
| Base Keymap | `0x12` | `0x22` | 512 B | Yes (128 × 4 B bindings) |
| LED Config | `0x13` | `0x23` | 16 B | Yes — `[0]=effect`, `[9]=br 1–5`, `[10]=spd 1–5`, `[11]=dir` read back accurately (**Quirk:** `[1..3]` always reads back `FF FF FF` and `[8]` reads back `01` on `v1.06` regardless of written RGB/rainbow!) |
| Per-Key RGB | `0x14` | `0x24` | 512 B (504 used) | Yes (126 × `[id, R, G, B]`; verified write/commit/readback) |
| Macros | `0x15` | `0x25` | 4008 B | Yes (100 × u32 LE offsets + event records) |
| Fn Layer | `0x16` | `0x26` | 512 B | Readable/writable (firmware may ignore overrides) |
| Rapid Trigger | `0x17` | `0x27` | 1024 B | Yes (all 82 active keys populated with `03 01 0A 00 0A 00 0A 00`; verified write/commit/readback) |
| DKS | `0x18` | `0x28` | 1024 B | Yes (64 × 16 B slots, slot 0 reserved; verified write/commit/readback) |
| Music | `0x32` | — | 512 B | Returns zeros (unused) |

## Verified Write / Commit / Readback Matrix (`0C45:80B1` v1.06)

All write commands were tested directly against real hardware on **2026-12-27** and immediately restored to original bytes:

- `0x21 / 0x11` **Settings**: verified (`sleep 5 → 6 → 5`)
- `0x22 / 0x12` **Keymap**: verified (slot 13 `02 00 04 00 → 00 00 00 00`)
- `0x23 / 0x13` **LED**: effect, brightness, speed, and direction read back accurately (`br=4, spd=2, dir=1`). **Firmware quirk:** bytes `[1..3]` always read back `FF FF FF` and byte `[8]` always reads back `01` (with or without `AA 55`, commit, or `b4=00/01/FF`). The configurator therefore preserves chosen effect RGB/rainbow locally and verifies only bytes `0, 9, 10, 11` on readback.
- `0x24 / 0x14` **Per-Key RGB**: verified (key 0 `00 12 34 56 → 00 00 00 00`)
- `0x27 / 0x17` **Rapid Trigger**: verified (actuation `0x0A → 0x14 → 0x0A`)
- `0x28 / 0x18` **DKS**: verified (slot 1 `10 1E 1E 10 → 00 00 00 00`)

## Live Sensor Stream (`0xFB`)

Verified commands on `v1.06`:
- `0x64` / `0x65` (Calibration start / save & exit): streams **all 82 keys** round-robin as `55 FB` packets at ~1 kHz. Typing is paused during calibration.
- `0x66` / `0x67` (Simulation start / stop): **ACKs and streams `55 FB` packets for the most recently moved key** while keeping normal typing active on `v1.06`.
- `0x68` (Get key status): echoed zeros (not implemented on `v1.06`).
- `0x62` (Status): returns `55 62 00 ...`.

```text
[1]      0xFB
[2]      key index (0..127)
[3]      calibration status (1 = calibrated)
[4..5]   rest ADC (u16 LE)
[6..7]   bottom ADC (bits 0..14) | calibrated flag (bit 15)
[8..9]   live ADC (u16 LE)
[10..11] live travel (u16 LE, 0.01 mm)
[12]     full stroke (0.1 mm, 34 = 3.4 mm)
```

## Notes & Acknowledgments

Flash writes wear internal microcontroller flash; only commit changes intentionally rather than streaming software RGB animations over `0x24`.

Protocol knowledge builds on open-source community reverse-engineering including:
- `shybruh/FightingControlCenter-FCC`
- `VanshajR/depthpad`
- `baloghd/ak820max-rgb`
- `fromagge/ak820-screen`

Not affiliated with AJAZZ or Sonix Technology.
