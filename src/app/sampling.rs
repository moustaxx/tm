use super::*;
use tm::display::format_rate_with_unit;
use tm::network::calculate_rate;
use tm::windows_network::read_network_counters;

impl App {
    pub(super) fn sample_network(&mut self) {
        let elapsed = self.last_sample.elapsed();
        self.last_sample = Instant::now();

        match read_network_counters(self.current_interface) {
            Ok(current) => {
                let has_baseline = self.previous.is_some();
                match calculate_rate(self.previous.as_ref(), &current, elapsed) {
                    Ok(rate) => {
                        self.traffic_active = !has_baseline
                            || rate.download_bytes_per_second > 0.0
                            || rate.upload_bytes_per_second > 0.0;
                        self.latest_rates =
                            Some((rate.download_bytes_per_second, rate.upload_bytes_per_second));
                        if let Some(window) = self.overlay.as_mut() {
                            window.set_traffic_active(self.traffic_active);
                            window.set_rates(
                                &format_rate_with_unit(
                                    rate.download_bytes_per_second,
                                    self.current_unit,
                                ),
                                &format_rate_with_unit(
                                    rate.upload_bytes_per_second,
                                    self.current_unit,
                                ),
                            );
                        }
                    }
                    Err(error) => {
                        debug(&format!("tm: network rate error: {error:?}"));
                        self.latest_rates = None;
                        self.traffic_active = true;
                        if let Some(window) = self.overlay.as_mut() {
                            window.set_traffic_active(self.traffic_active);
                            window.set_rates("--", "--");
                        }
                    }
                }
                self.previous = Some(current);
            }
            Err(error) => {
                debug(&format!("tm: network sample failed: {error:?}"));
                self.previous = None;
                self.latest_rates = None;
                self.traffic_active = true;
                if let Some(window) = self.overlay.as_mut() {
                    window.set_traffic_active(self.traffic_active);
                    window.set_rates("--", "--");
                }
            }
        }
    }

    pub(super) fn sync_taskbar(&mut self) {
        self.last_taskbar_sync = Instant::now();
        if let Some(window) = self.overlay.as_mut() {
            if let Err(error) = window.sync_taskbar() {
                debug(&format!("tm: taskbar sync failed: {error:?}"));
            }
            return;
        }

        match OverlayWindow::create(
            self.manual_position,
            self.overlay_movement_locked,
            &self.current_font,
        ) {
            Ok(mut window) => {
                update_manual_position_setting(&mut self.manual_position, &window);
                window.set_hide_when_idle(self.hide_when_idle);
                window.set_traffic_active(self.traffic_active);
                self.overlay = Some(window);
            }
            Err(error) => {
                debug(&format!("tm: taskbar discovery failed: {error:?}"));
            }
        }
    }
}
