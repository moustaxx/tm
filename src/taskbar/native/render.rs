use super::*;

pub(in crate::taskbar) fn overlay_text_style(manual_position: bool, dpi: u32) -> (i32, u32) {
    let text_padding = if manual_position {
        ((4.0 * (dpi as f64 / 96.0)).round() as i32).max(1)
    } else {
        0
    };
    let text_alignment = if manual_position { DT_LEFT } else { DT_RIGHT };
    (text_padding, text_alignment)
}
pub(super) fn paint_overlay(hwnd: isize) {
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
