use std::ffi::c_void;

#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct WinRect {
    pub(super) left: i32,
    pub(super) top: i32,
    pub(super) right: i32,
    pub(super) bottom: i32,
}

#[repr(C)]
pub(super) struct PaintStruct {
    pub(super) hdc: isize,
    pub(super) erase: i32,
    pub(super) rc_paint: WinRect,
    pub(super) restore: i32,
    pub(super) inc_update: i32,
    pub(super) reserved: [u8; 32],
}

#[repr(C)]
pub(super) struct BitmapInfoHeader {
    pub(super) size: u32,
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) planes: u16,
    pub(super) bit_count: u16,
    pub(super) compression: u32,
    pub(super) size_image: u32,
    pub(super) x_pels_per_meter: i32,
    pub(super) y_pels_per_meter: i32,
    pub(super) colors_used: u32,
    pub(super) colors_important: u32,
}

#[repr(C)]
pub(super) struct BitmapInfo {
    pub(super) header: BitmapInfoHeader,
    pub(super) colors: [u32; 1],
}

#[repr(C)]
pub(super) struct WinPoint {
    pub(super) x: i32,
    pub(super) y: i32,
}

#[repr(C)]
pub(super) struct WinSize {
    pub(super) width: i32,
    pub(super) height: i32,
}

#[repr(C)]
pub(super) struct BlendFunction {
    pub(super) operation: u8,
    pub(super) flags: u8,
    pub(super) source_constant_alpha: u8,
    pub(super) alpha_format: u8,
}

#[repr(C)]
pub(super) struct WndClassExW {
    pub(super) size: u32,
    pub(super) style: u32,
    pub(super) wnd_proc: Option<unsafe extern "system" fn(isize, u32, usize, isize) -> isize>,
    pub(super) cls_extra: i32,
    pub(super) wnd_extra: i32,
    pub(super) instance: isize,
    pub(super) icon: isize,
    pub(super) cursor: isize,
    pub(super) background: isize,
    pub(super) menu_name: *const u16,
    pub(super) class_name: *const u16,
    pub(super) icon_small: isize,
}

#[repr(C)]
pub(super) struct AppBarData {
    pub(super) size: u32,
    pub(super) hwnd: isize,
    pub(super) callback_message: u32,
    pub(super) edge: u32,
    pub(super) rect: WinRect,
    pub(super) lparam: isize,
}

#[repr(C)]
pub(super) struct LogFontW {
    pub(super) height: i32,
    pub(super) width: i32,
    pub(super) escapement: i32,
    pub(super) orientation: i32,
    pub(super) weight: i32,
    pub(super) italic: u8,
    pub(super) underline: u8,
    pub(super) strike_out: u8,
    pub(super) char_set: u8,
    pub(super) out_precision: u8,
    pub(super) clip_precision: u8,
    pub(super) quality: u8,
    pub(super) pitch_and_family: u8,
    pub(super) face_name: [u16; 32],
}

