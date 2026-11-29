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

pub fn load_poll_interval_ms() -> io::Result<u64> {
    load_poll_interval_ms_from(&poll_interval_setting_path()?)
}

pub fn save_poll_interval_ms(interval_ms: u64) -> io::Result<()> {
    let path = poll_interval_setting_path()?;
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    save_poll_interval_ms_to(&path, interval_ms)
}

pub fn load_network_interface() -> io::Result<Option<u32>> {
    load_network_interface_from(&network_interface_setting_path()?)
}

pub fn save_network_interface(interface_index: Option<u32>) -> io::Result<()> {
    let path = network_interface_setting_path()?;
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    save_network_interface_to(&path, interface_index)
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

fn poll_interval_setting_path() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "LOCALAPPDATA environment variable is not set",
        )
    })?;
    Ok(PathBuf::from(local_app_data)
        .join("tm")
        .join("poll-interval-ms"))
}

fn network_interface_setting_path() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "LOCALAPPDATA environment variable is not set",
        )
    })?;
    Ok(PathBuf::from(local_app_data)
        .join("tm")
        .join("network-interface"))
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

fn load_poll_interval_ms_from(path: &Path) -> io::Result<u64> {
    let value = match std::fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(1000),
        Err(error) => return Err(error),
    };
    let interval_ms = value.trim().parse::<u64>().unwrap_or(1000);
    Ok(if matches!(interval_ms, 500 | 1000 | 2000 | 5000) {
        interval_ms
    } else {
        1000
    })
}

fn save_poll_interval_ms_to(path: &Path, interval_ms: u64) -> io::Result<()> {
    if matches!(interval_ms, 500 | 1000 | 2000 | 5000) {
        std::fs::write(path, interval_ms.to_string())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unsupported polling interval",
        ))
    }
}

fn load_network_interface_from(path: &Path) -> io::Result<Option<u32>> {
    let value = match std::fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(value.trim().parse::<u32>().ok())
}

fn save_network_interface_to(path: &Path, interface_index: Option<u32>) -> io::Result<()> {
    let value = interface_index.map_or_else(|| "auto".to_owned(), |index| index.to_string());
    std::fs::write(path, value)
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
