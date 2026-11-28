use super::*;
use crate::display::SpeedUnit;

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
            menu_action_from_command(1000 + index as u32),
            Some(MenuAction::SelectSpeedUnit(unit))
        );
    }
    assert_eq!(menu_action_from_command(1007), Some(MenuAction::Exit));
    assert_eq!(menu_action_from_command(1008), None);
}