#[repr(C)]
pub(super) struct ChooseFontW {
    pub(super) size: u32,
    pub(super) owner: isize,
    pub(super) dc: isize,
    pub(super) log_font: *mut LogFontW,
    pub(super) point_size: i32,
    pub(super) flags: u32,
    pub(super) color: u32,
    pub(super) custom_data: isize,
    pub(super) hook: *const c_void,
    pub(super) template_name: *const u16,
    pub(super) instance: isize,
    pub(super) style: *mut u16,
    pub(super) font_type: u16,
    pub(super) size_min: i32,
    pub(super) size_max: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    pub(super) fn FindWindowW(class_name: *const u16, window_name: *const u16) -> isize;
    pub(super) fn FindWindowExW(
        parent: isize,
        after: isize,
        class_name: *const u16,
        window_name: *const u16,
    ) -> isize;
    pub(super) fn PostMessageW(hwnd: isize, message: u32, wparam: usize, lparam: isize) -> i32;
    pub(super) fn GetWindowRect(hwnd: isize, rect: *mut WinRect) -> i32;
    pub(super) fn GetCursorPos(point: *mut WinPoint) -> i32;
    pub(super) fn GetParent(hwnd: isize) -> isize;
    pub(super) fn GetWindowLongW(hwnd: isize, index: i32) -> i32;
    pub(super) fn SetWindowLongW(hwnd: isize, index: i32, value: i32) -> i32;
    pub(super) fn SetParent(hwnd: isize, parent: isize) -> isize;
    pub(super) fn ScreenToClient(hwnd: isize, point: *mut WinPoint) -> i32;
    pub(super) fn GetDpiForWindow(hwnd: isize) -> u32;
    pub(super) fn IsWindow(hwnd: isize) -> i32;
    pub(super) fn IsWindowVisible(hwnd: isize) -> i32;
    pub(super) fn RegisterClassExW(class: *const WndClassExW) -> u16;
    pub(super) fn CreateWindowExW(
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
    pub(super) fn SetWindowTextW(hwnd: isize, text: *const u16) -> i32;
    pub(super) fn InvalidateRect(hwnd: isize, rect: *const WinRect, erase: i32) -> i32;
    pub(super) fn GetClientRect(hwnd: isize, rect: *mut WinRect) -> i32;
    pub(super) fn BeginPaint(hwnd: isize, paint: *mut PaintStruct) -> isize;
    pub(super) fn EndPaint(hwnd: isize, paint: *const PaintStruct) -> i32;
    pub(super) fn DeleteObject(object: isize) -> i32;
    pub(super) fn SetBkMode(hdc: isize, mode: i32) -> i32;
    pub(super) fn SetTextColor(hdc: isize, color: u32) -> u32;
    pub(super) fn DrawTextW(
        hdc: isize,
        text: *const u16,
        length: i32,
        rect: *mut WinRect,
        format: u32,
    ) -> i32;
    pub(super) fn GetWindowTextLengthW(hwnd: isize) -> i32;
    pub(super) fn GetWindowTextW(hwnd: isize, text: *mut u16, max_count: i32) -> i32;
    pub(super) fn DefWindowProcW(hwnd: isize, message: u32, wparam: usize, lparam: isize) -> isize;
    pub(super) fn ShowWindow(hwnd: isize, command: i32) -> i32;
    pub(super) fn SetWindowPos(
        hwnd: isize,
        insert_after: isize,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    pub(super) fn SetCapture(hwnd: isize) -> isize;
    pub(super) fn GetCapture() -> isize;
    pub(super) fn ReleaseCapture() -> i32;
    pub(super) fn GetModuleHandleW(name: *const u16) -> isize;
    pub(super) fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    pub(super) fn GetDC(hwnd: isize) -> isize;
    pub(super) fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    pub(super) fn UpdateLayeredWindow(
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

#[link(name = "comdlg32")]
unsafe extern "system" {
    pub(super) fn ChooseFontW(choose_font: *mut ChooseFontW) -> i32;
    pub(super) fn CommDlgExtendedError() -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub(super) fn OutputDebugStringW(text: *const u16);
    pub(super) fn GetLastError() -> u32;
    pub(super) fn SetLastError(error: u32);
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub(super) fn CreateFontW(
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
    pub(super) fn SelectObject(hdc: isize, object: isize) -> isize;
    pub(super) fn GetTextExtentPoint32W(
        hdc: isize,
        text: *const u16,
        length: i32,
        size: *mut WinSize,
    ) -> i32;
    pub(super) fn CreateCompatibleDC(hdc: isize) -> isize;
    pub(super) fn DeleteDC(hdc: isize) -> i32;
    pub(super) fn CreateDIBSection(
        hdc: isize,
        info: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut c_void,
        section: isize,
        offset: u32,
    ) -> isize;
    pub(super) fn GdiFlush() -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    pub(super) fn SHAppBarMessage(message: u32, data: *mut AppBarData) -> isize;
}

pub(super) const WM_PAINT: u32 = 15;
pub(super) const WM_LBUTTONDOWN: u32 = 0x0201;
pub(super) const WM_LBUTTONUP: u32 = 0x0202;
pub(super) const WM_MOUSEMOVE: u32 = 0x0200;
pub(super) const WM_CAPTURECHANGED: u32 = 0x0215;
pub(super) const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_OVERLAY_CONTEXT_MENU: u32 = 0x8001;
pub const WM_OVERLAY_DRAG_STARTED: u32 = 0x8002;
pub const WM_OVERLAY_POSITION_CHANGED: u32 = 0x8003;
pub const WM_OVERLAY_DRAG_MOVED: u32 = 0x8004;
pub(super) const DIB_RGB_COLORS: u32 = 0;
pub(super) const BI_RGB: u32 = 0;
pub(super) const ULW_ALPHA: u32 = 0x2;
pub(super) const AC_SRC_OVER: u8 = 0;
pub(super) const AC_SRC_ALPHA: u8 = 1;
pub(super) const CF_SCREENFONTS: u32 = 0x0000_0001;
pub(super) const CF_INITTOLOGFONTSTRUCT: u32 = 0x0000_0040;
pub(super) const CF_LIMITSIZE: u32 = 0x0000_2000;
pub(super) const CF_NOVERTFONTS: u32 = 0x0100_0000;
// Keep transparent gaps in the overlay's hit-test region.
pub(super) const MIN_HIT_TEST_ALPHA: u8 = 1;
pub(super) const DT_SINGLELINE: u32 = 0x20;
pub(super) const DT_VCENTER: u32 = 0x4;
pub(in crate::taskbar) const DT_LEFT: u32 = 0;
pub(in crate::taskbar) const DT_RIGHT: u32 = 0x2;
pub(super) const TRANSPARENT: i32 = 1;
pub(super) const SW_HIDE: i32 = 0;
pub(super) const SW_SHOWNOACTIVATE: i32 = 4;
pub(super) const SWP_NOACTIVATE: u32 = 0x10;
pub(super) const SWP_NOZORDER: u32 = 0x4;
pub(super) const SWP_NOOWNERZORDER: u32 = 0x200;
pub(super) const WS_POPUP: u32 = 0x80000000;
pub(super) const WS_CHILD: u32 = 0x40000000;
pub(super) const WS_EX_TOOLWINDOW: u32 = 0x00000080;
pub(in crate::taskbar) const WS_EX_NOACTIVATE: u32 = 0x08000000;
pub(in crate::taskbar) const WS_EX_LAYERED: u32 = 0x00080000;
pub(super) const HWND_TOP: isize = 0;
pub(super) const HWND_TOPMOST: isize = -1;
pub(super) const GWL_STYLE: i32 = -16;
pub(super) const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
pub(super) const ABM_GETSTATE: u32 = 4;
pub(super) const ABS_AUTOHIDE: isize = 1;
