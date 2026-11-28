# Rust Taskbar Traffic Monitor Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a standalone Rust application for Windows 11 that displays upload and download speeds beside the taskbar clock and follows taskbar auto-hide.

**Architecture:** Use native Win32 APIs through the `windows` crate. Read cumulative network counters for the best active IPv4 and IPv6 default routes, calculate rates from one-second samples, and render them in a borderless, non-activating taskbar overlay. The app will target the primary taskbar and hide the overlay whenever that taskbar is hidden.

**Tech Stack:** Stable Rust, Cargo, `windows` crate, Win32 IP Helper, Shell, and Windows Messaging APIs. No GUI framework.

**Spec:** The approved scope is in the conversation dated 2026-11-28; no separate design-spec file was requested.

## Global Constraints

- Support Windows 11 only; do not add Windows 10 compatibility.
- Display only upload and download rates, refreshing network samples once per second.
- Select interfaces automatically from the best active default routes; no manual adapter-selection UI.
- Keep the overlay visually attached to the primary taskbar and hide it with an auto-hidden taskbar.
- When Windows taskbar behavior or network-monitoring details are unclear, consult the existing C++ TrafficMonitor implementation as a reference, especially `TrafficMonitor/TaskBarDlg.cpp`, `TrafficMonitor/Win11TaskbarDlg.cpp`, and `TrafficMonitor/TrafficMonitorDlg.cpp`. Do not port unrelated features or make the Rust app depend on the C++ project.
- Do not add CPU/RAM metrics, history, skins, configuration dialogs, or a floating desktop window.
- Do not request administrator elevation; report API failures rather than silently presenting them as zero traffic.

## Review Focus

- **Taskbar auto-hide:** the overlay must not block the reveal edge; verify that it hides and returns with the taskbar (Task 3).
- **Explorer restart:** re-find the taskbar and restore the overlay after its HWND is recreated (Task 3).
- **Network route/interface changes:** reset the rate baseline on interface changes and avoid false spikes (Tasks 1–2).
- **Unavailable or reset counters:** show unavailable values rather than a success-shaped zero (Tasks 1–2, 4).
- **DPI, taskbar alignment, and multiple monitors:** keep placement and size correct on the primary taskbar (Task 3).

---

## File Structure

- `Cargo.toml` — application metadata and the narrowly enabled Win32 API features.
- `src/main.rs` — initialize the application and run the Windows message loop.
- `src/lib.rs` — module declarations and testable application logic.
- `src/network.rs` — route-candidate selection, counter snapshots, rate calculations, and pure unit tests.
- `src/windows_network.rs` — Windows IP Helper calls and conversion into platform-independent network types.
- `src/display.rs` — compact speed formatting and formatting tests.
- `src/taskbar.rs` — taskbar discovery, overlay window, geometry, visibility, and taskbar-related tests.
- `README.md` — build, run, behavior, and Windows taskbar compatibility notes.

### Task 1: Create the Rust application and testable rate logic

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `src/lib.rs`
- Create: `src/network.rs`
- Create: `src/display.rs`

**Interfaces:**
- `CounterSnapshot { interface_indices: Vec<u32>, received_bytes: u64, sent_bytes: u64 }`
- `RateSample { download_bytes_per_second: f64, upload_bytes_per_second: f64 }`
- `RateError::ZeroElapsed`
- `calculate_rate(previous: Option<&CounterSnapshot>, current: &CounterSnapshot, elapsed: Duration) -> Result<RateSample, RateError>`
- `format_rate(bytes_per_second: f64) -> String`

- [ ] **Step 1: Write failing tests** for `calculate_rate`: first sample is zero, one-second byte deltas become bytes/second, changed interface sets produce zero for the new baseline, decreased counters are treated as a reset, and zero elapsed time returns `RateError`.
- [ ] **Step 2: Run `cargo test`** and confirm the new rate tests fail because their implementations do not exist.
- [ ] **Step 3: Implement the data types and rate calculation** in `src/network.rs`. Treat a changed interface set or a counter decrease as a baseline reset, not as a negative rate.
- [ ] **Step 4: Write failing formatting tests** in `src/display.rs`: `0` formats as `0 B/s`, `1536` as `1.5 KB/s`, and `1_572_864` as `1.5 MB/s` using 1024-based units and one decimal place.
- [ ] **Step 5: Implement `format_rate`** and run `cargo test`; all rate and formatting tests must pass.
- [ ] **Step 6: Run `cargo check`** to confirm the new crate compiles before adding Windows-specific sampling.

### Task 2: Read counters from the default-route interfaces

**Files:**
- Create: `src/windows_network.rs`
- Modify: `src/network.rs`
- Modify: `Cargo.toml`

**Interfaces:**
- `AddressFamily::{Ipv4, Ipv6}`
- `RouteCandidate { interface_index: u32, family: AddressFamily, route_metric: u32, interface_metric: u32, is_up: bool, is_loopback: bool }`
- `select_default_interfaces(candidates: &[RouteCandidate]) -> Vec<u32>`
- `NetworkError::{NoDefaultRoute, WindowsApi { function: &'static str, code: u32 }}`
- `read_default_route_counters() -> Result<CounterSnapshot, NetworkError>`

