mod commands;
mod menu;

pub use menu::show_context_menu;

use crate::display::SpeedUnit;
use crate::network::NetworkInterface;
use windows::Win32::Foundation::HWND;

pub struct MenuOptions<'a> {
    pub owner: HWND,
    pub foreground: HWND,
    pub current: SpeedUnit,
    pub current_poll_interval_ms: u64,
    pub current_interface: Option<u32>,
    pub manual_overlay_position: bool,
    pub hide_when_idle: bool,
    pub overlay_movement_locked: bool,
    pub interfaces: &'a [NetworkInterface],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    SelectSpeedUnit(SpeedUnit),
    ChooseFont,
    SelectPollInterval(u64),
    SelectInterface(Option<u32>),
    ToggleAutomaticPosition,
    ToggleHideWhenIdle,
    ToggleOverlayMovementLock,
    Exit,
}

#[cfg(test)]
use commands::{INTERFACE_COMMAND_FIRST, MENU_COMMAND_CHOOSE_FONT, menu_action_from_command};
#[cfg(test)]
use menu::track_menu_with_owner;

#[cfg(test)]
#[path = "context_menu_tests.rs"]
mod tests;
