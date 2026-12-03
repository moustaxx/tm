use crate::display::SpeedUnit;
use crate::network::NetworkInterface;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HMENU, MENU_ITEM_FLAGS, MF_CHECKED,
    MF_POPUP, MF_SEPARATOR, MF_STRING, PostMessageW, SetForegroundWindow, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
};
use windows::core::{Error, PCWSTR, w};

const MENU_COMMAND_FIRST: u32 = 1000;
const MENU_COMMAND_EXIT: u32 = MENU_COMMAND_FIRST + 7;
const MENU_COMMAND_AUTOMATIC_POSITION: u32 = MENU_COMMAND_FIRST + 8;
const MENU_COMMAND_HIDE_WHEN_IDLE: u32 = MENU_COMMAND_FIRST + 9;
const MENU_COMMAND_CHOOSE_FONT: u32 = MENU_COMMAND_FIRST + 10;
const MENU_COMMAND_LOCK_OVERLAY_MOVEMENT: u32 = MENU_COMMAND_FIRST + 11;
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

struct MenuHandles {
    menu: HMENU,
    unit_menu: HMENU,
    poll_interval_menu: HMENU,
    interface_menu: HMENU,
    submenu_attached: bool,
    poll_interval_submenu_attached: bool,
    interface_submenu_attached: bool,
}

struct MenuOptions<'a> {
    owner: HWND,
    foreground: HWND,
    current: SpeedUnit,
    current_poll_interval_ms: u64,
    current_interface: Option<u32>,
    manual_overlay_position: bool,
    hide_when_idle: bool,
    overlay_movement_locked: bool,
    interfaces: &'a [NetworkInterface],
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

