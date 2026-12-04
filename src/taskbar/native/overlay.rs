use super::*;
use crate::context_menu::{self, MenuAction};
use crate::display::SpeedUnit;
use crate::network::NetworkInterface;
use crate::settings::OverlayFont;
use std::ffi::c_void;
use windows::Win32::Foundation::HWND;

pub struct OverlayWindow {
    hwnd: isize,
    taskbar_hwnd: isize,
    taskbar_child: bool,
    window_title: Option<Vec<u16>>,
    manual_position: Option<u16>,
    manual_width: i32,
    hide_when_idle: bool,
    overlay_movement_locked: bool,
    traffic_active: bool,
}

impl OverlayWindow {
    pub fn create(
        manual_position: Option<u16>,
        overlay_movement_locked: bool,
        font: &OverlayFont,
    ) -> Result<Self, TaskbarError> {
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        OVERLAY_MANUAL_POSITION.with(|manual| manual.set(manual_position.is_some()));
        OVERLAY_DRAG_ENABLED
            .with(|enabled| enabled.set(manual_position.is_some() && !overlay_movement_locked));
        OVERLAY_FONT.with(|current| *current.borrow_mut() = font.clone());
        let taskbar_hwnd = find_taskbar_hwnd()?;
        let (hwnd, taskbar_child) = create_overlay_window(taskbar_hwnd)?;
        let mut window = Self {
            hwnd,
            taskbar_hwnd,
            taskbar_child,
            window_title: None,
            manual_position,
            manual_width: overlay_size(96).width,
            hide_when_idle: false,
            overlay_movement_locked,
            traffic_active: false,
        };
        window.sync_taskbar()?;
        Ok(window)
    }

    pub fn set_rates(&mut self, download: &str, upload: &str) {
        let (download, upload) = format_overlay_rates(download, upload);
        let title = wide(&format!("{download}\n{upload}"));
        let title_changed = self.window_title.as_ref() != Some(&title);
        let overlay_visible = unsafe { IsWindowVisible(self.hwnd) } != 0;

        if !overlay_visible {
            self.window_title = Some(title);
            return;
        }

        if !overlay_needs_render(overlay_visible, title_changed) {
            return;
        }

        unsafe {
            SetWindowTextW(self.hwnd, title.as_ptr());
        }
        self.window_title = Some(title);
        if self.manual_position.is_some()
            && let Some(title) = self.window_title.clone()
        {
            self.update_manual_width(&title);
        }
        unsafe { InvalidateRect(self.hwnd, std::ptr::null(), 1) };
    }

    pub fn show_context_menu(
        &self,
        current: SpeedUnit,
        current_poll_interval_ms: u64,
        current_interface: Option<u32>,
        hide_when_idle: bool,
        interfaces: &[NetworkInterface],
    ) -> Option<MenuAction> {
        context_menu::show_context_menu(context_menu::MenuOptions {
            owner: HWND(self.hwnd as *mut c_void),
            foreground: HWND(self.taskbar_hwnd as *mut c_void),
            current,
            current_poll_interval_ms,
            current_interface,
            manual_overlay_position: self.manual_position.is_some(),
            hide_when_idle,
            overlay_movement_locked: self.overlay_movement_locked,
            interfaces,
        })
    }

