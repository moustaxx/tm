use crate::display::SpeedUnit;
use std::io;
use std::path::{Path, PathBuf};

pub fn load_speed_unit() -> io::Result<SpeedUnit> {
    load_speed_unit_from(&setting_path()?)
}

pub fn save_speed_unit(unit: SpeedUnit) -> io::Result<()> {
    let path = setting_path()?;
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    save_speed_unit_to(&path, unit)
}

fn setting_path() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "LOCALAPPDATA environment variable is not set",
        )
    })?;
    Ok(PathBuf::from(local_app_data).join("tm").join("speed-unit"))
}

fn load_speed_unit_from(path: &Path) -> io::Result<SpeedUnit> {
    let value = match std::fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(SpeedUnit::Auto),
        Err(error) => return Err(error),
    };
    Ok(SpeedUnit::from_config_value(value.trim()).unwrap_or(SpeedUnit::Auto))
}

fn save_speed_unit_to(path: &Path, unit: SpeedUnit) -> io::Result<()> {
    std::fs::write(path, unit.config_value())
}

#[cfg(test)]
mod tests {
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
}
