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
#[path = "settings_tests.rs"]
mod tests;
