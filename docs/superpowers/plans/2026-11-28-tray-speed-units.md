# Tray Speed Unit Selection Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a tray menu for selecting and persisting the unit used to display network speeds.

**Architecture:** Add a `SpeedUnit` value and formatter in `display.rs`, plus a small settings module that reads and writes the choice under `%LOCALAPPDATA%\tm\speed-unit`. Add a native Win32 tray icon and popup menu, then connect its selection messages to the existing main loop so display changes apply immediately.

**Tech Stack:** Rust 2024, existing `windows` 0.62.2 dependency, Win32 Shell and Windows APIs.

**Spec:** `docs/superpowers/specs/2026-11-28-tray-speed-units-design.md`

## Global Constraints

- Reuse the existing Windows message loop and `windows` dependency.
- Keep the overlay's existing behavior when `Auto` is selected.
- Use decimal divisors for kB/kb/MB and binary divisors for KiB/Kib/MiB.
- Persist the selected mode in the current user's local application data.
- Do not add a tray library, settings UI, or unrelated taskbar behavior.

## Review Focus

- Missing or invalid settings must start in `Auto`; test both cases in `settings.rs`.
- Read/write failures other than a missing file must be surfaced; test file helper errors and log startup/save errors in `main.rs`.
- Bit units must convert bytes/s to bits/s and use the correct base; add formatter tests for `kb`, `Kib`, and boundary behavior.
- Choosing a unit must repaint using the latest sample without waiting for the next network sample; cover the formatting/update path and verify interactively.
- The tray menu must mark the current unit and remove its icon on shutdown; verify the menu visually and exercise `Drop` cleanup during interactive validation.

---

## File map

- Modify `src/display.rs`: define `SpeedUnit`, labels/config values, and unit-aware formatting while retaining `format_rate` as the `Auto` entry point.
- Create `src/settings.rs` and modify `src/lib.rs`: read/write the setting under the current user's local app data; isolate path-based helpers for tests.
- Create `src/tray.rs` and modify `src/main.rs`: create/destroy the native notification icon, show the right-click menu, route selections, persist changes, and refresh displayed rates immediately.
- Modify `README.md`: document tray unit selection and persistence.

### Task 1: Add unit-aware speed formatting

**Files:**
- Modify: `src/display.rs`

**Interfaces:**
- Produces `pub enum SpeedUnit { Auto, Kilobyte, Kilobit, Kibibyte, Kibibit, Megabyte, Mebibyte }`.
- Produces `SpeedUnit::label(self) -> &'static str`, `SpeedUnit::config_value(self) -> &'static str`, and `SpeedUnit::from_config_value(value: &str) -> Option<Self>`. Labels/config values are exactly `Auto`, `kB`, `kb`, `KiB`, `Kib`, `MB`, and `MiB`.
- Produces `format_rate_with_unit(bytes_per_second: f64, unit: SpeedUnit) -> String`; `format_rate(bytes_per_second)` delegates to `Auto`.

- [ ] **Step 1: Add failing formatter and parsing tests**

Add tests proving the seven labels round-trip through config values; `Auto` retains the current outputs for 0, 1536, and 1,572,864 bytes/s; 1536 bytes/s formats as `1.5 kB/s`, `12.3 kb/s`, `1.5 KiB/s`, and `12.0 Kib/s`; 1,000,000 bytes/s formats as `1.0 MB/s`; 1,048,576 bytes/s formats as `1.0 MiB/s`; negative rates remain `--`.

- [ ] **Step 2: Run the targeted tests and confirm they fail**

Run: `cargo test display::tests`
Expected: compilation fails because the newly added tests reference `SpeedUnit` and `format_rate_with_unit` before implementation.

- [ ] **Step 3: Implement `SpeedUnit` and unit-aware formatting**

Use 1000 and 1,000,000 for decimal byte units, 1024 and 1,048,576 for binary byte units; multiply the input by 8 before dividing for bit units. Fixed modes format to one decimal place with the selected suffix; preserve the current `Auto` thresholds, precision, and suffixes.

