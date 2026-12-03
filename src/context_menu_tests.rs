use super::*;
use crate::display::SpeedUnit;
use crate::network::NetworkInterface;

#[test]
fn maps_unit_submenu_and_exit_commands() {
    let units = [
        SpeedUnit::Auto,
        SpeedUnit::Kilobyte,
        SpeedUnit::Kilobit,
        SpeedUnit::Kibibyte,
        SpeedUnit::Kibibit,
        SpeedUnit::Megabyte,
        SpeedUnit::Mebibyte,
    ];

    for (index, unit) in units.into_iter().enumerate() {
        assert_eq!(
            menu_action_from_command(1000 + index as u32, &[]),
            Some(MenuAction::SelectSpeedUnit(unit))
        );
    }
    assert_eq!(menu_action_from_command(1007, &[]), Some(MenuAction::Exit));
    assert_eq!(
        menu_action_from_command(1008, &[]),
        Some(MenuAction::ToggleAutomaticPosition)
    );
    assert_eq!(
        menu_action_from_command(1009, &[]),
        Some(MenuAction::ToggleHideWhenIdle)
    );
    assert_eq!(
        menu_action_from_command(1011, &[]),
        Some(MenuAction::ToggleOverlayMovementLock)
    );
}

#[test]
fn maps_polling_interval_submenu_commands() {
    for (index, interval_ms) in [500, 1000, 2000, 5000].into_iter().enumerate() {
        assert_eq!(
            menu_action_from_command(1100 + index as u32, &[]),
            Some(MenuAction::SelectPollInterval(interval_ms))
        );
    }
    assert_eq!(menu_action_from_command(1104, &[]), None);
}

#[test]
fn maps_network_interface_commands() {
    let interfaces = [
        NetworkInterface {
            index: 4,
            name: "Ethernet".to_owned(),
        },
        NetworkInterface {
            index: 9,
            name: "Wi-Fi".to_owned(),
        },
    ];

    assert_eq!(
        menu_action_from_command(INTERFACE_COMMAND_FIRST, &interfaces),
        Some(MenuAction::SelectInterface(None))
    );
    assert_eq!(
        menu_action_from_command(INTERFACE_COMMAND_FIRST + 1, &interfaces),
        Some(MenuAction::SelectInterface(Some(4)))
    );
    assert_eq!(
        menu_action_from_command(INTERFACE_COMMAND_FIRST + 2, &interfaces),
        Some(MenuAction::SelectInterface(Some(9)))
    );
    assert_eq!(
        menu_action_from_command(INTERFACE_COMMAND_FIRST + 3, &interfaces),
        None
    );
}

#[test]
fn maps_choose_font_command() {
    assert_eq!(
        menu_action_from_command(MENU_COMMAND_CHOOSE_FONT, &[]),
        Some(MenuAction::ChooseFont)
    );
}

#[test]
fn tracks_menu_when_child_foreground_activation_fails() {
    let owner = HWND(std::ptr::dangling_mut::<u8>().cast());
    let foreground = HWND(std::ptr::dangling_mut::<u16>().cast());
    let mut activated = None;
    let mut tracked = None;

    let command = track_menu_with_owner(
        owner,
        foreground,
        |hwnd| {
            activated = Some(hwnd);
            false
        },
        |hwnd| {
            tracked = Some(hwnd);
            7
        },
    );

    assert_eq!(activated, Some(foreground));
    assert_eq!(tracked, Some(owner));
    assert_eq!(command, 7);
}
