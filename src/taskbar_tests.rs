use super::*;

const WS_EX_TRANSPARENT: u32 = 0x20;
const WS_EX_TOPMOST: u32 = 0x00000008;

fn assert_overlay_is_beside_notification_area(geometry: TaskbarGeometry, size: Size) {
    let overlay = calculate_overlay_rect(&geometry, size);
    assert!(overlay.left >= geometry.taskbar.left);
    assert!(overlay.right <= geometry.taskbar.right);
    assert!(overlay.top >= geometry.taskbar.top);
    assert!(overlay.bottom <= geometry.taskbar.bottom);
    assert!(overlay.right <= geometry.notification_area.left);
}

#[test]
fn places_overlay_on_bottom_taskbar_at_100_percent_dpi() {
    let geometry = TaskbarGeometry {
        taskbar: Rect {
            left: 1920,
            top: 1040,
            right: 3840,
            bottom: 1080,
        },
        notification_area: Rect {
            left: 3480,
            top: 1040,
            right: 3840,
            bottom: 1080,
        },
        dpi: 96,
    };
    let overlay = calculate_overlay_rect(
        &geometry,
        Size {
            width: 180,
            height: 32,
        },
    );
    assert_eq!(overlay.left, 3292);
    assert_eq!(overlay.right, 3472);
    assert_eq!(overlay.top, 1044);
    assert_eq!(overlay.bottom, 1076);
    assert_overlay_is_beside_notification_area(
        geometry,
        Size {
            width: 180,
            height: 32,
        },
    );
}

#[test]
fn places_overlay_on_bottom_taskbar_at_150_percent_dpi() {
    let geometry = TaskbarGeometry {
        taskbar: Rect {
            left: -1920,
            top: 1040,
            right: 0,
            bottom: 1080,
        },
        notification_area: Rect {
            left: -360,
            top: 1040,
            right: 0,
            bottom: 1080,
        },
        dpi: 144,
    };
    let overlay = calculate_overlay_rect(
        &geometry,
        Size {
            width: 180,
            height: 32,
        },
    );
    assert_eq!(overlay.left, -642);
    assert_eq!(overlay.right, -372);
    assert_eq!(overlay.top, 1040);
    assert_eq!(overlay.bottom, 1080);
    assert_overlay_is_beside_notification_area(
        geometry,
        Size {
            width: 180,
            height: 32,
        },
    );
}

#[test]
fn centers_autohide_child_using_taskbar_client_coordinates() {
    assert_eq!(centered_overlay_y(40, 32), 4);
    assert_eq!(centered_overlay_y(32, 32), 0);
    assert_eq!(centered_overlay_y(8, 32), -12);
}

#[test]
fn manually_positions_overlay_horizontally_within_taskbar_bounds() {
    let geometry = TaskbarGeometry {
        taskbar: Rect {
            left: -1920,
            top: 1040,
            right: 0,
            bottom: 1080,
        },
        notification_area: Rect {
            left: -360,
            top: 1040,
            right: 0,
            bottom: 1080,
        },
        dpi: 96,
    };
    let overlay = calculate_manual_overlay_rect(
        &geometry,
        Size {
            width: 180,
            height: 32,
        },
        3333,
    );
    assert_eq!(
        overlay,
        Rect {
            left: -1280,
            top: 1044,
            right: -1100,
            bottom: 1076,
        }
    );

    let clamped = calculate_manual_overlay_rect(
        &geometry,
        Size {
            width: 180,
            height: 32,
        },
        10_000,
    );
    assert_eq!(clamped.right, geometry.taskbar.right);
    assert_eq!(clamped.top, geometry.taskbar.top + 4);
    assert_eq!(clamped.bottom, geometry.taskbar.top + 36);
}

#[test]
fn manual_overlay_width_expands_to_the_right() {
    let geometry = TaskbarGeometry {
        taskbar: Rect {
            left: 100,
            top: 1040,
            right: 1100,
            bottom: 1080,
        },
        notification_area: Rect {
            left: 900,
            top: 1040,
            right: 1100,
            bottom: 1080,
        },
        dpi: 96,
    };
    let narrow = calculate_manual_overlay_rect(
        &geometry,
        Size {
            width: 120,
            height: 32,
        },
        2000,
    );
    let wide = calculate_manual_overlay_rect(
        &geometry,
        Size {
            width: 240,
            height: 32,
        },
        2000,
    );

    assert_eq!(narrow.left, wide.left);
    assert!(wide.right > narrow.right);
    assert_eq!(narrow.top, wide.top);
}