    pub fn choose_font(
        &self,
        current_font: &OverlayFont,
    ) -> Result<Option<OverlayFont>, TaskbarError> {
        let mut taskbar_rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if unsafe { GetWindowRect(self.taskbar_hwnd, &mut taskbar_rect) } == 0 {
            return Err(TaskbarError::WindowsApi {
                function: "GetWindowRect",
                code: std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32,
            });
        }
        let dpi = unsafe { GetDpiForWindow(self.taskbar_hwnd) }.max(96);
        let max_size = max_font_size_points(taskbar_rect.bottom - taskbar_rect.top, dpi);
        let mut log_font = LogFontW {
            height: overlay_font_height(current_font.point_size_tenths, dpi),
            width: 0,
            escapement: 0,
            orientation: 0,
            weight: current_font.weight,
            italic: u8::from(current_font.italic),
            underline: 0,
            strike_out: 0,
            char_set: 1,
            out_precision: 0,
            clip_precision: 0,
            quality: 4,
            pitch_and_family: 0,
            face_name: [0; 32],
        };
        let face_name_capacity = log_font.face_name.len() - 1;
        for (destination, source) in log_font
            .face_name
            .iter_mut()
            .take(face_name_capacity)
            .zip(current_font.family.encode_utf16())
        {
            *destination = source;
        }

        let mut dialog = ChooseFontW {
            size: std::mem::size_of::<ChooseFontW>() as u32,
            owner: self.hwnd,
            dc: 0,
            log_font: &mut log_font,
            point_size: current_font.point_size_tenths.clamp(40, max_size * 10),
            flags: CF_SCREENFONTS | CF_INITTOLOGFONTSTRUCT | CF_LIMITSIZE | CF_NOVERTFONTS,
            color: 0,
            custom_data: 0,
            hook: std::ptr::null(),
            template_name: std::ptr::null(),
            instance: 0,
            style: std::ptr::null_mut(),
            font_type: 0,
            size_min: 4,
            size_max: max_size,
        };
        if unsafe { ChooseFontW(&mut dialog) } == 0 {
            let code = unsafe { CommDlgExtendedError() };
            if code == 0 {
                return Ok(None);
            }
            return Err(TaskbarError::WindowsApi {
                function: "ChooseFontW",
                code,
            });
        }

        let length = log_font
            .face_name
            .iter()
            .position(|character| *character == 0)
            .unwrap_or(log_font.face_name.len());
        let family = String::from_utf16_lossy(&log_font.face_name[..length]);
        if family.is_empty() {
            return Err(TaskbarError::InvalidFontSelection);
        }
        Ok(Some(OverlayFont {
            family,
            point_size_tenths: dialog.point_size.clamp(40, max_size * 10),
            weight: log_font.weight.clamp(0, 1000),
            italic: log_font.italic != 0,
        }))
    }

    pub fn set_font(&mut self, font: &OverlayFont) -> Result<(), TaskbarError> {
        OVERLAY_FONT.with(|current| *current.borrow_mut() = font.clone());
        if self.manual_position.is_some()
            && let Some(title) = self.window_title.clone()
        {
            self.update_manual_width(&title);
        }
        unsafe { InvalidateRect(self.hwnd, std::ptr::null(), 1) };
        self.sync_taskbar()
    }

    pub fn set_hide_when_idle(&mut self, hide_when_idle: bool) {
        self.hide_when_idle = hide_when_idle;
    }

    pub fn set_traffic_active(&mut self, traffic_active: bool) {
        self.traffic_active = traffic_active;
    }

    pub fn set_manual_position_from_window(&mut self) -> Result<u16, TaskbarError> {
        let mode_changed = self.manual_position.is_none();
        let mut taskbar_rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut overlay_rect = taskbar_rect;
        if unsafe { GetWindowRect(self.taskbar_hwnd, &mut taskbar_rect) } == 0 {
            return Err(TaskbarError::WindowsApi {
                function: "GetWindowRect",
                code: std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32,
            });
        }
        if unsafe { GetWindowRect(self.hwnd, &mut overlay_rect) } == 0 {
            return Err(TaskbarError::WindowsApi {
                function: "GetWindowRect",
                code: std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32,
            });
        }
        let position = position_ratio_from_offset(
            taskbar_rect.right - taskbar_rect.left,
            overlay_rect.left - taskbar_rect.left,
        );
        self.manual_position = Some(position);
        OVERLAY_MANUAL_POSITION.with(|manual| manual.set(true));
        OVERLAY_DRAG_ENABLED.with(|enabled| enabled.set(!self.overlay_movement_locked));
        if mode_changed {
            if let Some(title) = self.window_title.clone() {
                self.update_manual_width(&title);
            }
            unsafe { InvalidateRect(self.hwnd, std::ptr::null(), 1) };
        }
        Ok(position)
    }