pub fn show_context_menu(
    owner: HWND,
    foreground: HWND,
    current: SpeedUnit,
    current_poll_interval_ms: u64,
    current_interface: Option<u32>,
    manual_overlay_position: bool,
    hide_when_idle: bool,
    overlay_movement_locked: bool,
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
    let mut menus = MenuHandles {
        menu,
        unit_menu,
        poll_interval_menu,
        interface_menu,
        submenu_attached: false,
        poll_interval_submenu_attached: false,
        interface_submenu_attached: false,
    };
    let selection = build_and_track_menu(
        &mut menus,
        MenuOptions {
            owner,
            foreground,
            current,
            current_poll_interval_ms,
            current_interface,
            manual_overlay_position,
            hide_when_idle,
            overlay_movement_locked,
            interfaces,
        },
    );
    if !menus.submenu_attached
        && let Err(error) = unsafe { DestroyMenu(menus.unit_menu) }
    {
        log_error("destroying speed unit submenu", &error);
    }
    if !menus.poll_interval_submenu_attached
        && let Err(error) = unsafe { DestroyMenu(menus.poll_interval_menu) }
    {
        log_error("destroying polling interval submenu", &error);
    }
    if !menus.interface_submenu_attached
        && let Err(error) = unsafe { DestroyMenu(menus.interface_menu) }
    {
        log_error("destroying network interface submenu", &error);
    }
    if let Err(error) = unsafe { DestroyMenu(menus.menu) } {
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
    menus: &mut MenuHandles,
    options: MenuOptions<'_>,
) -> Result<Option<MenuAction>, Error> {
    for (index, unit) in UNITS.iter().copied().enumerate() {
        let label = unit
            .label()
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let mut flags = MF_STRING;
        if unit == options.current {
            flags |= MF_CHECKED;
        }
        unsafe {
            AppendMenuW(
                menus.unit_menu,
                flags,
                (MENU_COMMAND_FIRST + index as u32) as usize,
                PCWSTR(label.as_ptr()),
            )?;
        }
    }

    unsafe {
        AppendMenuW(
            menus.menu,
            MF_POPUP | MF_STRING,
            menus.unit_menu.0 as usize,
            w!("Units"),
        )?;
    }
    menus.submenu_attached = true;
    for (index, interval_ms) in POLL_INTERVALS.iter().copied().enumerate() {
        let label = format_poll_interval_label(interval_ms);
        let mut flags = MF_STRING;
        if interval_ms == options.current_poll_interval_ms {
            flags |= MF_CHECKED;
        }
        unsafe {
            AppendMenuW(
                menus.poll_interval_menu,
                flags,
                (POLL_INTERVAL_COMMAND_FIRST + index as u32) as usize,
                PCWSTR(label.as_ptr()),
            )?;
        }
    }
    unsafe {
        AppendMenuW(
            menus.menu,
            MF_POPUP | MF_STRING,
            menus.poll_interval_menu.0 as usize,
            w!("Polling interval"),
        )?;
    }
    menus.poll_interval_submenu_attached = true;
    let automatic_flags = MF_STRING
        | if options.current_interface.is_none() {
            MF_CHECKED
        } else {
            MENU_ITEM_FLAGS(0)
        };
    unsafe {
        AppendMenuW(
            menus.interface_menu,
            automatic_flags,
            INTERFACE_COMMAND_FIRST as usize,
            w!("Automatic"),
        )?;
    }
    for (index, interface) in options.interfaces.iter().enumerate() {
        let label = format!("{} ({})", interface.name, interface.index)
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let flags = MF_STRING
            | if options.current_interface == Some(interface.index) {
                MF_CHECKED
            } else {
                MENU_ITEM_FLAGS(0)
            };
        unsafe {
            AppendMenuW(
                menus.interface_menu,
                flags,
                (INTERFACE_COMMAND_FIRST + index as u32 + 1) as usize,
                PCWSTR(label.as_ptr()),
            )?;
        }
    }
    unsafe {
        AppendMenuW(
            menus.menu,
            MF_POPUP | MF_STRING,
            menus.interface_menu.0 as usize,
            w!("Network interface"),
        )?;
    }
    menus.interface_submenu_attached = true;
    unsafe {
        AppendMenuW(
            menus.menu,
            MF_STRING,
            MENU_COMMAND_CHOOSE_FONT as usize,
            w!("Choose font..."),
        )?;
        AppendMenuW(menus.menu, MF_SEPARATOR, 0, w!(""))?;
        AppendMenuW(
            menus.menu,
            MF_STRING
                | if options.manual_overlay_position {
                    MENU_ITEM_FLAGS(0)
                } else {
                    MF_CHECKED
                },
            MENU_COMMAND_AUTOMATIC_POSITION as usize,
            w!("Automatic overlay position"),
        )?;
        AppendMenuW(
            menus.menu,
            MF_STRING
                | if options.hide_when_idle {
                    MF_CHECKED
                } else {
                    MENU_ITEM_FLAGS(0)
                },
            MENU_COMMAND_HIDE_WHEN_IDLE as usize,
            w!("Hide overlay when idle"),
        )?;
        AppendMenuW(
            menus.menu,
            MF_STRING
                | if options.overlay_movement_locked {
                    MF_CHECKED
                } else {
                    MENU_ITEM_FLAGS(0)
                },
            MENU_COMMAND_LOCK_OVERLAY_MOVEMENT as usize,
            w!("Lock overlay movement"),
        )?;
        AppendMenuW(menus.menu, MF_SEPARATOR, 0, w!(""))?;
        AppendMenuW(
            menus.menu,
            MF_STRING,
            MENU_COMMAND_EXIT as usize,
            w!("Exit"),
        )?;
    }

    let mut position = POINT::default();
    unsafe {
        GetCursorPos(&mut position)?;
    }
    let command = track_menu_with_owner(
        options.owner,
        options.foreground,
        |foreground| unsafe { SetForegroundWindow(foreground) }.as_bool(),
        |menu_owner| unsafe {
            TrackPopupMenu(
                menus.menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                position.x,
                position.y,
                Some(0),
                menu_owner,
                None,
            )
        },
    );
    if let Err(error) = unsafe { PostMessageW(Some(options.owner), WM_NULL, WPARAM(0), LPARAM(0)) }
    {
        log_error("closing overlay menu", &error);
    }
    Ok(menu_action_from_command(
        command.0 as u32,
        options.interfaces,
    ))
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
    } else if id == MENU_COMMAND_CHOOSE_FONT {
        Some(MenuAction::ChooseFont)
    } else if id == MENU_COMMAND_AUTOMATIC_POSITION {
        Some(MenuAction::ToggleAutomaticPosition)
    } else if id == MENU_COMMAND_HIDE_WHEN_IDLE {
        Some(MenuAction::ToggleHideWhenIdle)
    } else if id == MENU_COMMAND_LOCK_OVERLAY_MOVEMENT {
        Some(MenuAction::ToggleOverlayMovementLock)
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
