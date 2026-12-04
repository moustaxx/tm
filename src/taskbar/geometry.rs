use crate::settings::OVERLAY_POSITION_SCALE;

const NOTIFICATION_AREA_GAP: i32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskbarGeometry {
    pub taskbar: Rect,
    pub notification_area: Rect,
    pub dpi: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskbarError {
    TaskbarNotFound,
    WindowsApi { function: &'static str, code: u32 },
    InvalidFontSelection,
}
pub(super) fn max_font_size_points(taskbar_height: i32, dpi: u32) -> i32 {
    let logical_height = taskbar_height.max(1) as f64 * 96.0 / dpi.max(96) as f64;
    ((logical_height * 3.0 / 8.0).floor() as i32).clamp(4, 72)
}

pub(super) fn overlay_size_for_font(point_size_tenths: i32) -> Size {
    let mut size = overlay_size(96);
    let line_height = (point_size_tenths.max(1) as f64 * 96.0 / 720.0).ceil() as i32;
    size.height = size.height.max(line_height * 2 + 8);
    size
}

pub(super) fn centered_overlay_y(container_height: i32, overlay_height: i32) -> i32 {
    (container_height - overlay_height) / 2
}
pub fn calculate_overlay_rect(geometry: &TaskbarGeometry, size: Size) -> Rect {
    let scale = geometry.dpi as f64 / 96.0;
    let mut width = ((size.width as f64 * scale).round() as i32).max(1);
    let mut height = ((size.height as f64 * scale).round() as i32).max(1);

    width = width.min(geometry.taskbar.right - geometry.taskbar.left);
    height = height.min(geometry.taskbar.bottom - geometry.taskbar.top);

    let gap = ((NOTIFICATION_AREA_GAP as f64 * scale).round() as i32).max(1);
    let right = (geometry.notification_area.left - gap).min(geometry.taskbar.right);
    let left = (right - width).max(geometry.taskbar.left);
    let top =
        geometry.taskbar.top + ((geometry.taskbar.bottom - geometry.taskbar.top - height) / 2);

    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

pub fn calculate_manual_overlay_rect(
    geometry: &TaskbarGeometry,
    size: Size,
    position_ratio: u16,
) -> Rect {
    let scale = geometry.dpi as f64 / 96.0;
    let width = ((size.width as f64 * scale).round() as i32)
        .max(1)
        .min(geometry.taskbar.right - geometry.taskbar.left);
    let height = ((size.height as f64 * scale).round() as i32)
        .max(1)
        .min(geometry.taskbar.bottom - geometry.taskbar.top);
    let taskbar_width = geometry.taskbar.right - geometry.taskbar.left;
    let max_offset = (taskbar_width - width).max(0);
    let ratio = position_ratio.min(OVERLAY_POSITION_SCALE) as i64;
    let horizontal_offset = ((taskbar_width as i64 * ratio + i64::from(OVERLAY_POSITION_SCALE) / 2)
        / i64::from(OVERLAY_POSITION_SCALE)) as i32;
    let left = geometry.taskbar.left + horizontal_offset.min(max_offset);
    let top =
        geometry.taskbar.top + ((geometry.taskbar.bottom - geometry.taskbar.top - height) / 2);

    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

pub(super) fn position_ratio_from_offset(taskbar_width: i32, offset: i32) -> u16 {
    if taskbar_width <= 0 {
        return 0;
    }

    let offset = offset.clamp(0, taskbar_width);
    ((offset as i64 * i64::from(OVERLAY_POSITION_SCALE) + i64::from(taskbar_width) / 2)
        / i64::from(taskbar_width)) as u16
}

pub fn overlay_size(_dpi: u32) -> Size {
    Size {
        width: 180,
        height: 32,
    }
}
