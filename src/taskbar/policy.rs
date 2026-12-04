pub fn should_show_overlay(taskbar_visible: bool, taskbar_height: i32, auto_hidden: bool) -> bool {
    let _ = auto_hidden;
    taskbar_visible && taskbar_height > 2
}

pub fn should_show_overlay_for_traffic(
    taskbar_should_show: bool,
    hide_when_idle: bool,
    traffic_active: bool,
) -> bool {
    taskbar_should_show && (!hide_when_idle || traffic_active)
}

pub fn taskbar_sync_interval_ms() -> u64 {
    100
}

pub fn overlay_needs_render(overlay_visible: bool, title_changed: bool) -> bool {
    overlay_visible && title_changed
}

pub fn taskbar_geometry_sync_needed(taskbar_should_show: bool, overlay_visible: bool) -> bool {
    taskbar_should_show || overlay_visible
}

pub fn format_overlay_rates(download: &str, upload: &str) -> (String, String) {
    (format!("↓ {download}"), format!("↑ {upload}"))
}
