# Contributing

Thank you for helping improve **AK820 Control**!

## Reporting support for another VID/PID or firmware revision

1. Connect the keyboard via USB cable.
2. Open the **Diagnostics** tab and click **Copy Support Report** (or run `ak820-max-control info`).
3. Open a new issue using the **Device Support** template and paste the report.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo run -- --demo
```

### Linux USB permissions (udev)

```udev
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0c45", ATTRS{idProduct}=="80b1", TAG+="uaccess"
```

Reload with `sudo udevadm control --reload-rules && sudo udevadm trigger` and replug the keyboard.

## Safety rules

- Never commit personal dumps containing macros or custom bindings.
- Any new write command or region encoder should preserve unknown bytes and include a unit test.
- Test destructive operations (resets, calibration clear) against `DemoTransport` before real hardware.
