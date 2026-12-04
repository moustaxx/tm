use crate::display::SpeedUnit;
use serde_json::{Value, json};
use std::io;
use std::path::{Path, PathBuf};

pub const OVERLAY_POSITION_SCALE: u16 = 10_000;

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

#[derive(Clone, Debug, Eq, PartialEq)]
struct AppSettings {
    speed_unit: SpeedUnit,
    overlay_font: OverlayFont,
    poll_interval_ms: u64,
    network_interface: Option<u32>,
    overlay_position: Option<u16>,
    hide_when_idle: bool,
    overlay_movement_locked: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            speed_unit: SpeedUnit::Auto,
            overlay_font: OverlayFont::default(),
            poll_interval_ms: 1000,
            network_interface: None,
            overlay_position: None,
            hide_when_idle: false,
            overlay_movement_locked: false,
        }
    }
}

pub fn load_speed_unit() -> io::Result<SpeedUnit> {
    Ok(load_settings(&config_path()?)?.speed_unit)
}

pub fn save_speed_unit(unit: SpeedUnit) -> io::Result<()> {
    update_settings(|settings| settings.speed_unit = unit)
}

pub fn load_overlay_font() -> io::Result<OverlayFont> {
    Ok(load_settings(&config_path()?)?.overlay_font)
}

pub fn save_overlay_font(font: &OverlayFont) -> io::Result<()> {
    update_settings(|settings| settings.overlay_font = font.clone())
}

pub fn load_poll_interval_ms() -> io::Result<u64> {
    Ok(load_settings(&config_path()?)?.poll_interval_ms)
}

pub fn save_poll_interval_ms(interval_ms: u64) -> io::Result<()> {
    if !matches!(interval_ms, 500 | 1000 | 2000 | 5000) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unsupported polling interval",
        ));
    }
    update_settings(|settings| settings.poll_interval_ms = interval_ms)
}

pub fn load_network_interface() -> io::Result<Option<u32>> {
    Ok(load_settings(&config_path()?)?.network_interface)
}

pub fn save_network_interface(interface_index: Option<u32>) -> io::Result<()> {
    update_settings(|settings| settings.network_interface = interface_index)
}

pub fn load_overlay_position() -> io::Result<Option<u16>> {
    Ok(load_settings(&config_path()?)?.overlay_position)
}

pub fn save_overlay_position(position: Option<u16>) -> io::Result<()> {
    if position.is_some_and(|position| position > OVERLAY_POSITION_SCALE) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "overlay position must be between 0 and 10000",
        ));
    }
    update_settings(|settings| settings.overlay_position = position)
}

pub fn load_hide_when_idle() -> io::Result<bool> {
    Ok(load_settings(&config_path()?)?.hide_when_idle)
}

pub fn save_hide_when_idle(hide_when_idle: bool) -> io::Result<()> {
    update_settings(|settings| settings.hide_when_idle = hide_when_idle)
}

pub fn load_overlay_movement_locked() -> io::Result<bool> {
    Ok(load_settings(&config_path()?)?.overlay_movement_locked)
}

pub fn save_overlay_movement_locked(locked: bool) -> io::Result<()> {
    update_settings(|settings| settings.overlay_movement_locked = locked)
}

fn update_settings(update: impl FnOnce(&mut AppSettings)) -> io::Result<()> {
    let path = config_path()?;
    let mut settings = load_settings(&path)?;
    update(&mut settings);
    write_settings(&path, &settings)
}

fn config_path() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "LOCALAPPDATA environment variable is not set",
        )
    })?;
    Ok(PathBuf::from(local_app_data).join("tm").join("config.json"))
}

fn load_settings(path: &Path) -> io::Result<AppSettings> {
    match std::fs::read_to_string(path) {
        Ok(contents) => {
            let value: Value = serde_json::from_str(&contents)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
            Ok(settings_from_json(&value))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(AppSettings::default()),
        Err(error) => Err(error),
    }
}

fn settings_from_json(value: &Value) -> AppSettings {
    let defaults = AppSettings::default();
    let speed_unit = value
        .get("speed_unit")
        .and_then(Value::as_str)
        .and_then(SpeedUnit::from_config_value)
        .unwrap_or(defaults.speed_unit);

    let font = value.get("overlay_font").unwrap_or(&Value::Null);
    let default_font = &defaults.overlay_font;
    let family = font
        .get("family")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|family| !family.is_empty())
        .unwrap_or(&default_font.family)
        .to_owned();
    let point_size_tenths = font
        .get("point_size_tenths")
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
        .filter(|value| (40..=720).contains(value))
        .unwrap_or(default_font.point_size_tenths);
    let weight = font
        .get("weight")
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
        .filter(|value| (0..=1000).contains(value))
        .unwrap_or(default_font.weight);
    let italic = font
        .get("italic")
        .and_then(Value::as_bool)
        .unwrap_or(default_font.italic);

    let poll_interval_ms = value
        .get("poll_interval_ms")
        .and_then(Value::as_u64)
        .filter(|value| matches!(value, 500 | 1000 | 2000 | 5000))
        .unwrap_or(defaults.poll_interval_ms);
    let network_interface = value
        .get("network_interface")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok());
    let overlay_position = value
        .get("overlay_position_ratio")
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .filter(|value| *value <= OVERLAY_POSITION_SCALE);
    let hide_when_idle = value
        .get("hide_when_idle")
        .and_then(Value::as_bool)
        .unwrap_or(defaults.hide_when_idle);
    let overlay_movement_locked = value
        .get("overlay_movement_locked")
        .and_then(Value::as_bool)
        .unwrap_or(defaults.overlay_movement_locked);

    AppSettings {
        speed_unit,
        overlay_font: OverlayFont {
            family,
            point_size_tenths,
            weight,
            italic,
        },
        poll_interval_ms,
        network_interface,
        overlay_position,
        hide_when_idle,
        overlay_movement_locked,
    }
}

fn settings_to_json(settings: &AppSettings) -> Value {
    json!({
        "speed_unit": settings.speed_unit.config_value(),
        "overlay_font": {
            "family": settings.overlay_font.family,
            "point_size_tenths": settings.overlay_font.point_size_tenths,
            "weight": settings.overlay_font.weight,
            "italic": settings.overlay_font.italic,
        },
        "poll_interval_ms": settings.poll_interval_ms,
        "network_interface": settings.network_interface,
        "overlay_position_ratio": settings.overlay_position,
        "hide_when_idle": settings.hide_when_idle,
        "overlay_movement_locked": settings.overlay_movement_locked,
    })
}

fn write_settings(path: &Path, settings: &AppSettings) -> io::Result<()> {
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    let contents = serde_json::to_string_pretty(&settings_to_json(settings))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    std::fs::write(path, contents)
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