#[test]
fn manual_overlay_position_scales_proportionally_across_taskbar_sizes() {
    let small_geometry = TaskbarGeometry {
        taskbar: Rect {
            left: 0,
            top: 1040,
            right: 1000,
            bottom: 1080,
        },
        notification_area: Rect {
            left: 900,
            top: 1040,
            right: 1000,
            bottom: 1080,
        },
        dpi: 96,
    };
    let large_geometry = TaskbarGeometry {
        taskbar: Rect {
            left: -1920,
            top: 1040,
            right: 0,
            bottom: 1080,
        },
        notification_area: Rect {
            left: -360,
            top: 1040,
            right: 0,
            bottom: 1080,
        },
        dpi: 120,
    };
    let size = Size {
        width: 180,
        height: 32,
    };
    let small = calculate_manual_overlay_rect(&small_geometry, size, 5000);
    let large = calculate_manual_overlay_rect(&large_geometry, size, 5000);

    assert_eq!(small.left, 500);
    assert_eq!(large.left, -960);
}

#[test]
fn manual_offset_is_saved_as_taskbar_width_ratio() {
    assert_eq!(position_ratio_from_offset(1920, 640), 3333);
    assert_eq!(position_ratio_from_offset(1920, i32::MAX), 10_000);
}

#[test]
fn keeps_overlay_hidden_for_auto_hidden_taskbar_bounds() {
    assert!(!should_show_overlay(true, 2, true));
    assert!(should_show_overlay(true, 40, true));
    assert!(should_show_overlay(true, 40, false));
    assert!(!should_show_overlay(false, 40, false));
}

#[test]
fn hides_overlay_only_when_idle_hiding_is_enabled_and_traffic_is_inactive() {
    assert!(!should_show_overlay_for_traffic(true, true, false));
    assert!(should_show_overlay_for_traffic(true, true, true));
    assert!(should_show_overlay_for_traffic(true, false, false));
    assert!(!should_show_overlay_for_traffic(false, false, true));
}

#[test]
fn overlay_window_uses_nonactivating_child_window_flags() {
    let extended_style = overlay_window_flags();
    assert_ne!(extended_style & WS_EX_NOACTIVATE, 0);
    assert_eq!(extended_style & WS_EX_TOPMOST, 0);
    assert_eq!(extended_style & WS_EX_TRANSPARENT, 0);
}

#[test]
fn overlay_window_is_layered_for_visual_transparency() {
    let extended_style = overlay_window_flags();
    assert_ne!(extended_style & WS_EX_LAYERED, 0);
}

#[test]
fn layered_overlay_alpha_keeps_background_pixels_hittable() {
    let mut pixels = [0, 0, 0, 0, 64, 64, 64, 0, 255, 255, 255, 0];

    make_layered_pixels_hittable(&mut pixels);

    assert_eq!(pixels, [1, 1, 1, 1, 64, 64, 64, 64, 255, 255, 255, 255]);
}

#[test]
fn taskbar_sync_matches_trafficmonitor_interval() {
    assert_eq!(taskbar_sync_interval_ms(), 100);
}

#[test]
fn hidden_overlay_does_not_need_render() {
    assert!(!overlay_needs_render(false, true));
    assert!(overlay_needs_render(true, true));
    assert!(!overlay_needs_render(true, false));
}

#[test]
fn hidden_taskbar_and_overlay_skip_geometry_sync() {
    assert!(!taskbar_geometry_sync_needed(false, false));
    assert!(taskbar_geometry_sync_needed(true, false));
    assert!(taskbar_geometry_sync_needed(false, true));
}

#[test]
fn formats_download_and_upload_on_separate_lines() {
    assert_eq!(
        format_overlay_rates("1.5 MB/s", "256 KB/s"),
        ("↓ 1.5 MB/s".to_string(), "↑ 256 KB/s".to_string())
    );
}

#[test]
fn overlay_text_style_depends_on_positioning_mode() {
    assert_eq!(overlay_text_style(false, 96), (0, DT_RIGHT));
    assert_eq!(overlay_text_style(true, 96), (4, DT_LEFT));
}

#[test]
fn unavailable_overlay_rates_keep_direction_arrows() {
    assert_eq!(
        format_overlay_rates("--", "--"),
        ("↓ --".to_string(), "↑ --".to_string())
    );
}

#[test]
fn overlay_size_is_tall_enough_for_two_lines() {
    assert_eq!(
        overlay_size(96),
        Size {
            width: 180,
            height: 32
        }
    );
    assert_eq!(
        overlay_size(144),
        Size {
            width: 180,
            height: 32
        }
    );
}

#[test]
fn overlay_height_grows_with_font_size_and_picker_respects_taskbar_height() {
    assert_eq!(overlay_size_for_font(90).height, 32);
    assert_eq!(overlay_size_for_font(120).height, 40);
    assert_eq!(max_font_size_points(40, 96), 15);
    assert_eq!(max_font_size_points(40, 144), 10);
}
