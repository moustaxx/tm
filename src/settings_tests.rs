use super::*;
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
                    "settings-test-{timestamp}-{}-{id}",
                    std::process::id()
                ))
                .join("config.json"),
        )
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn directory(&self) -> &std::path::Path {
        self.0.parent().unwrap()
    }
}

impl Drop for TempPath {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.directory());
    }
}

#[test]
fn missing_config_uses_defaults() {
    let path = TempPath::new();
    assert_eq!(load_settings(path.path()).unwrap(), AppSettings::default());
}

#[test]
fn settings_round_trip_in_one_json_file() {
    let path = TempPath::new();
    let settings = AppSettings {
        speed_unit: SpeedUnit::Mebibyte,
        overlay_font: OverlayFont {
            family: "A font with spaces".to_owned(),
            point_size_tenths: 125,
            weight: 700,
            italic: true,
        },
        poll_interval_ms: 5000,
        network_interface: Some(12),
        overlay_position: Some(1230),
        hide_when_idle: true,
        overlay_movement_locked: true,
    };

    write_settings(path.path(), &settings).unwrap();
    assert_eq!(load_settings(path.path()).unwrap(), settings);
    let config = fs::read_to_string(path.path()).unwrap();
    assert!(config.contains("\"speed_unit\""));
    assert!(config.contains("\"overlay_font\""));
    assert!(config.contains("\"poll_interval_ms\""));
    assert!(config.contains("\"overlay_position_ratio\": 1230"));
}

#[test]
fn invalid_config_values_use_individual_defaults() {
    let path = TempPath::new();
    fs::create_dir_all(path.directory()).unwrap();
    fs::write(
        path.path(),
        r#"{
            "speed_unit": "unknown",
            "overlay_font": {"family": " ", "point_size_tenths": 900, "weight": -1},
            "poll_interval_ms": 750,
            "network_interface": "invalid",
            "overlay_position": -1,
            "hide_when_idle": "invalid",
            "overlay_movement_locked": true
        }"#,
    )
    .unwrap();

    let expected = AppSettings {
        overlay_movement_locked: true,
        ..AppSettings::default()
    };
    assert_eq!(load_settings(path.path()).unwrap(), expected);
}

#[test]
fn legacy_pixel_position_is_ignored() {
    let path = TempPath::new();
    fs::create_dir_all(path.directory()).unwrap();
    fs::write(path.path(), r#"{"overlay_position": 640}"#).unwrap();

    let settings = load_settings(path.path()).unwrap();
    assert_eq!(settings.overlay_position, None);
}

#[test]
fn saving_a_setting_preserves_the_other_settings() {
    let path = TempPath::new();
    let settings = AppSettings {
        hide_when_idle: true,
        ..AppSettings::default()
    };
    write_settings(path.path(), &settings).unwrap();

    let mut loaded = load_settings(path.path()).unwrap();
    loaded.speed_unit = SpeedUnit::Kilobyte;
    write_settings(path.path(), &loaded).unwrap();

    let loaded = load_settings(path.path()).unwrap();
    assert_eq!(loaded.speed_unit, SpeedUnit::Kilobyte);
    assert!(loaded.hide_when_idle);
}

#[test]
fn legacy_setting_files_are_ignored() {
    let path = TempPath::new();
    fs::create_dir_all(path.directory()).unwrap();
    fs::write(path.directory().join("speed-unit"), "MiB").unwrap();

    let settings = load_settings(path.path()).unwrap();
    assert_eq!(settings, AppSettings::default());
    assert!(!path.path().exists());
    assert!(path.directory().join("speed-unit").is_file());
}

#[test]
fn unsupported_values_cannot_be_saved() {
    assert!(save_poll_interval_ms(750).is_err());
    assert!(save_overlay_position(Some(10_001)).is_err());
}
