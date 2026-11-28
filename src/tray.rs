use crate::display::SpeedUnit;
use std::mem::size_of;
use windows::core::{w, Error, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetCursorPos, LoadIconW, PostMessageW, RegisterClassW, SetForegroundWindow, TrackPopupMenu,
    IDI_APPLICATION, MF_CHECKED, MF_SEPARATOR, MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW,
};

const WM_APP: u32 = 0x8000;
const WM_TRAY_CALLBACK: u32 = WM_APP + 2;
pub const WM_TRAY_CONTEXT_MENU: u32 = WM_APP + 1;
const TRAY_ICON_ID: u32 = 1;
const MENU_COMMAND_FIRST: u32 = 1000;
const MENU_COMMAND_EXIT: u32 = MENU_COMMAND_FIRST + UNITS.len() as u32;
const UNITS: [SpeedUnit; 7] = [
    SpeedUnit::Auto,
    SpeedUnit::Kilobyte,
    SpeedUnit::Kilobit,
    SpeedUnit::Kibibyte,
    SpeedUnit::Kibibit,
    SpeedUnit::Megabyte,
    SpeedUnit::Mebibyte,
];

pub type TrayError = Error;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrayAction {
    SelectSpeedUnit(SpeedUnit),
    Exit,
}

pub struct TrayIcon {
    window: HWND,
    notification: NOTIFYICONDATAW,
}

impl TrayIcon {
    pub fn create() -> Result<Self, TrayError> {
        let instance = unsafe { GetModuleHandleW(None)? };
        let icon = unsafe { LoadIconW(None, IDI_APPLICATION)? };
        let class_name = w!("tm-speed-unit-tray-window");
        let window_class = WNDCLASSW {
            hInstance: instance.into(),
            lpfnWndProc: Some(tray_window_proc),
            lpszClassName: class_name,
            ..Default::default()
        };
        if unsafe { RegisterClassW(&window_class) } == 0 {
            return Err(Error::from_thread());
        }

        let window = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class_name,
                w!(""),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            )?
        };

        let mut notification = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: TRAY_ICON_ID,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAY_CALLBACK,
            hIcon: icon,
            ..Default::default()
        };
        notification.szTip[..3].copy_from_slice(&[b't' as u16, b'm' as u16, 0]);

        if !unsafe { Shell_NotifyIconW(NIM_ADD, &notification) }.as_bool() {
            let error = Error::from_thread();
            if let Err(cleanup_error) = unsafe { DestroyWindow(window) } {
                log_error(
                    "destroying tray window after icon creation failed",
                    &cleanup_error,
                );
            }
            return Err(error);
        }

        Ok(Self {
            window,
            notification,
        })
    }

    pub fn show_context_menu(&self, current: SpeedUnit) -> Option<TrayAction> {
        let menu = match unsafe { CreatePopupMenu() } {
            Ok(menu) => menu,
            Err(error) => {
                log_error("creating tray menu", &error);
                return None;
            }
        };

        let selection = self.track_context_menu(menu, current);
        if let Err(error) = unsafe { DestroyMenu(menu) } {
            log_error("destroying tray menu", &error);
        }
        match selection {
            Ok(unit) => unit,
            Err(error) => {
                log_error("showing tray menu", &error);
                None
            }
        }
    }

    fn track_context_menu(
        &self,
        menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
        current: SpeedUnit,
    ) -> Result<Option<TrayAction>, Error> {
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
                    menu,
                    flags,
                    (MENU_COMMAND_FIRST + index as u32) as usize,
                    PCWSTR(label.as_ptr()),
                )?;
            }
        }
        unsafe {
            AppendMenuW(menu, MF_SEPARATOR, 0, w!(""))?;
            AppendMenuW(menu, MF_STRING, MENU_COMMAND_EXIT as usize, w!("Exit"))?;
        }

        let mut position = POINT::default();
        unsafe {
            GetCursorPos(&mut position)?;
            if !SetForegroundWindow(self.window).as_bool() {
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
                self.window,
                None,
            )
        };
        if let Err(error) = unsafe { PostMessageW(Some(self.window), 0, WPARAM(0), LPARAM(0)) } {
            log_error("closing tray menu", &error);
        }
        Ok(tray_action_from_menu_command(command.0 as u32))
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        if !unsafe { Shell_NotifyIconW(NIM_DELETE, &self.notification) }.as_bool() {
            let error = Error::from_thread();
            log_error("removing tray icon", &error);
        }
        if let Err(error) = unsafe { DestroyWindow(self.window) } {
            log_error("destroying tray window", &error);
        }
    }
}

pub fn unit_from_menu_command(id: u32) -> Option<SpeedUnit> {
    id.checked_sub(MENU_COMMAND_FIRST)
        .and_then(|index| UNITS.get(index as usize).copied())
}

fn tray_action_from_menu_command(id: u32) -> Option<TrayAction> {
    if id == MENU_COMMAND_EXIT {
        Some(TrayAction::Exit)
    } else {
        unit_from_menu_command(id).map(TrayAction::SelectSpeedUnit)
    }
}

unsafe extern "system" fn tray_window_proc(
    window: HWND,
    message: u32,
    _wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_TRAY_CALLBACK && lparam.0 as u32 == 0x0205 {
        if let Err(error) =
            unsafe { PostMessageW(Some(window), WM_TRAY_CONTEXT_MENU, WPARAM(0), LPARAM(0)) }
        {
            log_error("posting tray menu message", &error);
        }
        return LRESULT(0);
    }

    unsafe { DefWindowProcW(window, message, _wparam, lparam) }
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
    fn maps_menu_commands_to_speed_units() {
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
            assert_eq!(unit_from_menu_command(1000 + index as u32), Some(unit));
        }
        assert_eq!(unit_from_menu_command(999), None);
        assert_eq!(unit_from_menu_command(1007), None);
    }

    #[test]
    fn maps_exit_menu_command_to_exit_action() {
        assert_eq!(tray_action_from_menu_command(1007), Some(TrayAction::Exit));
        assert_eq!(tray_action_from_menu_command(1008), None);
    }
}
