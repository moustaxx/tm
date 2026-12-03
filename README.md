# tm

`tm` is a Windows 11-only taskbar traffic monitor written in Rust. It shows compact upload and
download rates beside the primary taskbar clock.

## Build

Open a Visual Studio 2022/2026 developer environment with the MSVC toolchain and run:

```powershell
cargo build --release
```

Run `target\release\tm.exe`. It does not request administrator elevation.

## Behavior

- Network counters are sampled every 500 ms to 5 seconds, with 1 second as the default.
- Default IPv4 and IPv6 routes are used to select the active interfaces automatically.
- Interface and counter resets clear the rate baseline rather than showing a false spike.
- Sampling or Windows API failures show `--` instead of pretending that traffic is zero.
- The overlay synchronizes with the primary taskbar about every 100 ms and follows taskbar and
  notification-area geometry.
- Download and upload rates are shown on separate right-aligned lines with `↓` and `↑` arrows.
- Choose a font family, size, and style with the native Windows font picker. The font size is
  limited to what fits the taskbar. The selection is saved under `%LOCALAPPDATA%\tm\font-family`
  and restored when the app starts.
- Right-click anywhere inside the overlay rectangle to open its menu. Choose a unit from the
  `Units` submenu or `Exit` to close the program. The selected unit is saved under
  `%LOCALAPPDATA%\tm\speed-unit` and restored when the app starts.
- Choose `Automatic` or a specific adapter from the `Network interface` submenu. The selection is
  saved under `%LOCALAPPDATA%\tm\network-interface` and restored when the app starts.
- It hides with the taskbar when auto-hide is enabled and retries taskbar discovery after
  Explorer restarts.

Windows taskbar internals may change between Windows updates.