- [ ] **Step 4: Run formatter tests**

Run: `cargo test display::tests`
Expected: PASS, including unchanged existing `Auto` expectations.

### Task 2: Persist the selected unit

**Files:**
- Create: `src/settings.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- `pub fn load_speed_unit() -> std::io::Result<SpeedUnit>` returns `Auto` when the setting file is missing or contains an unknown value.
- `pub fn save_speed_unit(unit: SpeedUnit) -> std::io::Result<()>` writes the exact `SpeedUnit::config_value()` under `%LOCALAPPDATA%\tm\speed-unit`.
- Private path-based read/write helpers accept `&Path` so tests do not mutate process environment or user settings.

- [ ] **Step 1: Add failing settings tests**

Test missing file -> `Auto`, unknown value -> `Auto`, each valid config value round-trips, and a path that cannot be read/written returns an error. Add `pub mod settings;` so the new test module is compiled.

- [ ] **Step 2: Run the targeted tests and confirm they fail**

Run: `cargo test settings::tests`
Expected: compilation fails because the tests reference the not-yet-implemented settings functions.

- [ ] **Step 3: Implement the settings module**

Resolve `%LOCALAPPDATA%` with `std::env::var_os`; return an explicit I/O error if unavailable. Create the `tm` directory when saving. Treat only `NotFound` and unknown contents as `Auto`; propagate other I/O errors.

- [ ] **Step 4: Export the module and run its tests**

Run: `cargo test settings::tests`
Expected: PASS, with filesystem errors remaining observable to the caller.

### Task 3: Add the tray menu and connect it to the overlay

**Files:**
- Create: `src/tray.rs`
- Modify: `src/main.rs`
- Modify: `README.md`

**Interfaces:**
- `TrayIcon::create() -> Result<TrayIcon, TrayError>` registers a hidden native window and a Windows notification-area icon.
- `pub const WM_TRAY_CONTEXT_MENU: u32` identifies a posted right-click notification; `TrayIcon::show_context_menu(&self, current: SpeedUnit) -> Option<SpeedUnit>` builds and displays the popup, marking `current`.
- Menu command IDs are 1000-1006 in the listed order (`Auto`, `kB`, `kb`, `KiB`, `Kib`, `MB`, `MiB`); `pub fn unit_from_menu_command(id: u32) -> Option<SpeedUnit>` maps them.
- `TrayIcon` owns and removes the shell icon and destroys its hidden window in `Drop`.

- [ ] **Step 1: Add tray command mapping tests**

Test that menu command IDs 1000-1006 map, in order, to `Auto`, `kB`, `kb`, `KiB`, `Kib`, `MB`, and `MiB`, and unknown IDs are ignored. Add `pub mod tray;` so the new test module is compiled.

- [ ] **Step 2: Run the targeted tests and confirm they fail**

Run: `cargo test tray::tests`
Expected: compilation fails because the tests reference the not-yet-implemented tray APIs.

- [ ] **Step 3: Implement the native tray icon and menu**

Use `Shell_NotifyIconW` to add/remove the icon and a native popup menu with the exact seven labels. On right-button release, post `WM_TRAY_CONTEXT_MENU`; the main loop calls `show_context_menu(current_unit)`, which marks the current item and returns a chosen unit. Use the existing `windows` dependency and no new crate.

- [ ] **Step 4: Connect selections in `main.rs`**

Load the saved unit on startup and create the tray icon; log creation/load/save failures through the existing `debug` helper. When `WM_TRAY_CONTEXT_MENU` arrives, call `show_context_menu` with the active unit; on selection, update and persist it. Retain the latest successful download/upload rates and reformat them immediately; preserve `--` when the latest sample is unavailable.

- [ ] **Step 5: Document and validate the feature**

Document right-click unit selection and persistence in `README.md`. Run `cargo test` and `cargo build --release`. Interactively verify the tray labels/check mark, each selection's displayed suffix, immediate update, persistence after restart, and icon cleanup on exit.

Expected: all tests and the release build pass; manual checks confirm the requested menu and persisted selection.
