use crate::context_menu::{self, MenuAction};
use crate::display::SpeedUnit;
use crate::network::NetworkInterface;
use std::ffi::c_void;
use windows::Win32::Foundation::HWND;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskbarGeometry {
    pub taskbar: Rect,
    pub notification_area: Rect,
    pub dpi: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskbarError {
    TaskbarNotFound,
    WindowsApi { function: &'static str, code: u32 },
}

#[derive(Clone, Copy)]
#[repr(C)]
struct WinRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct PaintStruct {
    hdc: isize,
    erase: i32,
    rc_paint: WinRect,
    restore: i32,
    inc_update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct BitmapInfoHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_pels_per_meter: i32,
    y_pels_per_meter: i32,
    colors_used: u32,
    colors_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    header: BitmapInfoHeader,
    colors: [u32; 1],
}

#[repr(C)]
struct WinPoint {
    x: i32,
    y: i32,
}

#[repr(C)]
struct WinSize {
    width: i32,
    height: i32,
}

#[repr(C)]
struct BlendFunction {
    operation: u8,
    flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[repr(C)]
struct WndClassExW {
    size: u32,
    style: u32,
    wnd_proc: Option<unsafe extern "system" fn(isize, u32, usize, isize) -> isize>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: isize,
    icon: isize,
    cursor: isize,
    background: isize,
    menu_name: *const u16,
    class_name: *const u16,
    icon_small: isize,
}

#[repr(C)]
struct AppBarData {
    size: u32,
    hwnd: isize,
    callback_message: u32,
    edge: u32,
    rect: WinRect,
    lparam: isize,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> isize;
    fn FindWindowExW(
        parent: isize,
        after: isize,
        class_name: *const u16,
        window_name: *const u16,
    ) -> isize;
    fn PostMessageW(hwnd: isize, message: u32, wparam: usize, lparam: isize) -> i32;
    fn GetWindowRect(hwnd: isize, rect: *mut WinRect) -> i32;
    fn GetWindowLongW(hwnd: isize, index: i32) -> i32;
    fn SetWindowLongW(hwnd: isize, index: i32, value: i32) -> i32;
    fn SetParent(hwnd: isize, parent: isize) -> isize;
    fn ScreenToClient(hwnd: isize, point: *mut WinPoint) -> i32;
    fn GetDpiForWindow(hwnd: isize) -> u32;
    fn IsWindow(hwnd: isize) -> i32;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn RegisterClassExW(class: *const WndClassExW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: isize,
        menu: isize,
        instance: isize,
        param: *const c_void,
    ) -> isize;
    fn SetWindowTextW(hwnd: isize, text: *const u16) -> i32;
    fn InvalidateRect(hwnd: isize, rect: *const WinRect, erase: i32) -> i32;
    fn GetClientRect(hwnd: isize, rect: *mut WinRect) -> i32;
    fn BeginPaint(hwnd: isize, paint: *mut PaintStruct) -> isize;
    fn EndPaint(hwnd: isize, paint: *const PaintStruct) -> i32;
    fn DeleteObject(object: isize) -> i32;
    fn SetBkMode(hdc: isize, mode: i32) -> i32;
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn DrawTextW(hdc: isize, text: *const u16, length: i32, rect: *mut WinRect, format: u32)
    -> i32;
    fn GetWindowTextLengthW(hwnd: isize) -> i32;
    fn GetWindowTextW(hwnd: isize, text: *mut u16, max_count: i32) -> i32;
    fn DefWindowProcW(hwnd: isize, message: u32, wparam: usize, lparam: isize) -> isize;
    fn ShowWindow(hwnd: isize, command: i32) -> i32;
    fn SetWindowPos(
        hwnd: isize,
        insert_after: isize,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    fn UpdateLayeredWindow(
        hwnd: isize,
        destination_dc: isize,
        destination: *const WinPoint,
        size: *const WinSize,
        source_dc: isize,
        source: *const WinPoint,
        color_key: u32,
        blend: *const BlendFunction,
        flags: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OutputDebugStringW(text: *const u16);
    fn GetLastError() -> u32;
    fn SetLastError(error: u32);
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face_name: *const u16,
    ) -> isize;
    fn SelectObject(hdc: isize, object: isize) -> isize;
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn DeleteDC(hdc: isize) -> i32;
    fn CreateDIBSection(
        hdc: isize,
        info: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut c_void,
        section: isize,
        offset: u32,
    ) -> isize;
    fn GdiFlush() -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHAppBarMessage(message: u32, data: *mut AppBarData) -> isize;
}

const WM_PAINT: u32 = 15;
const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_OVERLAY_CONTEXT_MENU: u32 = 0x8001;
const DIB_RGB_COLORS: u32 = 0;
const BI_RGB: u32 = 0;
const ULW_ALPHA: u32 = 0x2;
const AC_SRC_OVER: u8 = 0;
const AC_SRC_ALPHA: u8 = 1;
// Keep transparent gaps in the overlay's hit-test region.
const MIN_HIT_TEST_ALPHA: u8 = 1;
const NOTIFICATION_AREA_GAP: i32 = 8;
const DT_SINGLELINE: u32 = 0x20;
const DT_VCENTER: u32 = 0x4;
const DT_RIGHT: u32 = 0x2;
const TRANSPARENT: i32 = 1;
const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const SWP_NOACTIVATE: u32 = 0x10;
const SWP_NOOWNERZORDER: u32 = 0x200;
const WS_POPUP: u32 = 0x80000000;
const WS_CHILD: u32 = 0x40000000;
const WS_EX_TOOLWINDOW: u32 = 0x00000080;
const WS_EX_NOACTIVATE: u32 = 0x08000000;
const WS_EX_LAYERED: u32 = 0x00080000;
const HWND_TOP: isize = 0;
const HWND_TOPMOST: isize = -1;
const GWL_STYLE: i32 = -16;
const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
const ABM_GETSTATE: u32 = 4;
const ABS_AUTOHIDE: isize = 1;

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn calculate_overlay_rect(geometry: &TaskbarGeometry, size: Size) -> Rect {
    let scale = geometry.dpi as f64 / 96.0;
    let mut width = ((size.width as f64 * scale).round() as i32).max(1);
    let mut height = ((size.height as f64 * scale).round() as i32).max(1);

    width = width.min(geometry.taskbar.right - geometry.taskbar.left);
    height = height.min(geometry.taskbar.bottom - geometry.taskbar.top);

    let gap = ((NOTIFICATION_AREA_GAP as f64 * scale).round() as i32).max(1);
    let right = (geometry.notification_area.left - gap).min(geometry.taskbar.right);
    let left = (right - width).max(geometry.taskbar.left);
    let top =
        geometry.taskbar.top + ((geometry.taskbar.bottom - geometry.taskbar.top - height) / 2);

    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

pub fn should_show_overlay(taskbar_visible: bool, taskbar_height: i32, auto_hidden: bool) -> bool {
    taskbar_visible && taskbar_height > 2 && (!auto_hidden || taskbar_height > 2)
}

pub fn overlay_window_flags() -> u32 {
    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED
}

fn make_layered_pixels_hittable(pixels: &mut [u8]) {
    for pixel in pixels.chunks_exact_mut(4) {
        let alpha = pixel[0].max(pixel[1]).max(pixel[2]).max(MIN_HIT_TEST_ALPHA);
        pixel[0] = alpha;
        pixel[1] = alpha;
        pixel[2] = alpha;
        pixel[3] = alpha;
    }
}

pub fn taskbar_sync_interval_ms() -> u64 {
    100
}

pub fn overlay_needs_render(overlay_visible: bool, title_changed: bool) -> bool {
    overlay_visible && title_changed
}

pub fn taskbar_geometry_sync_needed(taskbar_should_show: bool, overlay_visible: bool) -> bool {
    taskbar_should_show || overlay_visible
}

pub fn format_overlay_rates(download: &str, upload: &str) -> (String, String) {
    (format!("↓ {download}"), format!("↑ {upload}"))
}

pub fn overlay_size(_dpi: u32) -> Size {
    Size {
        width: 180,
        height: 32,
    }
}

unsafe extern "system" fn overlay_wnd_proc(
    hwnd: isize,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    match message {
        WM_RBUTTONUP => {
            if unsafe { PostMessageW(hwnd, WM_OVERLAY_CONTEXT_MENU, 0, 0) } == 0 {
                let error = std::io::Error::last_os_error();
                let text = wide(&format!(
                    "tm: posting overlay menu message failed: {error:?}"
                ));
                unsafe { OutputDebugStringW(text.as_ptr()) };
            }
            0
        }
        WM_PAINT => {
            paint_overlay(hwnd);
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

fn paint_overlay(hwnd: isize) {
    unsafe {
        let mut paint = std::mem::MaybeUninit::<PaintStruct>::zeroed();
        let paint_hdc = BeginPaint(hwnd, paint.as_mut_ptr());
        if paint_hdc == 0 {
            log_last_win32_error("BeginPaint");
            return;
        }
        let paint = paint.assume_init();
        let mut client = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetClientRect(hwnd, &mut client) == 0 {
            log_last_win32_error("GetClientRect");
            EndPaint(hwnd, &paint);
            return;
        }

        let width = client.right - client.left;
        let height = client.bottom - client.top;
        if width <= 0 || height <= 0 {
            EndPaint(hwnd, &paint);
            return;
        }

        let screen_dc = GetDC(0);
        if screen_dc == 0 {
            log_last_win32_error("GetDC");
            EndPaint(hwnd, &paint);
            return;
        }
        let memory_dc = CreateCompatibleDC(screen_dc);
        if memory_dc == 0 {
            log_last_win32_error("CreateCompatibleDC");
            ReleaseDC(0, screen_dc);
            EndPaint(hwnd, &paint);
            return;
        }

        let bitmap_info = BitmapInfo {
            header: BitmapInfoHeader {
                size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                width,
                height: -height,
                planes: 1,
                bit_count: 32,
                compression: BI_RGB,
                size_image: 0,
                x_pels_per_meter: 0,
                y_pels_per_meter: 0,
                colors_used: 0,
                colors_important: 0,
            },
            colors: [0],
        };
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(screen_dc, &bitmap_info, DIB_RGB_COLORS, &mut bits, 0, 0);
        if bitmap == 0 || bits.is_null() {
            log_last_win32_error("CreateDIBSection");
            DeleteDC(memory_dc);
            ReleaseDC(0, screen_dc);
            EndPaint(hwnd, &paint);
            return;
        }

        let old_bitmap = SelectObject(memory_dc, bitmap);
        let pixel_count = (width as usize) * (height as usize);
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u8>(), pixel_count * 4);
        pixels.fill(0);

        SetBkMode(memory_dc, TRANSPARENT);
        SetTextColor(memory_dc, 0x00ffffff);
        let length = GetWindowTextLengthW(hwnd);
        let mut text = vec![0u16; (length + 1) as usize];
        GetWindowTextW(hwnd, text.as_mut_ptr(), length + 1);
        let full_text = String::from_utf16_lossy(&text[..length as usize]);
        let mut lines = full_text.split('\n');
        let font_height = -((12.0 * (GetDpiForWindow(hwnd) as f64 / 96.0)).round() as i32);
        let font_name = wide("Segoe UI");
        let font = CreateFontW(
            font_height,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            font_name.as_ptr(),
        );
        let old_font = SelectObject(memory_dc, font);
        let line_height = height / 2;
        let mut download_rect = WinRect {
            left: 0,
            top: 0,
            right: width,
            bottom: line_height,
        };
        let mut upload_rect = WinRect {
            left: 0,
            top: line_height,
            right: width,
            bottom: height,
        };
        if let Some(download) = lines.next() {
            let download_text = wide(download);
            DrawTextW(
                memory_dc,
                download_text.as_ptr(),
                download_text.len() as i32 - 1,
                &mut download_rect,
                DT_SINGLELINE | DT_VCENTER | DT_RIGHT,
            );
        }
        if let Some(upload) = lines.next() {
            let upload_text = wide(upload);
            DrawTextW(
                memory_dc,
                upload_text.as_ptr(),
                upload_text.len() as i32 - 1,
                &mut upload_rect,
                DT_SINGLELINE | DT_VCENTER | DT_RIGHT,
            );
        }
        SelectObject(memory_dc, old_font);
        DeleteObject(font);
        if GdiFlush() == 0 {
            log_last_win32_error("GdiFlush");
            SelectObject(memory_dc, old_bitmap);
            DeleteObject(bitmap);
            DeleteDC(memory_dc);
            ReleaseDC(0, screen_dc);
            EndPaint(hwnd, &paint);
            return;
        }
        make_layered_pixels_hittable(pixels);

        let size = WinSize { width, height };
        let source = WinPoint { x: 0, y: 0 };
        let blend = BlendFunction {
            operation: AC_SRC_OVER,
            flags: 0,
            source_constant_alpha: 255,
            alpha_format: AC_SRC_ALPHA,
        };
        if UpdateLayeredWindow(
            hwnd,
            screen_dc,
            std::ptr::null(),
            &size,
            memory_dc,
            &source,
            0,
            &blend,
            ULW_ALPHA,
        ) == 0
        {
            log_last_win32_error("UpdateLayeredWindow");
        }

        SelectObject(memory_dc, old_bitmap);
        DeleteObject(bitmap);
        DeleteDC(memory_dc);
        ReleaseDC(0, screen_dc);
        EndPaint(hwnd, &paint);
    }
}

fn log_last_win32_error(function: &str) {
    let error = std::io::Error::last_os_error();
    let text = wide(&format!("tm: {function} failed: {error:?}"));
    unsafe { OutputDebugStringW(text.as_ptr()) };
}

fn log_win32_error_code(function: &str, code: u32) {
    let text = wide(&format!(
        "tm: {function} failed: {}",
        std::io::Error::from_raw_os_error(code as i32)
    ));
    unsafe { OutputDebugStringW(text.as_ptr()) };
}

fn set_window_parent(hwnd: isize, parent: isize) -> Result<(), u32> {
    unsafe {
        SetLastError(0);
        let previous_parent = SetParent(hwnd, parent);
        let error = GetLastError();
        if previous_parent == 0 && error != 0 {
            return Err(error);
        }
    }
    Ok(())
}

fn try_parent_overlay(hwnd: isize, taskbar_hwnd: isize) -> bool {
    let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) };
    if style == 0 {
        log_last_win32_error("GetWindowLongW");
        return false;
    }

    let child_style = (style & !(WS_POPUP as i32)) | WS_CHILD as i32;
    if unsafe { SetWindowLongW(hwnd, GWL_STYLE, child_style) } == 0 {
        log_last_win32_error("SetWindowLongW");
        return false;
    }

    match set_window_parent(hwnd, taskbar_hwnd) {
        Ok(()) => true,
        Err(error) => {
            unsafe { SetWindowLongW(hwnd, GWL_STYLE, style) };
            log_win32_error_code("SetParent", error);
            false
        }
    }
}

fn create_overlay_window(taskbar_hwnd: isize) -> Result<(isize, bool), TaskbarError> {
    let class_name = wide("TmTrafficMonitorOverlay");
    let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
    let class = WndClassExW {
        size: std::mem::size_of::<WndClassExW>() as u32,
        style: 0,
        wnd_proc: Some(overlay_wnd_proc),
        cls_extra: 0,
        wnd_extra: 0,
        instance,
        icon: 0,
        cursor: 0,
        background: 0,
        menu_name: std::ptr::null(),
        class_name: class_name.as_ptr(),
        icon_small: 0,
    };
    unsafe { RegisterClassExW(&class) };

    let title = wide("↓ 0 B/s\n↑ 0 B/s");
    let hwnd = unsafe {
        let extended_style = overlay_window_flags();
        CreateWindowExW(
            extended_style,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            180,
            32,
            0,
            0,
            instance,
            std::ptr::null(),
        )
    };
    if hwnd == 0 {
        return Err(TaskbarError::WindowsApi {
            function: "CreateWindowExW",
            code: std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32,
        });
    }

    let taskbar_child = try_parent_overlay(hwnd, taskbar_hwnd);
    Ok((hwnd, taskbar_child))
}

pub struct OverlayWindow {
    hwnd: isize,
    taskbar_hwnd: isize,
    taskbar_child: bool,
    window_title: Option<Vec<u16>>,
}

impl OverlayWindow {
    pub fn create() -> Result<Self, TaskbarError> {
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let taskbar_hwnd = find_taskbar_hwnd()?;
        let (hwnd, taskbar_child) = create_overlay_window(taskbar_hwnd)?;
        let mut window = Self {
            hwnd,
            taskbar_hwnd,
            taskbar_child,
            window_title: None,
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
            InvalidateRect(self.hwnd, std::ptr::null(), 1);
        }
        self.window_title = Some(title);
    }

    pub fn show_context_menu(
        &self,
        current: SpeedUnit,
        current_poll_interval_ms: u64,
        current_interface: Option<u32>,
        interfaces: &[NetworkInterface],
    ) -> Option<MenuAction> {
        context_menu::show_context_menu(
            HWND(self.hwnd as *mut c_void),
            HWND(self.taskbar_hwnd as *mut c_void),
            current,
            current_poll_interval_ms,
            current_interface,
            interfaces,
        )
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
            if self.taskbar_child && unsafe { IsWindow(self.hwnd) } != 0 {
                if let Err(code) = set_window_parent(self.hwnd, taskbar_hwnd) {
                    return Err(TaskbarError::WindowsApi {
                        function: "SetParent",
                        code,
                    });
                }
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
        let should_show = should_show_overlay(visible, taskbar_height, auto_hidden);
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
        let overlay = calculate_overlay_rect(&geometry, overlay_size(dpi));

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

            if should_show {
                if let Some(title) = self.window_title.as_ref() {
                    unsafe {
                        SetWindowTextW(self.hwnd, title.as_ptr());
                        InvalidateRect(self.hwnd, std::ptr::null(), 1);
                    }
                }
            }
        }

        Ok(())
    }
}

fn find_taskbar_hwnd() -> Result<isize, TaskbarError> {
    let class_name = wide("Shell_TrayWnd");
    let hwnd = unsafe { FindWindowW(class_name.as_ptr(), std::ptr::null()) };
    if hwnd == 0 {
        Err(TaskbarError::TaskbarNotFound)
    } else {
        Ok(hwnd)
    }
}

#[cfg(test)]
#[path = "taskbar_tests.rs"]
mod tests;