    pub fn saved_manual_position(&self) -> Option<u16> {
        self.manual_position
    }

    fn update_manual_width(&mut self, title: &[u16]) {
        let Some(width) = measure_overlay_text_width(self.hwnd, title) else {
            return;
        };
        let mut taskbar_rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut overlay_rect = taskbar_rect;
        if unsafe { GetWindowRect(self.taskbar_hwnd, &mut taskbar_rect) } == 0 {
            log_last_win32_error("GetWindowRect");
            return;
        }
        if unsafe { GetWindowRect(self.hwnd, &mut overlay_rect) } == 0 {
            log_last_win32_error("GetWindowRect");
            return;
        }

        self.manual_width = width
            .min(taskbar_rect.right - taskbar_rect.left)
            .min((taskbar_rect.right - overlay_rect.left).max(1))
            .max(1);
        if overlay_rect.right - overlay_rect.left == self.manual_width {
            return;
        }
        let mut position = WinPoint {
            x: overlay_rect.left,
            y: overlay_rect.top,
        };
        if self.taskbar_child && unsafe { ScreenToClient(self.taskbar_hwnd, &mut position) } == 0 {
            log_last_win32_error("ScreenToClient");
            return;
        }
        if unsafe {
            SetWindowPos(
                self.hwnd,
                0,
                position.x,
                position.y,
                self.manual_width,
                overlay_rect.bottom - overlay_rect.top,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
            )
        } == 0
        {
            log_last_win32_error("SetWindowPos");
        }
    }

    pub fn use_automatic_position(&mut self) {
        self.manual_position = None;
        OVERLAY_MANUAL_POSITION.with(|manual| manual.set(false));
        OVERLAY_DRAG_ENABLED.with(|enabled| enabled.set(false));
        unsafe { InvalidateRect(self.hwnd, std::ptr::null(), 1) };
    }

    pub fn set_overlay_movement_locked(&mut self, locked: bool) {
        self.overlay_movement_locked = locked;
        OVERLAY_DRAG_ENABLED.with(|enabled| {
            enabled.set(self.manual_position.is_some() && !self.overlay_movement_locked)
        });
    }

