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
