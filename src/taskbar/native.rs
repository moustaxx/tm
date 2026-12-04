use self::ffi::*;
use super::geometry::*;
use super::policy::*;
use crate::settings::OverlayFont;
use std::cell::{Cell, RefCell};

mod ffi;
mod overlay;
mod render;

#[cfg(test)]
pub(super) use ffi::{DT_LEFT, DT_RIGHT, WS_EX_LAYERED, WS_EX_NOACTIVATE};
pub use ffi::{
    WM_OVERLAY_CONTEXT_MENU, WM_OVERLAY_DRAG_MOVED, WM_OVERLAY_DRAG_STARTED,
    WM_OVERLAY_POSITION_CHANGED,
};
pub use overlay::OverlayWindow;
#[cfg(test)]
pub(super) use render::overlay_text_style;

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
pub fn overlay_window_flags() -> u32 {
    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED
}

pub(super) fn make_layered_pixels_hittable(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = pixel[0].max(pixel[1]).max(pixel[2]).max(MIN_HIT_TEST_ALPHA);
        pixel[0] = alpha;
        pixel[1] = alpha;
        pixel[2] = alpha;
        pixel[3] = alpha;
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
            render::paint_overlay(hwnd);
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
fn find_taskbar_hwnd() -> Result<isize, TaskbarError> {
    let class_name = wide("Shell_TrayWnd");
    let hwnd = unsafe { FindWindowW(class_name.as_ptr(), std::ptr::null()) };
    if hwnd == 0 {
        Err(TaskbarError::TaskbarNotFound)
    } else {
        Ok(hwnd)
    }
}
