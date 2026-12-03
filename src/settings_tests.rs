use super::*;
use crate::display::SpeedUnit;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempPath(PathBuf);

impl TempPath {
    fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        Self(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target")
                .join(format!(
                    "speed-unit-{timestamp}-{}-{id}",
                    std::process::id()
                )),
        )
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for TempPath {
    fn drop(&mut self) {
        if self.0.is_dir() {
            let _ = fs::remove_dir(&self.0);
        } else {
            let _ = fs::remove_file(&self.0);
        }
    }
}

#[test]
fn missing_setting_defaults_to_auto() {
    let path = TempPath::new();
    assert_eq!(load_speed_unit_from(path.path()).unwrap(), SpeedUnit::Auto);
}

#[test]
fn unknown_setting_defaults_to_auto() {
    let path = TempPath::new();
    fs::write(path.path(), "unknown").unwrap();
    assert_eq!(load_speed_unit_from(path.path()).unwrap(), SpeedUnit::Auto);
}

#[test]
fn valid_settings_round_trip() {
    let path = TempPath::new();
    let units = [
        SpeedUnit::Auto,
        SpeedUnit::Kilobyte,
        SpeedUnit::Kilobit,
        SpeedUnit::Kibibyte,
        SpeedUnit::Kibibit,
        SpeedUnit::Megabyte,
        SpeedUnit::Mebibyte,
    ];

    for unit in units {
        save_speed_unit_to(path.path(), unit).unwrap();
        assert_eq!(
            fs::read_to_string(path.path()).unwrap(),
            unit.config_value()
        );
        assert_eq!(load_speed_unit_from(path.path()).unwrap(), unit);
    }
}

#[test]
fn file_errors_are_returned() {
    let path = TempPath::new();
    fs::create_dir(path.path()).unwrap();

    assert!(load_speed_unit_from(path.path()).is_err());
    assert!(save_speed_unit_to(path.path(), SpeedUnit::Kilobyte).is_err());
}

#[test]
fn overlay_font_defaults_to_segoe_ui_and_round_trips() {
    let path = TempPath::new();
    assert_eq!(
        load_overlay_font_from(path.path()).unwrap(),
        OverlayFont::default()
    );

    let font = OverlayFont {
        family: "A font with spaces".to_owned(),
        point_size_tenths: 125,
        weight: 700,
        italic: true,
    };
    save_overlay_font_to(path.path(), &font).unwrap();
    assert_eq!(load_overlay_font_from(path.path()).unwrap(), font);
}

#[test]
fn invalid_overlay_font_options_use_defaults() {
    let path = TempPath::new();
    fs::write(path.path(), " \ninvalid\n2000\ninvalid\n").unwrap();
    assert_eq!(
        load_overlay_font_from(path.path()).unwrap(),
        OverlayFont::default()
    );
}

#[test]
fn polling_interval_defaults_to_one_second() {
    let path = TempPath::new();
    assert_eq!(load_poll_interval_ms_from(path.path()).unwrap(), 1000);
    fs::write(path.path(), "unsupported").unwrap();
    assert_eq!(load_poll_interval_ms_from(path.path()).unwrap(), 1000);
}

#[test]
fn polling_interval_round_trips_supported_values() {
    let path = TempPath::new();
    for interval_ms in [500, 1000, 2000, 5000] {
        save_poll_interval_ms_to(path.path(), interval_ms).unwrap();
        assert_eq!(
            fs::read_to_string(path.path()).unwrap(),
            interval_ms.to_string()
        );
        assert_eq!(
            load_poll_interval_ms_from(path.path()).unwrap(),
            interval_ms
        );
    }
}

#[test]
fn unsupported_polling_interval_is_rejected() {
    let path = TempPath::new();
    assert!(save_poll_interval_ms_to(path.path(), 750).is_err());
}

#[test]
fn network_interface_defaults_to_automatic_and_round_trips() {
    let path = TempPath::new();
    assert_eq!(load_network_interface_from(path.path()).unwrap(), None);

    save_network_interface_to(path.path(), Some(12)).unwrap();
    assert_eq!(fs::read_to_string(path.path()).unwrap(), "12");
    assert_eq!(load_network_interface_from(path.path()).unwrap(), Some(12));

    save_network_interface_to(path.path(), None).unwrap();
    assert_eq!(fs::read_to_string(path.path()).unwrap(), "auto");
    assert_eq!(load_network_interface_from(path.path()).unwrap(), None);
}

#[test]
fn invalid_network_interface_setting_defaults_to_automatic() {
    let path = TempPath::new();
    fs::write(path.path(), "invalid").unwrap();
    assert_eq!(load_network_interface_from(path.path()).unwrap(), None);
}

#[test]
fn overlay_position_defaults_to_automatic_and_round_trips() {
    let path = TempPath::new();
    assert_eq!(load_overlay_position_from(path.path()).unwrap(), None);

    save_overlay_position_to(path.path(), Some(123)).unwrap();
    assert_eq!(fs::read_to_string(path.path()).unwrap(), "123");
    assert_eq!(load_overlay_position_from(path.path()).unwrap(), Some(123));

    save_overlay_position_to(path.path(), None).unwrap();
    assert_eq!(load_overlay_position_from(path.path()).unwrap(), None);

    fs::write(path.path(), "123,8").unwrap();
    assert_eq!(load_overlay_position_from(path.path()).unwrap(), Some(123));
}

#[test]
fn invalid_overlay_positions_default_to_automatic() {
    let path = TempPath::new();
    for value in ["invalid", "-1,4", "-1", "x,4", "1,2,3"] {
        fs::write(path.path(), value).unwrap();
        assert_eq!(load_overlay_position_from(path.path()).unwrap(), None);
    }

    assert!(save_overlay_position_to(path.path(), Some(-1)).is_err());
}

#[test]
fn hide_when_idle_defaults_to_false_and_round_trips() {
    let path = TempPath::new();
    assert!(!load_hide_when_idle_from(path.path()).unwrap());

    save_hide_when_idle_to(path.path(), true).unwrap();
    assert_eq!(fs::read_to_string(path.path()).unwrap(), "true");
    assert!(load_hide_when_idle_from(path.path()).unwrap());

    save_hide_when_idle_to(path.path(), false).unwrap();
    assert_eq!(fs::read_to_string(path.path()).unwrap(), "false");
    assert!(!load_hide_when_idle_from(path.path()).unwrap());
}

#[test]
fn invalid_hide_when_idle_defaults_to_false() {
    let path = TempPath::new();
    fs::write(path.path(), "invalid").unwrap();
    assert!(!load_hide_when_idle_from(path.path()).unwrap());
}

#[test]
fn overlay_movement_lock_defaults_to_false_and_round_trips() {
    let path = TempPath::new();
    assert!(!load_overlay_movement_locked_from(path.path()).unwrap());

    save_overlay_movement_locked_to(path.path(), true).unwrap();
    assert_eq!(fs::read_to_string(path.path()).unwrap(), "true");
    assert!(load_overlay_movement_locked_from(path.path()).unwrap());

    save_overlay_movement_locked_to(path.path(), false).unwrap();
    assert!(!load_overlay_movement_locked_from(path.path()).unwrap());
}

#[test]
fn invalid_overlay_movement_lock_defaults_to_false() {
    let path = TempPath::new();
    fs::write(path.path(), "invalid").unwrap();
    assert!(!load_overlay_movement_locked_from(path.path()).unwrap());
}
