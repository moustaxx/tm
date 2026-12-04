use crate::context_menu::{self, MenuAction};
use crate::display::SpeedUnit;
use crate::network::NetworkInterface;
use crate::settings::{OVERLAY_POSITION_SCALE, OverlayFont};
use std::cell::{Cell, RefCell};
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
    InvalidFontSelection,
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

#[repr(C)]
struct LogFontW {
    height: i32,
    width: i32,
    escapement: i32,
    orientation: i32,
    weight: i32,
    italic: u8,
    underline: u8,
    strike_out: u8,
    char_set: u8,
    out_precision: u8,
    clip_precision: u8,
    quality: u8,
    pitch_and_family: u8,
    face_name: [u16; 32],
}

#[repr(C)]
struct ChooseFontW {
    size: u32,
    owner: isize,
    dc: isize,
    log_font: *mut LogFontW,
    point_size: i32,
    flags: u32,
    color: u32,
    custom_data: isize,
    hook: *const c_void,
    template_name: *const u16,
    instance: isize,
    style: *mut u16,
    font_type: u16,
    size_min: i32,
    size_max: i32,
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
    fn GetCursorPos(point: *mut WinPoint) -> i32;
    fn GetParent(hwnd: isize) -> isize;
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
    fn SetCapture(hwnd: isize) -> isize;
    fn GetCapture() -> isize;
    fn ReleaseCapture() -> i32;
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

#[link(name = "comdlg32")]
unsafe extern "system" {
    fn ChooseFontW(choose_font: *mut ChooseFontW) -> i32;
    fn CommDlgExtendedError() -> u32;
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
    fn GetTextExtentPoint32W(hdc: isize, text: *const u16, length: i32, size: *mut WinSize) -> i32;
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
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_OVERLAY_CONTEXT_MENU: u32 = 0x8001;
pub const WM_OVERLAY_DRAG_STARTED: u32 = 0x8002;
pub const WM_OVERLAY_POSITION_CHANGED: u32 = 0x8003;
pub const WM_OVERLAY_DRAG_MOVED: u32 = 0x8004;
const DIB_RGB_COLORS: u32 = 0;
const BI_RGB: u32 = 0;
const ULW_ALPHA: u32 = 0x2;
const AC_SRC_OVER: u8 = 0;
const AC_SRC_ALPHA: u8 = 1;
const CF_SCREENFONTS: u32 = 0x0000_0001;
const CF_INITTOLOGFONTSTRUCT: u32 = 0x0000_0040;
const CF_LIMITSIZE: u32 = 0x0000_2000;
const CF_NOVERTFONTS: u32 = 0x0100_0000;
// Keep transparent gaps in the overlay's hit-test region.
const MIN_HIT_TEST_ALPHA: u8 = 1;
const NOTIFICATION_AREA_GAP: i32 = 8;
const DT_SINGLELINE: u32 = 0x20;
const DT_VCENTER: u32 = 0x4;
const DT_LEFT: u32 = 0;
const DT_RIGHT: u32 = 0x2;
const TRANSPARENT: i32 = 1;
const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const SWP_NOACTIVATE: u32 = 0x10;
const SWP_NOZORDER: u32 = 0x4;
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

#[derive(Clone, Copy)]
struct OverlayDrag {
    cursor_offset_x: i32,
    started: bool,
}

thread_local! {
    static OVERLAY_DRAG: Cell<Option<OverlayDrag>> = const { Cell::new(None) };
    static OVERLAY_DRAG_ENABLED: Cell<bool> = const { Cell::new(false) };
    static OVERLAY_MANUAL_POSITION: Cell<bool> = const { Cell::new(false) };
    static OVERLAY_FONT: RefCell<OverlayFont> = RefCell::new(OverlayFont::default());
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn overlay_font_height(point_size_tenths: i32, dpi: u32) -> i32 {
    -((point_size_tenths.max(1) as f64 * dpi.max(96) as f64 / 720.0).round() as i32).max(1)
}

fn create_overlay_font(dpi: u32) -> isize {
    OVERLAY_FONT.with(|font| {
        let font = font.borrow();
        let font_name = wide(&font.family);
        unsafe {
            CreateFontW(
                overlay_font_height(font.point_size_tenths, dpi),
                0,
                0,
                0,
                font.weight,
                u32::from(font.italic),
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                font_name.as_ptr(),
            )
        }
    })
}

fn max_font_size_points(taskbar_height: i32, dpi: u32) -> i32 {
    let logical_height = taskbar_height.max(1) as f64 * 96.0 / dpi.max(96) as f64;
    ((logical_height * 3.0 / 8.0).floor() as i32).clamp(4, 72)
}

fn overlay_size_for_font(point_size_tenths: i32) -> Size {
    let mut size = overlay_size(96);
    let line_height = (point_size_tenths.max(1) as f64 * 96.0 / 720.0).ceil() as i32;
    size.height = size.height.max(line_height * 2 + 8);
    size
}

fn centered_overlay_y(container_height: i32, overlay_height: i32) -> i32 {
    (container_height - overlay_height) / 2
}

fn measure_overlay_text_width(hwnd: isize, text: &[u16]) -> Option<i32> {
    let hdc = unsafe { GetDC(hwnd) };
    if hdc == 0 {
        log_last_win32_error("GetDC");
        return None;
    }

    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    let font = create_overlay_font(dpi);
    if font == 0 {
        log_last_win32_error("CreateFontW");
        unsafe { ReleaseDC(hwnd, hdc) };
        return None;
    }

    let old_font = unsafe { SelectObject(hdc, font) };
    if old_font == 0 || old_font == -1 {
        log_last_win32_error("SelectObject");
        unsafe {
            DeleteObject(font);
            ReleaseDC(hwnd, hdc);
        }
        return None;
    }

    let mut max_width = 0;
    let mut measured = true;
    for line in text
        .strip_suffix(&[0])
        .unwrap_or(text)
        .split(|unit| *unit == b'\n' as u16)
    {
        let mut size = WinSize {
            width: 0,
            height: 0,
        };
        if unsafe { GetTextExtentPoint32W(hdc, line.as_ptr(), line.len() as i32, &mut size) } == 0 {
            log_last_win32_error("GetTextExtentPoint32W");
            measured = false;
            break;
        }
        max_width = max_width.max(size.width);
    }

    unsafe {
        SelectObject(hdc, old_font);
        DeleteObject(font);
        ReleaseDC(hwnd, hdc);
    }
    if measured {
        let padding = ((4.0 * (dpi as f64 / 96.0)).round() as i32).max(1);
        Some(max_width + padding * 2)
    } else {
        None
    }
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

pub fn calculate_manual_overlay_rect(
    geometry: &TaskbarGeometry,
    size: Size,
    position_ratio: u16,
) -> Rect {
    let scale = geometry.dpi as f64 / 96.0;
    let width = ((size.width as f64 * scale).round() as i32)
        .max(1)
        .min(geometry.taskbar.right - geometry.taskbar.left);
    let height = ((size.height as f64 * scale).round() as i32)
        .max(1)
        .min(geometry.taskbar.bottom - geometry.taskbar.top);
    let taskbar_width = geometry.taskbar.right - geometry.taskbar.left;
    let max_offset = (taskbar_width - width).max(0);
    let ratio = position_ratio.min(OVERLAY_POSITION_SCALE) as i64;
    let horizontal_offset = ((taskbar_width as i64 * ratio + i64::from(OVERLAY_POSITION_SCALE) / 2)
        / i64::from(OVERLAY_POSITION_SCALE)) as i32;
    let left = geometry.taskbar.left + horizontal_offset.min(max_offset);
    let top =
        geometry.taskbar.top + ((geometry.taskbar.bottom - geometry.taskbar.top - height) / 2);

    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

fn position_ratio_from_offset(taskbar_width: i32, offset: i32) -> u16 {
    if taskbar_width <= 0 {
        return 0;
    }

    let offset = offset.clamp(0, taskbar_width);
    ((offset as i64 * i64::from(OVERLAY_POSITION_SCALE) + i64::from(taskbar_width) / 2)
        / i64::from(taskbar_width)) as u16
}

pub fn should_show_overlay(taskbar_visible: bool, taskbar_height: i32, auto_hidden: bool) -> bool {
    let _ = auto_hidden;
    taskbar_visible && taskbar_height > 2
}

pub fn should_show_overlay_for_traffic(
    taskbar_should_show: bool,
    hide_when_idle: bool,
    traffic_active: bool,
) -> bool {
    taskbar_should_show && (!hide_when_idle || traffic_active)
}

pub fn overlay_window_flags() -> u32 {
    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED
}

fn make_layered_pixels_hittable(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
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

fn overlay_text_style(manual_position: bool, dpi: u32) -> (i32, u32) {
    let text_padding = if manual_position {
        ((4.0 * (dpi as f64 / 96.0)).round() as i32).max(1)
    } else {
        0
    };
    let text_alignment = if manual_position { DT_LEFT } else { DT_RIGHT };
    (text_padding, text_alignment)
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
        WM_LBUTTONDOWN => {
            if OVERLAY_DRAG_ENABLED.with(Cell::get) {
                begin_overlay_drag(hwnd);
                0
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
        WM_MOUSEMOVE => {
            if OVERLAY_DRAG.with(|drag| drag.get().is_some()) {
                move_overlay_during_drag(hwnd);
                0
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
        WM_LBUTTONUP => {
            if OVERLAY_DRAG.with(|drag| drag.get().is_some()) {
                end_overlay_drag(hwnd);
                0
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
        WM_CAPTURECHANGED => {
            if OVERLAY_DRAG.with(|drag| drag.get().is_some()) {
                end_overlay_drag(hwnd);
                0
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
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

fn begin_overlay_drag(hwnd: isize) {
    let mut cursor = WinPoint { x: 0, y: 0 };
    let mut rect = WinRect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetCursorPos(&mut cursor) } == 0 {
        log_last_win32_error("GetCursorPos");
        return;
    }
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        log_last_win32_error("GetWindowRect");
        return;
    }
    unsafe { SetCapture(hwnd) };
    if unsafe { GetCapture() } != hwnd {
        log_last_win32_error("SetCapture");
        return;
    }
    OVERLAY_DRAG.with(|drag| {
        drag.set(Some(OverlayDrag {
            cursor_offset_x: cursor.x - rect.left,
            started: false,
        }));
    });
}

fn move_overlay_during_drag(hwnd: isize) {
    OVERLAY_DRAG.with(|drag| {
        let Some(mut state) = drag.get() else {
            return;
        };
        if move_overlay_window(hwnd, state) {
            let message = if state.started {
                WM_OVERLAY_DRAG_MOVED
            } else {
                state.started = true;
                WM_OVERLAY_DRAG_STARTED
            };
            drag.set(Some(state));
            post_overlay_message(hwnd, message);
        }
    });
}

fn move_overlay_window(hwnd: isize, drag: OverlayDrag) -> bool {
    let mut cursor = WinPoint { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut cursor) } == 0 {
        log_last_win32_error("GetCursorPos");
        return false;
    }

    let taskbar_name = wide("Shell_TrayWnd");
    let taskbar_hwnd = unsafe { FindWindowW(taskbar_name.as_ptr(), std::ptr::null()) };
    if taskbar_hwnd == 0 {
        log_last_win32_error("FindWindowW");
        return false;
    }
    let mut taskbar_rect = WinRect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut overlay_rect = taskbar_rect;
    if unsafe { GetWindowRect(taskbar_hwnd, &mut taskbar_rect) } == 0 {
        log_last_win32_error("GetWindowRect");
        return false;
    }
    if unsafe { GetWindowRect(hwnd, &mut overlay_rect) } == 0 {
        log_last_win32_error("GetWindowRect");
        return false;
    }

    let width = overlay_rect.right - overlay_rect.left;
    let height = overlay_rect.bottom - overlay_rect.top;
    let left = (cursor.x - drag.cursor_offset_x).clamp(
        taskbar_rect.left,
        (taskbar_rect.right - width).max(taskbar_rect.left),
    );
    let top = overlay_rect.top;
    if left == overlay_rect.left && top == overlay_rect.top {
        return false;
    }

    let mut position = WinPoint { x: left, y: top };
    let parent = unsafe { GetParent(hwnd) };
    if parent != 0 && unsafe { ScreenToClient(parent, &mut position) } == 0 {
        log_last_win32_error("ScreenToClient");
        return false;
    }
    if unsafe {
        SetWindowPos(
            hwnd,
            0,
            position.x,
            position.y,
            width,
            height,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
        )
    } == 0
    {
        log_last_win32_error("SetWindowPos");
        return false;
    }
    true
}

fn end_overlay_drag(hwnd: isize) {
    let drag = OVERLAY_DRAG.with(|state| state.replace(None));
    if drag.is_none() {
        return;
    }
    if unsafe { ReleaseCapture() } == 0 {
        log_last_win32_error("ReleaseCapture");
    }
    if drag.is_some_and(|state| state.started) {
        post_overlay_message(hwnd, WM_OVERLAY_POSITION_CHANGED);
    }
}

fn post_overlay_message(hwnd: isize, message: u32) {
    if unsafe { PostMessageW(hwnd, message, 0, 0) } == 0 {
        log_last_win32_error("PostMessageW");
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
        let font = create_overlay_font(GetDpiForWindow(hwnd));
        let old_font = SelectObject(memory_dc, font);
        let line_height = height / 2;
        let manual_position = OVERLAY_MANUAL_POSITION.with(Cell::get);
        let (text_padding, text_alignment) =
            overlay_text_style(manual_position, GetDpiForWindow(hwnd));
        let mut download_rect = WinRect {
            left: text_padding,
            top: 0,
            right: width - text_padding,
            bottom: line_height,
        };
        let mut upload_rect = WinRect {
            left: text_padding,
            top: line_height,
            right: width - text_padding,
            bottom: height,
        };
        if let Some(download) = lines.next() {
            let download_text = wide(download);
            DrawTextW(
                memory_dc,
                download_text.as_ptr(),
                download_text.len() as i32 - 1,
                &mut download_rect,
                DT_SINGLELINE | DT_VCENTER | text_alignment,
            );
        }
        if let Some(upload) = lines.next() {
            let upload_text = wide(upload);
            DrawTextW(
                memory_dc,
                upload_text.as_ptr(),
                upload_text.len() as i32 - 1,
                &mut upload_rect,
                DT_SINGLELINE | DT_VCENTER | text_alignment,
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
