# Taskbar Overlay Two-Line Layout Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Display download/upload rates as two right-aligned lines with `↓` and `↑` arrows in Segoe UI.

**Architecture:** Store both labeled values as separate overlay text lines and paint them in two fixed rectangles. Keep the existing transparent layered window, 16 ms taskbar geometry synchronization, and DPI-aware geometry.

**Tech Stack:** Rust, Win32 GDI and layered window APIs.

**Spec:** Approved by the user in conversation 2026-11-28.

## Global Constraints

- Keep the overlay transparent outside the text.
- Use Segoe UI at a compact taskbar-appropriate size.
- Download appears above upload.
- Show `↓` for download and `↑` for upload.
- Right-align both lines and preserve the existing 16 ms taskbar synchronization.

## Review Focus

- Long unavailable values: both `--` lines remain within the overlay bounds; pinned by the formatting test in Task 1.
- 100% and 150% DPI: text height and overlay size remain within taskbar bounds; pinned by the geometry tests in Task 1.

---

### Task 1: Add the two-line Segoe UI overlay

**Files:**
- Modify: `src/taskbar.rs`
- Modify: `src/main.rs`
- Modify: `README.md`

**Interfaces:**
- `format_overlay_rates(download: &str, upload: &str) -> (String, String)`
- `overlay_size(dpi: u32) -> Size`

- [ ] **Step 1: Write failing tests** for `format_overlay_rates`: download returns `↓ 1.5 MB/s`, upload returns `↑ 256 KB/s`, and unavailable values remain `↓ --`/`↑ --`.
- [ ] **Step 2: Run `cargo test`** and confirm the two-line formatting tests fail because `format_overlay_rates` does not exist.
- [ ] **Step 3: Implement `format_overlay_rates`** in `src/taskbar.rs` and use the two result strings when painting.
- [ ] **Step 4: Create a Segoe UI font** with GDI using the taskbar DPI and paint each line in a separate right-aligned rectangle.
- [ ] **Step 5: Change the overlay dimensions** to fit two compact text lines, not one 32 px line, and update `sync_taskbar` to use `overlay_size`.
- [ ] **Step 6: Update `set_rates`** so it accepts download and upload strings and refreshes the two-line layout.
- [ ] **Step 7: Update README** to mention two stacked lines and arrows.
- [ ] **Step 8: Run `cargo test`, `cargo check`, and `cargo build --release`** and confirm all pass.
