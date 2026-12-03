use crate::display::SpeedUnit;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OverlayFont {
    pub family: String,
    pub point_size_tenths: i32,
    pub weight: i32,
    pub italic: bool,
}

impl Default for OverlayFont {
    fn default() -> Self {
        Self {
            family: "Segoe UI".to_owned(),
            point_size_tenths: 90,
            weight: 400,
            italic: false,
        }
    }
}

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

pub fn load_overlay_font() -> io::Result<OverlayFont> {
    load_overlay_font_from(&overlay_font_setting_path()?)
}

pub fn save_overlay_font(font: &OverlayFont) -> io::Result<()> {
    let path = overlay_font_setting_path()?;
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    save_overlay_font_to(&path, font)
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

pub fn load_overlay_position() -> io::Result<Option<i32>> {
    load_overlay_position_from(&overlay_position_setting_path()?)
}

pub fn save_overlay_position(position: Option<i32>) -> io::Result<()> {
    let path = overlay_position_setting_path()?;
    if let Some(position) = position {
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory)?;
        }
        save_overlay_position_to(&path, Some(position))
    } else {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }
}

pub fn load_hide_when_idle() -> io::Result<bool> {
    load_hide_when_idle_from(&hide_when_idle_setting_path()?)
}

pub fn save_hide_when_idle(hide_when_idle: bool) -> io::Result<()> {
    let path = hide_when_idle_setting_path()?;
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    save_hide_when_idle_to(&path, hide_when_idle)
}

pub fn load_overlay_movement_locked() -> io::Result<bool> {
    load_overlay_movement_locked_from(&overlay_movement_locked_setting_path()?)
}

pub fn save_overlay_movement_locked(locked: bool) -> io::Result<()> {
    let path = overlay_movement_locked_setting_path()?;
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    save_overlay_movement_locked_to(&path, locked)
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

fn overlay_font_setting_path() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "LOCALAPPDATA environment variable is not set",
        )
    })?;
    Ok(PathBuf::from(local_app_data).join("tm").join("font-family"))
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

fn overlay_position_setting_path() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "LOCALAPPDATA environment variable is not set",
        )
    })?;
    Ok(PathBuf::from(local_app_data)
        .join("tm")
        .join("overlay-position"))
}

fn hide_when_idle_setting_path() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "LOCALAPPDATA environment variable is not set",
        )
    })?;
    Ok(PathBuf::from(local_app_data)
        .join("tm")
        .join("hide-when-idle"))
}

fn overlay_movement_locked_setting_path() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "LOCALAPPDATA environment variable is not set",
        )
    })?;
    Ok(PathBuf::from(local_app_data)
        .join("tm")
        .join("overlay-movement-locked"))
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

fn load_overlay_font_from(path: &Path) -> io::Result<OverlayFont> {
    let value = match std::fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(OverlayFont::default()),
        Err(error) => return Err(error),
    };
    let mut lines = value.lines();
    let family = lines.next().unwrap_or_default().trim();
    let mut font = OverlayFont::default();
    if !family.is_empty() {
        font.family = family.to_owned();
    }
    if let Some(point_size_tenths) = lines.next().and_then(|value| value.parse::<i32>().ok())
        && (40..=720).contains(&point_size_tenths)
    {
        font.point_size_tenths = point_size_tenths;
    }
    if let Some(weight) = lines.next().and_then(|value| value.parse::<i32>().ok())
        && (0..=1000).contains(&weight)
    {
        font.weight = weight;
    }
    if let Some(italic) = lines.next() {
        font.italic = italic.trim() == "true";
    }
    Ok(font)
}

fn save_overlay_font_to(path: &Path, font: &OverlayFont) -> io::Result<()> {
    std::fs::write(
        path,
        format!(
            "{}\n{}\n{}\n{}\n",
            font.family, font.point_size_tenths, font.weight, font.italic
        ),
    )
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

fn load_overlay_position_from(path: &Path) -> io::Result<Option<i32>> {
    let value = match std::fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let value = value.trim();
    let horizontal_offset = match value.split_once(',') {
        Some((x, y)) if y.parse::<i32>().is_ok() => x.parse::<i32>(),
        Some(_) => return Ok(None),
        None => value.parse::<i32>(),
    };
    match horizontal_offset {
        Ok(x) if x >= 0 => Ok(Some(x)),
        _ => Ok(None),
    }
}

fn save_overlay_position_to(path: &Path, position: Option<i32>) -> io::Result<()> {
    match position {
        Some(x) if x >= 0 => std::fs::write(path, x.to_string()),
        Some(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "overlay position must be non-negative",
        )),
        None => match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        },
    }
}

fn load_hide_when_idle_from(path: &Path) -> io::Result<bool> {
    let value = match std::fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    Ok(value.trim() == "true")
}

fn save_hide_when_idle_to(path: &Path, hide_when_idle: bool) -> io::Result<()> {
    std::fs::write(path, hide_when_idle.to_string())
}

fn load_overlay_movement_locked_from(path: &Path) -> io::Result<bool> {
    let value = match std::fs::read_to_string(path) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    Ok(value.trim() == "true")
}

fn save_overlay_movement_locked_to(path: &Path, locked: bool) -> io::Result<()> {
    std::fs::write(path, locked.to_string())
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
