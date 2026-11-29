use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterSnapshot {
    pub interface_indices: Vec<u32>,
    pub received_bytes: u64,
    pub sent_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkInterface {
    pub index: u32,
    pub name: String,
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
    InterfaceNotFound(u32),
    WindowsApi { function: &'static str, code: u32 },
}

pub fn select_default_interfaces(candidates: &[RouteCandidate]) -> Vec<u32> {
    let mut selected = Vec::new();

    for family in [AddressFamily::Ipv4, AddressFamily::Ipv6] {
        let mut usable = candidates
            .iter()
            .filter(|candidate| {
                candidate.family == family && candidate.is_up && !candidate.is_loopback
            })
            .collect::<Vec<_>>();

        usable.sort_by_key(|candidate| {
            (
                candidate
                    .route_metric
                    .saturating_add(candidate.interface_metric),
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
#[path = "network_tests.rs"]
mod tests;
