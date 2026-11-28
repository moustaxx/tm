# Tray speed unit selection

## Intent

Let users choose the unit shown for download and upload rates from a Windows tray icon, and remember that choice across restarts.

## Goals and non-goals

- Add a right-click tray menu with `Auto`, `kB`, `kb`, `KiB`, `Kib`, `MB`, and `MiB`.
- Keep `Auto` as the existing automatic formatting behavior.
- In a selected mode, display rates in that fixed unit using the matching decimal or binary scale.
- Persist the selected mode in the current user's local application data.
- Do not add a tray library, settings UI, or unrelated taskbar behavior.

## Constraints

- Reuse the existing Windows message loop and `windows` dependency.
- Keep the overlay's existing behavior when `Auto` is selected.
- Use decimal divisors for kB/kb/MB and binary divisors for KiB/Kib/MiB.

## Approaches

- **Native Win32 tray icon and context menu (selected):** integrates with the existing message pump and dependency; keeps the app's Windows-specific implementation self-contained.
- **Tray library:** may wrap platform details, but adds a dependency and does not avoid integrating its events with the existing loop.

## Design and remaining implementation choices

The tray menu will mark the active unit and update the formatter immediately when a user selects another item. A selection will be stored under the current user's local application data and loaded at startup; missing or invalid settings will use `Auto`. The implementation may choose a small, straightforward settings-file representation and Win32 notification-icon/menu plumbing consistent with the existing code.
