use std::thread;
use std::time::{Duration, Instant};
use tm::{
    display::format_rate,
    network::calculate_rate,
    taskbar::{OverlayWindow, taskbar_sync_interval_ms},
    windows_network::read_default_route_counters,
};

#[derive(Clone, Copy)]
#[repr(C)]
struct Msg {
    hwnd: isize,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    point: Point,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn PeekMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OutputDebugStringW(text: *const u16);
}

const PM_REMOVE: u32 = 1;
const WM_QUIT: u32 = 0x0012;

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn debug(message: &str) {
    let text = wide(message);
    unsafe { OutputDebugStringW(text.as_ptr()) };
}

fn main() {
    let mut overlay = match OverlayWindow::create() {
        Ok(window) => Some(window),
        Err(error) => {
            debug(&format!("tm: taskbar lookup failed: {error:?}"));
            None
        }
    };
    let mut previous = None;
    let mut last_sample = Instant::now();
    let mut last_taskbar_sync = Instant::now();

    loop {
        let mut message = std::mem::MaybeUninit::<Msg>::uninit();
        while unsafe { PeekMessageW(message.as_mut_ptr(), 0, 0, 0, PM_REMOVE) } != 0 {
            let message = unsafe { message.assume_init_read() };
            if message.message == WM_QUIT {
                return;
            }
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }

        if last_sample.elapsed() >= Duration::from_secs(1) {
            let elapsed = last_sample.elapsed();
            last_sample = Instant::now();

            match read_default_route_counters() {
                Ok(current) => {
                    match calculate_rate(previous.as_ref(), &current, elapsed) {
                        Ok(rate) => {
                            if let Some(window) = overlay.as_mut() {
                                window.set_rates(
                                    &format_rate(rate.download_bytes_per_second),
                                    &format_rate(rate.upload_bytes_per_second),
                                );
                            }
                        }
                        Err(error) => {
                            debug(&format!("tm: network rate error: {error:?}"));
                            if let Some(window) = overlay.as_mut() {
                                window.set_rates("--", "--");
                            }
                        }
                    }
                    previous = Some(current);
                }
                Err(error) => {
                    debug(&format!("tm: network sample failed: {error:?}"));
                    previous = None;
                    if let Some(window) = overlay.as_mut() {
                        window.set_rates("--", "--");
                    }
                }
            }
        }

        if last_taskbar_sync.elapsed()
            >= Duration::from_millis(taskbar_sync_interval_ms())
        {
            last_taskbar_sync = Instant::now();
            if let Some(window) = overlay.as_mut() {
                if let Err(error) = window.sync_taskbar() {
                    debug(&format!("tm: taskbar sync failed: {error:?}"));
                }
            } else {
                match OverlayWindow::create() {
                    Ok(window) => overlay = Some(window),
                    Err(error) => {
                        debug(&format!("tm: taskbar discovery failed: {error:?}"));
                    }
                }
            }
        }

        thread::sleep(Duration::from_millis(10));
    }
}