    pub fn sync_taskbar(&mut self) -> Result<(), TaskbarError> {
        if unsafe { IsWindow(self.taskbar_hwnd) } == 0 {
            let taskbar_hwnd = match find_taskbar_hwnd() {
                Ok(hwnd) => hwnd,
                Err(error) => {
                    if unsafe { IsWindow(self.hwnd) } != 0 {
                        unsafe { ShowWindow(self.hwnd, SW_HIDE) };
                    }
                    return Err(error);
                }
            };
            if self.taskbar_child
                && unsafe { IsWindow(self.hwnd) } != 0
                && let Err(code) = set_window_parent(self.hwnd, taskbar_hwnd)
            {
                return Err(TaskbarError::WindowsApi {
                    function: "SetParent",
                    code,
                });
            }
            self.taskbar_hwnd = taskbar_hwnd;
        }
        if unsafe { IsWindow(self.hwnd) } == 0 {
            let (hwnd, taskbar_child) = create_overlay_window(self.taskbar_hwnd)?;
            self.hwnd = hwnd;
            self.taskbar_child = taskbar_child;
        }

        let mut taskbar_rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if unsafe { GetWindowRect(self.taskbar_hwnd, &mut taskbar_rect) } == 0 {
            return Err(TaskbarError::WindowsApi {
                function: "GetWindowRect",
                code: std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32,
            });
        }

        let mut appbar = AppBarData {
            size: std::mem::size_of::<AppBarData>() as u32,
            hwnd: 0,
            callback_message: 0,
            edge: 0,
            rect: WinRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            lparam: 0,
        };
        let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut appbar) };
        let auto_hidden = (state & ABS_AUTOHIDE) != 0;
        let visible = unsafe { IsWindowVisible(self.taskbar_hwnd) } != 0;
        let taskbar_height = taskbar_rect.bottom - taskbar_rect.top;
        let taskbar_should_show = should_show_overlay(visible, taskbar_height, auto_hidden);
        let should_show = should_show_overlay_for_traffic(
            taskbar_should_show,
            self.hide_when_idle,
            self.traffic_active,
        );
        let overlay_visible = unsafe { IsWindowVisible(self.hwnd) } != 0;

        if !taskbar_geometry_sync_needed(should_show, overlay_visible) {
            return Ok(());
        }

        if !should_show {
            unsafe { ShowWindow(self.hwnd, SW_HIDE) };
            return Ok(());
        }

        let tray_name = wide("TrayNotifyWnd");
        let tray_hwnd =
            unsafe { FindWindowExW(self.taskbar_hwnd, 0, tray_name.as_ptr(), std::ptr::null()) };
        let mut notification_rect = taskbar_rect;
        if tray_hwnd != 0 {
            unsafe { GetWindowRect(tray_hwnd, &mut notification_rect) };
        }

        let dpi = unsafe { GetDpiForWindow(self.taskbar_hwnd) }.max(96);
        let geometry = TaskbarGeometry {
            taskbar: Rect {
                left: taskbar_rect.left,
                top: taskbar_rect.top,
                right: taskbar_rect.right,
                bottom: taskbar_rect.bottom,
            },
            notification_area: Rect {
                left: notification_rect.left,
                top: notification_rect.top,
                right: notification_rect.right,
                bottom: notification_rect.bottom,
            },
            dpi,
        };
        let point_size_tenths = OVERLAY_FONT.with(|font| font.borrow().point_size_tenths);
        let mut size = overlay_size_for_font(point_size_tenths);
        if self.manual_position.is_some() {
            size.width = self.manual_width;
        }
        let overlay = self.manual_position.map_or_else(
            || calculate_overlay_rect(&geometry, size),
            |ratio| calculate_manual_overlay_rect(&geometry, size, ratio),
        );

        let insert_after = if self.taskbar_child {
            HWND_TOP
        } else {
            HWND_TOPMOST
        };

        let mut current_rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if unsafe { GetWindowRect(self.hwnd, &mut current_rect) } == 0 {
            return Err(TaskbarError::WindowsApi {
                function: "GetWindowRect",
                code: std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32,
            });
        }

        if current_rect.left != overlay.left
            || current_rect.top != overlay.top
            || current_rect.right != overlay.right
            || current_rect.bottom != overlay.bottom
        {
            let mut position = WinPoint {
                x: overlay.left,
                y: overlay.top,
            };
            if self.taskbar_child
                && unsafe { ScreenToClient(self.taskbar_hwnd, &mut position) } == 0
            {
                return Err(TaskbarError::WindowsApi {
                    function: "ScreenToClient",
                    code: std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32,
                });
            }
            if self.taskbar_child && auto_hidden {
                let mut client_rect = WinRect {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                if unsafe { GetClientRect(self.taskbar_hwnd, &mut client_rect) } == 0 {
                    return Err(TaskbarError::WindowsApi {
                        function: "GetClientRect",
                        code: std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32,
                    });
                }
                position.y = centered_overlay_y(
                    client_rect.bottom - client_rect.top,
                    overlay.bottom - overlay.top,
                );
            }
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    insert_after,
                    position.x,
                    position.y,
                    overlay.right - overlay.left,
                    overlay.bottom - overlay.top,
                    SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                );
            }
        }

        let is_visible = unsafe { IsWindowVisible(self.hwnd) } != 0;
        if should_show != is_visible {
            unsafe {
                ShowWindow(
                    self.hwnd,
                    if should_show {
                        SW_SHOWNOACTIVATE
                    } else {
                        SW_HIDE
                    },
                );
            }

            if should_show && let Some(title) = self.window_title.clone() {
                if self.manual_position.is_some() {
                    self.update_manual_width(&title);
                }
                unsafe {
                    SetWindowTextW(self.hwnd, title.as_ptr());
                    InvalidateRect(self.hwnd, std::ptr::null(), 1);
                }
            }
        }

        Ok(())
    }
}
