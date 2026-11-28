use crate::network::{
    AddressFamily, CounterSnapshot, NetworkError, RouteCandidate, select_default_interfaces,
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

fn api_error(function: &'static str, code: WIN32_ERROR) -> NetworkError {
    NetworkError::WindowsApi {
        function,
        code: code.0 as u32,
    }
}

pub fn read_default_route_counters() -> Result<CounterSnapshot, NetworkError> {
    let mut candidates = Vec::new();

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

    let mut interface_table: *mut MIB_IF_TABLE2 = ptr::null_mut();
    let interface_result = unsafe { GetIfTable2((&raw mut interface_table).cast()) };
    if interface_result != WIN32_ERROR(0) {
        return Err(api_error("GetIfTable2", interface_result));
    }

    let result = if interface_table.is_null() {
        Err(NetworkError::NoDefaultRoute)
    } else {
        unsafe {
            let table = &*interface_table;
            let rows =
                std::slice::from_raw_parts(table.Table.as_ptr(), table.NumEntries as usize);

            for candidate in &mut candidates {
                if let Some(row) = rows
                    .iter()
                    .find(|row| row.InterfaceIndex == candidate.interface_index)
                {
                    candidate.is_up = row.OperStatus.0 == IF_OPER_STATUS_UP;
                    candidate.is_loopback |= row.Type == IF_TYPE_SOFTWARE_LOOPBACK;
                }
            }

            let selected = select_default_interfaces(&candidates);
            if selected.is_empty() {
                Err(NetworkError::NoDefaultRoute)
            } else {
                let mut received_bytes = 0u64;
                let mut sent_bytes = 0u64;

                for row in rows {
                    if selected.contains(&row.InterfaceIndex) {
                        received_bytes = received_bytes.saturating_add(row.InOctets);
                        sent_bytes = sent_bytes.saturating_add(row.OutOctets);
                    }
                }

                Ok(CounterSnapshot {
                    interface_indices: selected,
                    received_bytes,
                    sent_bytes,
                })
            }
        }
    };

    if !interface_table.is_null() {
        unsafe { FreeMibTable(interface_table.cast()) };
    }

    result
}