- [ ] **Step 1: Write failing tests** for `select_default_interfaces`: select the lowest combined route/interface metric for each address family, ignore down and loopback interfaces, and deduplicate an interface selected for both IPv4 and IPv6.
- [ ] **Step 2: Run `cargo test`** and confirm the route-selection tests fail before implementation.
- [ ] **Step 3: Implement `select_default_interfaces`** in `src/network.rs`, breaking metric ties by the lowest interface index for deterministic results.
- [ ] **Step 4: Implement `read_default_route_counters`** in `src/windows_network.rs` using `GetIpForwardTable2` and `GetIfTable2`; free every returned table with the corresponding IP Helper cleanup API. Sum the 64-bit receive/transmit counters for the selected, deduplicated interface indices.
- [ ] **Step 5: Return a descriptive `NetworkError`** if there is no usable default route or a Windows API call fails. Do not convert errors to zero counters.
- [ ] **Step 6: Run `cargo test` and `cargo check` on Windows**; route-selection tests must pass and the Win32 backend must compile.

### Task 3: Render and attach the overlay to the taskbar

**Files:**
- Create: `src/taskbar.rs`
- Modify: `src/lib.rs`
- Modify: `src/main.rs`
- Modify: `Cargo.toml`

**Interfaces:**
- `Rect { left: i32, top: i32, right: i32, bottom: i32 }`
- `Size { width: i32, height: i32 }`
- `TaskbarGeometry { taskbar: Rect, notification_area: Rect, dpi: u32 }`
- `calculate_overlay_rect(geometry: &TaskbarGeometry, size: Size) -> Rect`
- `TaskbarError::{TaskbarNotFound, WindowsApi { function: &'static str, code: u32 }}`
- `OverlayWindow::create() -> Result<OverlayWindow, TaskbarError>`
- `OverlayWindow::set_rates(download: &str, upload: &str)`
- `OverlayWindow::sync_taskbar() -> Result<(), TaskbarError>`

- [ ] **Step 1: Write failing geometry tests** for the Windows 11 bottom taskbar at 100% and 150% DPI, including non-zero monitor coordinates and different notification-area widths. Assert that the counter is beside the notification area and remains within the taskbar bounds.
- [ ] **Step 2: Run `cargo test`** and confirm the geometry tests fail before implementation.
- [ ] **Step 3: Implement the pure geometry calculation** in `src/taskbar.rs`, scaling the overlay dimensions by the taskbar DPI.
- [ ] **Step 4: Create the native overlay window** with no activation, no taskbar button, and hit-testing that passes mouse input through to the taskbar. Draw only the two speed values.
- [ ] **Step 5: Discover the primary taskbar and notification area** using Shell window enumeration; re-query geometry when it changes rather than assuming a fixed screen coordinate.
- [ ] **Step 6: Handle taskbar visibility and auto-hide.** Check the appbar auto-hide state and current taskbar visibility/bounds; hide the overlay while the taskbar is hidden and show it only when the taskbar is visible. Ensure the hidden overlay cannot block the screen edge used to reveal the taskbar.
- [ ] **Step 7: Recover from Explorer restarts** by detecting an invalid/replaced taskbar HWND and reacquiring the taskbar before showing the overlay again.
- [ ] **Step 8: Run `cargo test` and manually verify** on Windows 11 with taskbar auto-hide both enabled and disabled, both centered and left-aligned taskbar buttons, and the taskbar revealed with the pointer at its screen edge.

### Task 4: Connect sampling, display, and failure handling

**Files:**
- Modify: `src/main.rs`
- Modify: `src/taskbar.rs`
- Modify: `README.md`

**Interfaces:**
- The message loop samples `read_default_route_counters()` every second and calls `calculate_rate` with the actual elapsed `Duration`.
- The taskbar overlay synchronizes its position/visibility at startup and at least every 250 ms; this check does not trigger extra network samples.

- [ ] **Step 1: Wire the one-second sampler** into the Windows message loop and pass formatted upload/download strings to `OverlayWindow::set_rates`.
- [ ] **Step 2: Handle sampling errors explicitly:** display `--` for unavailable rates and write the error to the Windows debug output; do not retain stale values or display zero as if measurement succeeded.
- [ ] **Step 3: Handle taskbar lookup failures explicitly:** keep the overlay hidden and report the failure to the Windows debug output; retry taskbar discovery without crashing.
- [ ] **Step 4: Add README instructions** for building and running, the one-second update rate, default-route selection, and the fact that Windows taskbar internals may change between OS updates.
- [ ] **Step 5: Run `cargo test`, `cargo check`, and `cargo build --release`** on Windows.
- [ ] **Step 6: Complete the manual acceptance checklist:** verify Windows 11, taskbar auto-hide on/off, centered and left-aligned buttons, Explorer restart recovery, DPI scaling, primary-monitor changes, route changes, and no false spike after a route or counter reset.
