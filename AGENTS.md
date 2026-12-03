# Agent instructions

## Project

`tm` is a Windows 11 taskbar traffic monitor written in Rust 2024. It uses
Windows APIs through the `windows` crate and does not require administrator
elevation.

## Project structure

- `src/main.rs` owns the sampling loop and dispatches overlay menu actions.
- `src/taskbar.rs` manages the Win32 overlay and taskbar geometry.
- `src/context_menu.rs` builds the overlay menu and maps menu commands.
- `src/display.rs` formats transfer rates and defines speed units.
- `src/network.rs` calculates rates; `src/windows_network.rs` reads Windows
  network counters and routes.
- `src/settings.rs` loads and saves the selected speed unit.

Follow the existing module boundaries and Win32 patterns. Keep changes focused,
preserve existing behavior, and report Windows API failures using the project's
existing error handling and debug logging patterns. Add focused unit tests for
new or changed behavior in the relevant module.

## Build and verification

- Run `cargo fmt` after Rust code changes.
- Run `cargo test` for code changes.
- Run `cargo clippy --all-targets -- -D warnings` for Rust code changes.
- Run `cargo build --release` when verifying a production build. Use a Visual
  Studio developer environment with the MSVC toolchain.
- Documentation-only changes do not require a build or test run.
