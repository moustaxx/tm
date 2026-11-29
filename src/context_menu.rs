use crate::display::SpeedUnit;
use crate::network::NetworkInterface;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, MENU_ITEM_FLAGS, MF_CHECKED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, PostMessageW, SetForegroundWindow, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, WM_NULL,
};
use windows::core::{Error, PCWSTR, w};

const MENU_COMMAND_FIRST: u32 = 1000;
const MENU_COMMAND_EXIT: u32 = MENU_COMMAND_FIRST + 7;
const POLL_INTERVAL_COMMAND_FIRST: u32 = 1100;
const INTERFACE_COMMAND_FIRST: u32 = 1200;
const UNITS: [SpeedUnit; 7] = [
    SpeedUnit::Auto,
    SpeedUnit::Kilobyte,
    SpeedUnit::Kilobit,
    SpeedUnit::Kibibyte,
    SpeedUnit::Kibibit,
    SpeedUnit::Megabyte,
    SpeedUnit::Mebibyte,
];
const POLL_INTERVALS: [u64; 4] = [500, 1000, 2000, 5000];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    SelectSpeedUnit(SpeedUnit),
    SelectPollInterval(u64),
    SelectInterface(Option<u32>),
    Exit,
}

pub fn show_context_menu(
    owner: HWND,
    foreground: HWND,
    current: SpeedUnit,
    current_poll_interval_ms: u64,
    current_interface: Option<u32>,
    interfaces: &[NetworkInterface],
) -> Option<MenuAction> {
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
    let poll_interval_menu = match unsafe { CreatePopupMenu() } {
        Ok(menu) => menu,
        Err(error) => {
            log_error("creating polling interval submenu", &error);
            if let Err(error) = unsafe { DestroyMenu(unit_menu) } {
                log_error("destroying speed unit submenu", &error);
            }
            if let Err(error) = unsafe { DestroyMenu(menu) } {
                log_error("destroying overlay menu", &error);
            }
            return None;
        }
    };
    let interface_menu = match unsafe { CreatePopupMenu() } {
        Ok(menu) => menu,
        Err(error) => {
            log_error("creating network interface submenu", &error);
            if let Err(error) = unsafe { DestroyMenu(poll_interval_menu) } {
                log_error("destroying polling interval submenu", &error);
            }
            if let Err(error) = unsafe { DestroyMenu(unit_menu) } {
                log_error("destroying speed unit submenu", &error);
            }
            if let Err(error) = unsafe { DestroyMenu(menu) } {
                log_error("destroying overlay menu", &error);
            }
            return None;
        }
    };

    let mut submenu_attached = false;
    let mut poll_interval_submenu_attached = false;
    let mut interface_submenu_attached = false;
    let selection = build_and_track_menu(
        menu,
        unit_menu,
        poll_interval_menu,
        interface_menu,
        owner,
        foreground,
        current,
        current_poll_interval_ms,
        current_interface,
        interfaces,
        &mut submenu_attached,
        &mut poll_interval_submenu_attached,
        &mut interface_submenu_attached,
    );
    if !submenu_attached {
        if let Err(error) = unsafe { DestroyMenu(unit_menu) } {
            log_error("destroying speed unit submenu", &error);
        }
    }
    if !poll_interval_submenu_attached {
        if let Err(error) = unsafe { DestroyMenu(poll_interval_menu) } {
            log_error("destroying polling interval submenu", &error);
        }
    }
    if !interface_submenu_attached {
        if let Err(error) = unsafe { DestroyMenu(interface_menu) } {
            log_error("destroying network interface submenu", &error);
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
    poll_interval_menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
    interface_menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
    owner: HWND,
    foreground: HWND,
    current: SpeedUnit,
    current_poll_interval_ms: u64,
    current_interface: Option<u32>,
    interfaces: &[NetworkInterface],
    submenu_attached: &mut bool,
    poll_interval_submenu_attached: &mut bool,
    interface_submenu_attached: &mut bool,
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
    for (index, interval_ms) in POLL_INTERVALS.iter().copied().enumerate() {
        let label = format_poll_interval_label(interval_ms);
        let mut flags = MF_STRING;
        if interval_ms == current_poll_interval_ms {
            flags |= MF_CHECKED;
        }
        unsafe {
            AppendMenuW(
                poll_interval_menu,
                flags,
                (POLL_INTERVAL_COMMAND_FIRST + index as u32) as usize,
                PCWSTR(label.as_ptr()),
            )?;
        }
    }
    unsafe {
        AppendMenuW(
            menu,
            MF_POPUP | MF_STRING,
            poll_interval_menu.0 as usize,
            w!("Polling interval"),
        )?;
    }
    *poll_interval_submenu_attached = true;
    let automatic_flags = MF_STRING
        | if current_interface.is_none() {
            MF_CHECKED
        } else {
            MENU_ITEM_FLAGS(0)
        };
    unsafe {
        AppendMenuW(
            interface_menu,
            automatic_flags,
            INTERFACE_COMMAND_FIRST as usize,
            w!("Automatic"),
        )?;
    }
    for (index, interface) in interfaces.iter().enumerate() {
        let label = format!("{} ({})", interface.name, interface.index)
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let flags = MF_STRING
            | if current_interface == Some(interface.index) {
                MF_CHECKED
            } else {
                MENU_ITEM_FLAGS(0)
            };
        unsafe {
            AppendMenuW(
                interface_menu,
                flags,
                (INTERFACE_COMMAND_FIRST + index as u32 + 1) as usize,
                PCWSTR(label.as_ptr()),
            )?;
        }
    }
    unsafe {
        AppendMenuW(
            menu,
            MF_POPUP | MF_STRING,
            interface_menu.0 as usize,
            w!("Network interface"),
        )?;
    }
    *interface_submenu_attached = true;
    unsafe {
        AppendMenuW(menu, MF_SEPARATOR, 0, w!(""))?;
        AppendMenuW(menu, MF_STRING, MENU_COMMAND_EXIT as usize, w!("Exit"))?;
    }

    let mut position = POINT::default();
    unsafe {
        GetCursorPos(&mut position)?;
    }
    let command = track_menu_with_owner(
        owner,
        foreground,
        |foreground| unsafe { SetForegroundWindow(foreground) }.as_bool(),
        |menu_owner| unsafe {
            TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                position.x,
                position.y,
                Some(0),
                menu_owner,
                None,
            )
        },
    );
    if let Err(error) = unsafe { PostMessageW(Some(owner), WM_NULL, WPARAM(0), LPARAM(0)) } {
        log_error("closing overlay menu", &error);
    }
    Ok(menu_action_from_command(command.0 as u32, interfaces))
}

fn track_menu_with_owner<T>(
    owner: HWND,
    foreground: HWND,
    set_foreground: impl FnOnce(HWND) -> bool,
    track_menu: impl FnOnce(HWND) -> T,
) -> T {
    if !set_foreground(foreground) {
        log_error("activating taskbar for overlay menu", &Error::from_thread());
    }
    track_menu(owner)
}

fn menu_action_from_command(id: u32, interfaces: &[NetworkInterface]) -> Option<MenuAction> {
    if id == MENU_COMMAND_EXIT {
        Some(MenuAction::Exit)
    } else if let Some(index) = id
        .checked_sub(POLL_INTERVAL_COMMAND_FIRST)
        .and_then(|index| POLL_INTERVALS.get(index as usize).copied())
    {
        Some(MenuAction::SelectPollInterval(index))
    } else if id == INTERFACE_COMMAND_FIRST {
        Some(MenuAction::SelectInterface(None))
    } else if let Some(interface) = id
        .checked_sub(INTERFACE_COMMAND_FIRST + 1)
        .and_then(|index| interfaces.get(index as usize))
    {
        Some(MenuAction::SelectInterface(Some(interface.index)))
    } else {
        id.checked_sub(MENU_COMMAND_FIRST)
            .and_then(|index| UNITS.get(index as usize).copied())
            .map(MenuAction::SelectSpeedUnit)
    }
}

fn format_poll_interval_label(interval_ms: u64) -> Vec<u16> {
    let label = if interval_ms < 1000 {
        format!("{interval_ms} ms")
    } else {
        format!("{} s", interval_ms / 1000)
    };
    label.encode_utf16().chain(Some(0)).collect()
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
#[path = "context_menu_tests.rs"]
mod tests;
