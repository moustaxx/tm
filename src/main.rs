#![cfg_attr(not(test), windows_subsystem = "windows")]

use std::thread;
use std::time::{Duration, Instant};
use tm::{
    context_menu::MenuAction,
    display::{SpeedUnit, format_rate_with_unit},
    network::calculate_rate,
    settings::{
        OverlayFont, load_hide_when_idle, load_network_interface, load_overlay_font,
        load_overlay_movement_locked, load_overlay_position, load_poll_interval_ms,
        load_speed_unit, save_hide_when_idle, save_network_interface, save_overlay_font,
        save_overlay_movement_locked, save_overlay_position, save_poll_interval_ms,
        save_speed_unit,
    },
    taskbar::{
        OverlayWindow, WM_OVERLAY_CONTEXT_MENU, WM_OVERLAY_DRAG_MOVED, WM_OVERLAY_DRAG_STARTED,
        WM_OVERLAY_POSITION_CHANGED, taskbar_sync_interval_ms,
    },
    windows_network::{list_network_interfaces, read_network_counters},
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

fn update_manual_position_setting(manual_position: &mut Option<u16>, window: &OverlayWindow) {
    let updated_position = window.saved_manual_position();
    if updated_position == *manual_position {
        return;
    }

    *manual_position = updated_position;
    if let Some(position) = updated_position
        && let Err(error) = save_overlay_position(Some(position))
    {
        debug(&format!("tm: overlay position save failed: {error:?}"));
    }
}

fn main() {
    let mut current_unit = match load_speed_unit() {
        Ok(unit) => unit,
        Err(error) => {
            debug(&format!("tm: speed unit load failed: {error:?}"));
            SpeedUnit::Auto
        }
    };
    let mut current_font = match load_overlay_font() {
        Ok(font) => font,
        Err(error) => {
            debug(&format!("tm: overlay font load failed: {error:?}"));
            OverlayFont::default()
        }
    };
    let mut poll_interval_ms = match load_poll_interval_ms() {
        Ok(interval_ms) => interval_ms,
        Err(error) => {
            debug(&format!("tm: polling interval load failed: {error:?}"));
            1000
        }
    };
    let mut current_interface = match load_network_interface() {
        Ok(interface) => interface,
        Err(error) => {
            debug(&format!("tm: network interface load failed: {error:?}"));
            None
        }
    };
    let mut manual_position = match load_overlay_position() {
        Ok(position) => position,
        Err(error) => {
            debug(&format!("tm: overlay position load failed: {error:?}"));
            None
        }
    };
    let mut hide_when_idle = match load_hide_when_idle() {
        Ok(hide_when_idle) => hide_when_idle,
        Err(error) => {
            debug(&format!(
                "tm: idle visibility setting load failed: {error:?}"
            ));
            false
        }
    };
    let mut overlay_movement_locked = match load_overlay_movement_locked() {
        Ok(locked) => locked,
        Err(error) => {
            debug(&format!("tm: overlay movement lock load failed: {error:?}"));
            false
        }
    };
    let mut overlay =
        match OverlayWindow::create(manual_position, overlay_movement_locked, &current_font) {
            Ok(window) => {
                update_manual_position_setting(&mut manual_position, &window);
                Some(window)
            }
            Err(error) => {
                debug(&format!("tm: taskbar lookup failed: {error:?}"));
                None
            }
        };
    let mut previous = None;
    let mut latest_rates: Option<(f64, f64)> = None;
    let mut traffic_active = true;
    if let Some(window) = overlay.as_mut() {
        window.set_hide_when_idle(hide_when_idle);
        window.set_traffic_active(traffic_active);
    }
    let mut last_sample = Instant::now();
    let mut last_taskbar_sync = Instant::now();

    loop {
        let mut message = std::mem::MaybeUninit::<Msg>::uninit();
        while unsafe { PeekMessageW(message.as_mut_ptr(), 0, 0, 0, PM_REMOVE) } != 0 {
            let message = unsafe { message.assume_init_read() };
            if message.message == WM_QUIT {
                return;
            }
            if message.message == WM_OVERLAY_CONTEXT_MENU {
                if let Some(window) = overlay.as_mut() {
                    let interfaces = match list_network_interfaces() {
                        Ok(interfaces) => interfaces,
                        Err(error) => {
                            debug(&format!("tm: network interface listing failed: {error:?}"));
                            Vec::new()
                        }
                    };
                    match window.show_context_menu(
                        current_unit,
                        poll_interval_ms,
                        current_interface,
                        hide_when_idle,
                        &interfaces,
                    ) {
                        Some(MenuAction::Exit) => return,
                        Some(MenuAction::SelectSpeedUnit(unit)) => {
                            current_unit = unit;
                            if let Err(error) = save_speed_unit(current_unit) {
                                debug(&format!("tm: speed unit save failed: {error:?}"));
                            }
                            if let Some((download, upload)) = latest_rates {
                                window.set_rates(
                                    &format_rate_with_unit(download, current_unit),
                                    &format_rate_with_unit(upload, current_unit),
                                );
                            } else {
                                window.set_rates("--", "--");
                            }
                        }
                        Some(MenuAction::ChooseFont) => match window.choose_font(&current_font) {
                            Ok(Some(font)) => {
                                current_font = font;
                                if let Err(error) = save_overlay_font(&current_font) {
                                    debug(&format!("tm: overlay font save failed: {error:?}"));
                                }
                                if let Err(error) = window.set_font(&current_font) {
                                    debug(&format!("tm: overlay font update failed: {error:?}"));
                                }
                            }
                            Ok(None) => {}
                            Err(error) => {
                                debug(&format!("tm: font picker failed: {error:?}"));
                            }
                        },
                        Some(MenuAction::SelectPollInterval(interval_ms)) => {
                            poll_interval_ms = interval_ms;
                            last_sample = Instant::now();
                            if let Err(error) = save_poll_interval_ms(interval_ms) {
                                debug(&format!("tm: polling interval save failed: {error:?}"));
                            }
                        }
                        Some(MenuAction::SelectInterface(interface)) => {
                            current_interface = interface;
                            previous = None;
                            latest_rates = None;
                            traffic_active = true;
                            last_sample = Instant::now();
                            if let Err(error) = save_network_interface(current_interface) {
                                debug(&format!("tm: network interface save failed: {error:?}"));
                            }
                            if let Some(window) = overlay.as_mut() {
                                window.set_rates("--", "--");
                                window.set_traffic_active(traffic_active);
                            }
                        }
                        Some(MenuAction::ToggleAutomaticPosition) => {
                            if manual_position.is_some() {
                                manual_position = None;
                                window.use_automatic_position();
                                if let Err(error) = save_overlay_position(None) {
                                    debug(&format!("tm: overlay position save failed: {error:?}"));
                                }
                            } else {
                                match window.set_manual_position_from_window() {
                                    Ok(position) => {
                                        manual_position = Some(position);
                                        if let Err(error) = save_overlay_position(Some(position)) {
                                            debug(&format!(
                                                "tm: overlay position save failed: {error:?}"
                                            ));
                                        }
                                    }
                                    Err(error) => {
                                        debug(&format!(
                                            "tm: overlay position update failed: {error:?}"
                                        ));
                                    }
                                }
                            }
                        }
                        Some(MenuAction::ToggleHideWhenIdle) => {
                            hide_when_idle = !hide_when_idle;
                            if let Err(error) = save_hide_when_idle(hide_when_idle) {
                                debug(&format!(
                                    "tm: idle visibility setting save failed: {error:?}"
                                ));
                            }
                            window.set_hide_when_idle(hide_when_idle);
                        }
                        Some(MenuAction::ToggleOverlayMovementLock) => {
                            overlay_movement_locked = !overlay_movement_locked;
                            if let Err(error) =
                                save_overlay_movement_locked(overlay_movement_locked)
                            {
                                debug(&format!("tm: overlay movement lock save failed: {error:?}"));
                            }
                            window.set_overlay_movement_locked(overlay_movement_locked);
                        }
                        None => {}
                    }
                }
                continue;
            }
            if matches!(
                message.message,
                WM_OVERLAY_DRAG_STARTED | WM_OVERLAY_DRAG_MOVED | WM_OVERLAY_POSITION_CHANGED
            ) {
                if let Some(window) = overlay.as_mut() {
                    match window.set_manual_position_from_window() {
                        Ok(position) => {
                            manual_position = Some(position);
                            if message.message == WM_OVERLAY_POSITION_CHANGED
                                && let Err(error) = save_overlay_position(Some(position))
                            {
                                debug(&format!("tm: overlay position save failed: {error:?}"));
                            }
                        }
                        Err(error) => {
                            debug(&format!("tm: overlay position update failed: {error:?}"));
                        }
                    }
                }
                continue;
            }
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }

        if last_sample.elapsed() >= Duration::from_millis(poll_interval_ms) {
            let elapsed = last_sample.elapsed();
            last_sample = Instant::now();

            match read_network_counters(current_interface) {
                Ok(current) => {
                    let has_baseline = previous.is_some();
                    match calculate_rate(previous.as_ref(), &current, elapsed) {
                        Ok(rate) => {
                            traffic_active = !has_baseline
                                || rate.download_bytes_per_second > 0.0
                                || rate.upload_bytes_per_second > 0.0;
                            latest_rates = Some((
                                rate.download_bytes_per_second,
                                rate.upload_bytes_per_second,
                            ));
                            if let Some(window) = overlay.as_mut() {
                                window.set_traffic_active(traffic_active);
                                window.set_rates(
                                    &format_rate_with_unit(
                                        rate.download_bytes_per_second,
                                        current_unit,
                                    ),
                                    &format_rate_with_unit(
                                        rate.upload_bytes_per_second,
                                        current_unit,
                                    ),
                                );
                            }
                        }
                        Err(error) => {
                            debug(&format!("tm: network rate error: {error:?}"));
                            latest_rates = None;
                            traffic_active = true;
                            if let Some(window) = overlay.as_mut() {
                                window.set_traffic_active(traffic_active);
                                window.set_rates("--", "--");
                            }
                        }
                    }
                    previous = Some(current);
                }
                Err(error) => {
                    debug(&format!("tm: network sample failed: {error:?}"));
                    previous = None;
                    latest_rates = None;
                    traffic_active = true;
                    if let Some(window) = overlay.as_mut() {
                        window.set_traffic_active(traffic_active);
                        window.set_rates("--", "--");
                    }
                }
            }
        }

        if last_taskbar_sync.elapsed() >= Duration::from_millis(taskbar_sync_interval_ms()) {
            last_taskbar_sync = Instant::now();
            if let Some(window) = overlay.as_mut() {
                if let Err(error) = window.sync_taskbar() {
                    debug(&format!("tm: taskbar sync failed: {error:?}"));
                }
            } else {
                match OverlayWindow::create(manual_position, overlay_movement_locked, &current_font)
                {
                    Ok(mut window) => {
                        update_manual_position_setting(&mut manual_position, &window);
                        window.set_hide_when_idle(hide_when_idle);
                        window.set_traffic_active(traffic_active);
                        overlay = Some(window);
                    }
                    Err(error) => {
                        debug(&format!("tm: taskbar discovery failed: {error:?}"));
                    }
                }
            }
        }

        thread::sleep(Duration::from_millis(10));
    }
}
