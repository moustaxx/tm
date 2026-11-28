use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterSnapshot {
    pub interface_indices: Vec<u32>,
    pub received_bytes: u64,
    pub sent_bytes: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RateSample {
    pub download_bytes_per_second: f64,
    pub upload_bytes_per_second: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateError {
    ZeroElapsed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressFamily {
    Ipv4,
    Ipv6,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteCandidate {
    pub interface_index: u32,
    pub family: AddressFamily,
    pub route_metric: u32,
    pub interface_metric: u32,
    pub is_up: bool,
    pub is_loopback: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworkError {
    NoDefaultRoute,
    WindowsApi {
        function: &'static str,
        code: u32,
    },
}

pub fn select_default_interfaces(candidates: &[RouteCandidate]) -> Vec<u32> {
    let mut selected = Vec::new();

    for family in [AddressFamily::Ipv4, AddressFamily::Ipv6] {
        let mut usable = candidates
            .iter()
            .filter(|candidate| {
                candidate.family == family
                    && candidate.is_up
                    && !candidate.is_loopback
            })
            .collect::<Vec<_>>();

        usable.sort_by_key(|candidate| {
            (
                candidate.route_metric.saturating_add(candidate.interface_metric),
                candidate.interface_index,
            )
        });

        if let Some(candidate) = usable.first()
            && !selected.contains(&candidate.interface_index)
        {
            selected.push(candidate.interface_index);
        }
    }

    selected
}

pub fn calculate_rate(
    previous: Option<&CounterSnapshot>,
    current: &CounterSnapshot,
    elapsed: Duration,
) -> Result<RateSample, RateError> {
    let elapsed_secs = elapsed.as_secs_f64();
    if elapsed_secs == 0.0 {
        return Err(RateError::ZeroElapsed);
    }

    let mut current_indices = current.interface_indices.clone();
    current_indices.sort_unstable();
    current_indices.dedup();

    let Some(previous) = previous else {
        return Ok(RateSample {
            download_bytes_per_second: 0.0,
            upload_bytes_per_second: 0.0,
        });
    };

    let mut previous_indices = previous.interface_indices.clone();
    previous_indices.sort_unstable();
    previous_indices.dedup();

    if previous_indices != current_indices
        || current.received_bytes < previous.received_bytes
        || current.sent_bytes < previous.sent_bytes
    {
        return Ok(RateSample {
            download_bytes_per_second: 0.0,
            upload_bytes_per_second: 0.0,
        });
    }

    Ok(RateSample {
        download_bytes_per_second: (current.received_bytes - previous.received_bytes) as f64
            / elapsed_secs,
        upload_bytes_per_second: (current.sent_bytes - previous.sent_bytes) as f64 / elapsed_secs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(indices: &[u32], received: u64, sent: u64) -> CounterSnapshot {
        CounterSnapshot {
            interface_indices: indices.to_vec(),
            received_bytes: received,
            sent_bytes: sent,
        }
    }

    #[test]
    fn first_sample_is_zero() {
        let current = snapshot(&[1], 100, 50);
        assert_eq!(
            calculate_rate(None, &current, Duration::from_secs(1)).unwrap(),
            RateSample {
                download_bytes_per_second: 0.0,
                upload_bytes_per_second: 0.0,
            }
        );
    }

    #[test]
    fn one_second_byte_deltas_are_rates() {
        let previous = snapshot(&[1], 100, 50);
        let current = snapshot(&[1], 356, 178);
        assert_eq!(
            calculate_rate(Some(&previous), &current, Duration::from_secs(1)).unwrap(),
            RateSample {
                download_bytes_per_second: 256.0,
                upload_bytes_per_second: 128.0,
            }
        );
    }

    #[test]
    fn changed_interface_sets_reset_the_baseline() {
        let previous = snapshot(&[1], 100, 50);
        let current = snapshot(&[2], 1000, 500);
        assert_eq!(
            calculate_rate(Some(&previous), &current, Duration::from_secs(1)).unwrap(),
            RateSample {
                download_bytes_per_second: 0.0,
                upload_bytes_per_second: 0.0,
            }
        );
    }

    #[test]
    fn decreased_counters_reset_the_baseline() {
        let previous = snapshot(&[1], 100, 50);
        let current = snapshot(&[1], 80, 40);
        assert_eq!(
            calculate_rate(Some(&previous), &current, Duration::from_secs(1)).unwrap(),
            RateSample {
                download_bytes_per_second: 0.0,
                upload_bytes_per_second: 0.0,
            }
        );
    }

    #[test]
    fn zero_elapsed_time_is_an_error() {
        let previous = snapshot(&[1], 100, 50);
        let current = snapshot(&[1], 200, 100);
        assert_eq!(
            calculate_rate(Some(&previous), &current, Duration::ZERO),
            Err(RateError::ZeroElapsed)
        );
    }

    #[test]
    fn selects_lowest_metric_for_each_family() {
        let candidates = [
            RouteCandidate {
                interface_index: 10,
                family: AddressFamily::Ipv4,
                route_metric: 10,
                interface_metric: 5,
                is_up: true,
                is_loopback: false,
            },
            RouteCandidate {
                interface_index: 11,
                family: AddressFamily::Ipv4,
                route_metric: 5,
                interface_metric: 5,
                is_up: true,
                is_loopback: false,
            },
            RouteCandidate {
                interface_index: 20,
                family: AddressFamily::Ipv6,
                route_metric: 4,
                interface_metric: 6,
                is_up: true,
                is_loopback: false,
            },
        ];
        assert_eq!(select_default_interfaces(&candidates), vec![11, 20]);
    }

    #[test]
    fn ignores_down_and_loopback_interfaces() {
        let candidates = [
            RouteCandidate {
                interface_index: 1,
                family: AddressFamily::Ipv4,
                route_metric: 1,
                interface_metric: 1,
                is_up: false,
                is_loopback: false,
            },
            RouteCandidate {
                interface_index: 2,
                family: AddressFamily::Ipv4,
                route_metric: 1,
                interface_metric: 1,
                is_up: true,
                is_loopback: true,
            },
            RouteCandidate {
                interface_index: 3,
                family: AddressFamily::Ipv4,
                route_metric: 2,
                interface_metric: 2,
                is_up: true,
                is_loopback: false,
            },
        ];
        assert_eq!(select_default_interfaces(&candidates), vec![3]);
    }

    #[test]
    fn deduplicates_interfaces_and_breaks_ties_by_index() {
        let candidates = [
            RouteCandidate {
                interface_index: 7,
                family: AddressFamily::Ipv4,
                route_metric: 5,
                interface_metric: 5,
                is_up: true,
                is_loopback: false,
            },
            RouteCandidate {
                interface_index: 3,
                family: AddressFamily::Ipv4,
                route_metric: 5,
                interface_metric: 5,
                is_up: true,
                is_loopback: false,
            },
            RouteCandidate {
                interface_index: 3,
                family: AddressFamily::Ipv6,
                route_metric: 5,
                interface_metric: 5,
                is_up: true,
                is_loopback: false,
            },
            RouteCandidate {
                interface_index: 8,
                family: AddressFamily::Ipv6,
                route_metric: 7,
                interface_metric: 3,
                is_up: true,
                is_loopback: false,
            },
        ];
        assert_eq!(select_default_interfaces(&candidates), vec![3]);
    }
}
