# tm

`tm` is a lightweight network traffic monitor for the Windows 11 taskbar. It displays
download and upload rates beside the primary taskbar clock and does not require
administrator privileges.

![](./images/meter.jpg)

## Features

- Samples network traffic at a configurable interval of 500 ms, 1 s, 2 s, or 5 s
  (1 s by default).
- Automatically selects an active network interface using the default IPv4 and IPv6
  routes, or lets you choose an adapter.
- Shows download and upload rates on separate lines, with selectable units.
- Lets you choose the font and adjust the overlay position, visibility, and movement
  from the context menu.
- Follows taskbar geometry, hides with an auto-hidden taskbar, and retries discovery
  after Explorer restarts.
- Clears the rate baseline when an interface or its counters reset. Sampling and
  Windows API failures are shown as `--`, not as zero traffic.

## Build and run

You need Rust and the MSVC C++ build tools. From a Visual Studio developer
environment, run:

```powershell
cargo build --release
.\target\release\tm.exe
```

## Settings

Right-click the overlay to open its context menu. Use it to change speed units,
the polling interval, the network interface, font, and overlay behavior.

Settings are saved to `%LOCALAPPDATA%\tm\config.json` and restored when the
application starts.

## Note

Windows taskbar internals may change between Windows updates.
