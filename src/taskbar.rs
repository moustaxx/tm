mod geometry;
mod native;
mod policy;

pub use geometry::{
    Rect, Size, TaskbarError, TaskbarGeometry, calculate_manual_overlay_rect,
    calculate_overlay_rect, overlay_size,
};
pub use native::{
    OverlayWindow, WM_OVERLAY_CONTEXT_MENU, WM_OVERLAY_DRAG_MOVED, WM_OVERLAY_DRAG_STARTED,
    WM_OVERLAY_POSITION_CHANGED, overlay_window_flags,
};
pub use policy::{
    format_overlay_rates, overlay_needs_render, should_show_overlay,
    should_show_overlay_for_traffic, taskbar_geometry_sync_needed, taskbar_sync_interval_ms,
};

#[cfg(test)]
use geometry::{
    centered_overlay_y, max_font_size_points, overlay_size_for_font, position_ratio_from_offset,
};
#[cfg(test)]
use native::{
    DT_LEFT, DT_RIGHT, WS_EX_LAYERED, WS_EX_NOACTIVATE, make_layered_pixels_hittable,
    overlay_text_style,
};

#[cfg(test)]
#[path = "taskbar_tests.rs"]
mod tests;
