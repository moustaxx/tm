use crate::network::{
    AddressFamily, CounterSnapshot, NetworkError, NetworkInterface, RouteCandidate,
    select_default_interfaces,
};
use std::ptr;
use windows::Win32::Foundation::WIN32_ERROR;
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, GetIpForwardTable2, GetIpInterfaceEntry, MIB_IF_TABLE2,
    MIB_IPFORWARD_TABLE2, MIB_IPINTERFACE_ROW,
};
use windows::Win32::Networking::WinSock::ADDRESS_FAMILY;

const AF_INET: ADDRESS_FAMILY = ADDRESS_FAMILY(2);
const AF_INET6: ADDRESS_FAMILY = ADDRESS_FAMILY(23);
const IF_OPER_STATUS_UP: i32 = 1;
const IF_TYPE_SOFTWARE_LOOPBACK: u32 = 24;
const MIB_IF_ROW2_HARDWARE_INTERFACE: u8 = 1;
const MIB_IF_ROW2_FILTER_INTERFACE: u8 = 2;

struct InterfaceRow {
    index: u32,
    name: String,
    is_up: bool,
    is_loopback: bool,
    is_hardware: bool,
    is_filter: bool,
    received_bytes: u64,
    sent_bytes: u64,
}

fn api_error(function: &'static str, code: WIN32_ERROR) -> NetworkError {
    NetworkError::WindowsApi {
        function,
        code: code.0 as u32,
    }
}

pub fn list_network_interfaces() -> Result<Vec<NetworkInterface>, NetworkError> {
    Ok(read_interface_rows()?
        .into_iter()
        .filter(is_selectable_interface)
        .map(|row| NetworkInterface {
            index: row.index,
            name: row.name,
        })
        .collect())
}

fn is_selectable_interface(row: &InterfaceRow) -> bool {
    row.is_up && !row.is_loopback && row.is_hardware && !row.is_filter
}

pub fn read_network_counters(
    selected_interface: Option<u32>,
) -> Result<CounterSnapshot, NetworkError> {
    let mut candidates = Vec::new();

    if selected_interface.is_none() {
        for (family, win_family) in [
            (AddressFamily::Ipv4, AF_INET),
            (AddressFamily::Ipv6, AF_INET6),
        ] {
            let mut route_table: *mut MIB_IPFORWARD_TABLE2 = ptr::null_mut();
            let route_result =
                unsafe { GetIpForwardTable2(win_family, (&raw mut route_table).cast()) };
            if route_result != WIN32_ERROR(0) {
                return Err(api_error("GetIpForwardTable2", route_result));
            }

            if !route_table.is_null() {
                unsafe {
                    let table = &*route_table;
                    let rows =
                        std::slice::from_raw_parts(table.Table.as_ptr(), table.NumEntries as usize);

                    for row in rows {
                        if row.DestinationPrefix.PrefixLength != 0 {
                            continue;
                        }

                        let mut interface_row = MIB_IPINTERFACE_ROW {
                            Family: win_family,
                            InterfaceIndex: row.InterfaceIndex,
                            ..MIB_IPINTERFACE_ROW::default()
                        };
                        let interface_result = GetIpInterfaceEntry(&raw mut interface_row);
                        if interface_result != WIN32_ERROR(0) {
                            FreeMibTable(route_table.cast());
                            return Err(api_error("GetIpInterfaceEntry", interface_result));
                        }

                        candidates.push(RouteCandidate {
                            interface_index: row.InterfaceIndex,
                            family,
                            route_metric: row.Metric,
                            interface_metric: interface_row.Metric,
                            is_up: false,
                            is_loopback: row.Loopback,
                        });
                    }

                    FreeMibTable(route_table.cast());
                }
            }
        }
    }

    let rows = read_interface_rows()?;
    let selected = match selected_interface {
        Some(index) if rows.iter().any(|row| row.index == index) => vec![index],
        Some(index) => return Err(NetworkError::InterfaceNotFound(index)),
        None => {
            for candidate in &mut candidates {
                if let Some(row) = rows
                    .iter()
                    .find(|row| row.index == candidate.interface_index)
                {
                    candidate.is_up = row.is_up;
                    candidate.is_loopback |= row.is_loopback;
                }
            }
            select_default_interfaces(&candidates)
        }
    };

    if selected.is_empty() {
        return Err(NetworkError::NoDefaultRoute);
    }

    let mut received_bytes = 0u64;
    let mut sent_bytes = 0u64;
    for row in &rows {
        if selected.contains(&row.index) {
            received_bytes = received_bytes.saturating_add(row.received_bytes);
            sent_bytes = sent_bytes.saturating_add(row.sent_bytes);
        }
    }

    Ok(CounterSnapshot {
        interface_indices: selected,
        received_bytes,
        sent_bytes,
    })
}

fn read_interface_rows() -> Result<Vec<InterfaceRow>, NetworkError> {
    let mut interface_table: *mut MIB_IF_TABLE2 = ptr::null_mut();
    let interface_result = unsafe { GetIfTable2((&raw mut interface_table).cast()) };
    if interface_result != WIN32_ERROR(0) {
        return Err(api_error("GetIfTable2", interface_result));
    }

    if interface_table.is_null() {
        return Ok(Vec::new());
    }

    let rows = unsafe {
        let table = &*interface_table;
        std::slice::from_raw_parts(table.Table.as_ptr(), table.NumEntries as usize)
            .iter()
            .map(|row| {
                let alias_end = row
                    .Alias
                    .iter()
                    .position(|character| *character == 0)
                    .unwrap_or(row.Alias.len());
                let mut name = String::from_utf16_lossy(&row.Alias[..alias_end]);
                if name.is_empty() {
                    let description_end = row
                        .Description
                        .iter()
                        .position(|character| *character == 0)
                        .unwrap_or(row.Description.len());
                    name = String::from_utf16_lossy(&row.Description[..description_end]);
                }
                InterfaceRow {
                    index: row.InterfaceIndex,
                    name: if name.is_empty() {
                        format!("Interface {}", row.InterfaceIndex)
                    } else {
                        name
                    },
                    is_up: row.OperStatus.0 == IF_OPER_STATUS_UP,
                    is_loopback: row.Type == IF_TYPE_SOFTWARE_LOOPBACK,
                    is_hardware: row.InterfaceAndOperStatusFlags._bitfield
                        & MIB_IF_ROW2_HARDWARE_INTERFACE
                        != 0,
                    is_filter: row.InterfaceAndOperStatusFlags._bitfield
                        & MIB_IF_ROW2_FILTER_INTERFACE
                        != 0,
                    received_bytes: row.InOctets,
                    sent_bytes: row.OutOctets,
                }
            })
            .collect()
    };
    unsafe { FreeMibTable(interface_table.cast()) };
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interface(
        is_up: bool,
        is_loopback: bool,
        is_hardware: bool,
        is_filter: bool,
    ) -> InterfaceRow {
        InterfaceRow {
            index: 1,
            name: "test".to_owned(),
            is_up,
            is_loopback,
            is_hardware,
            is_filter,
            received_bytes: 0,
            sent_bytes: 0,
        }
    }

    #[test]
    fn only_active_hardware_interfaces_are_selectable() {
        assert!(is_selectable_interface(&interface(
            true, false, true, false
        )));
        assert!(!is_selectable_interface(&interface(
            false, false, true, false
        )));
        assert!(!is_selectable_interface(&interface(
            true, true, true, false
        )));
        assert!(!is_selectable_interface(&interface(
            true, false, false, false
        )));
        assert!(!is_selectable_interface(&interface(
            true, false, true, true
        )));
    }
}
