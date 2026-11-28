use crate::display::SpeedUnit;
use windows::core::{w, Error, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SetForegroundWindow,
    TrackPopupMenu, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WM_NULL,
};

const MENU_COMMAND_FIRST: u32 = 1000;
const MENU_COMMAND_EXIT: u32 = MENU_COMMAND_FIRST + 7;
const UNITS: [SpeedUnit; 7] = [
    SpeedUnit::Auto,
    SpeedUnit::Kilobyte,
    SpeedUnit::Kilobit,
    SpeedUnit::Kibibyte,
    SpeedUnit::Kibibit,
    SpeedUnit::Megabyte,
    SpeedUnit::Mebibyte,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    SelectSpeedUnit(SpeedUnit),
    Exit,
}

pub fn show_context_menu(owner: HWND, current: SpeedUnit) -> Option<MenuAction> {
    let menu = match unsafe { CreatePopupMenu() } {
        Ok(menu) => menu,
        Err(error) => {
            log_error("creating overlay menu", &error);
            return None;
        }
    };
    let unit_menu = match unsafe { CreatePopupMenu() } {
        Ok(menu) => menu,
        Err(error) => {
            log_error("creating speed unit submenu", &error);
            if let Err(error) = unsafe { DestroyMenu(menu) } {
                log_error("destroying overlay menu", &error);
            }
            return None;
        }
    };

    let mut submenu_attached = false;
    let selection = build_and_track_menu(menu, unit_menu, owner, current, &mut submenu_attached);
    if !submenu_attached {
        if let Err(error) = unsafe { DestroyMenu(unit_menu) } {
            log_error("destroying speed unit submenu", &error);
        }
    }
    if let Err(error) = unsafe { DestroyMenu(menu) } {
        log_error("destroying overlay menu", &error);
    }

    match selection {
        Ok(action) => action,
        Err(error) => {
            log_error("showing overlay menu", &error);
            None
        }
    }
}

fn build_and_track_menu(
    menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
    unit_menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
    owner: HWND,
    current: SpeedUnit,
    submenu_attached: &mut bool,
) -> Result<Option<MenuAction>, Error> {
    for (index, unit) in UNITS.iter().copied().enumerate() {
        let label = unit
            .label()
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let mut flags = MF_STRING;
        if unit == current {
            flags |= MF_CHECKED;
        }
        unsafe {
            AppendMenuW(
                unit_menu,
                flags,
                (MENU_COMMAND_FIRST + index as u32) as usize,
                PCWSTR(label.as_ptr()),
            )?;
        }
    }

    unsafe {
        AppendMenuW(
            menu,
            MF_POPUP | MF_STRING,
            unit_menu.0 as usize,
            w!("Units"),
        )?;
    }
    *submenu_attached = true;
    unsafe {
        AppendMenuW(menu, MF_SEPARATOR, 0, w!(""))?;
        AppendMenuW(menu, MF_STRING, MENU_COMMAND_EXIT as usize, w!("Exit"))?;
    }

    let mut position = POINT::default();
    unsafe {
        GetCursorPos(&mut position)?;
        if !SetForegroundWindow(owner).as_bool() {
            return Err(Error::from_thread());
        }
    }
    let command = unsafe {
        TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            position.x,
            position.y,
            Some(0),
            owner,
            None,
        )
    };
    if let Err(error) = unsafe { PostMessageW(Some(owner), WM_NULL, WPARAM(0), LPARAM(0)) } {
        log_error("closing overlay menu", &error);
    }
    Ok(menu_action_from_command(command.0 as u32))
}

fn menu_action_from_command(id: u32) -> Option<MenuAction> {
    if id == MENU_COMMAND_EXIT {
        Some(MenuAction::Exit)
    } else {
        id.checked_sub(MENU_COMMAND_FIRST)
            .and_then(|index| UNITS.get(index as usize).copied())
            .map(MenuAction::SelectSpeedUnit)
    }
}

fn log_error(action: &str, error: &Error) {
    let message = format!("tm: {action} failed: {error:?}");
    let wide = message.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    unsafe { OutputDebugStringW(wide.as_ptr()) };
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OutputDebugStringW(text: *const u16);
}

#[cfg(test)]
mod tests {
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
}
