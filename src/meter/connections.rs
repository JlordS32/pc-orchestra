use std::collections::HashSet;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows_sys::Win32::NetworkManagement::IpHelper::*;
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};

const ESTABLISHED: u32 = MIB_TCP_STATE_ESTAB as u32;
const LOOPBACK_V6: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

fn is_loopback_v4(address: u32) -> bool {
    address.to_ne_bytes()[0] == 127
}

fn table<Row: Copy>(read: impl Fn(*mut c_void, *mut u32) -> u32) -> Vec<Row> {
    let mut size = 0;
    read(null_mut(), &mut size);
    let mut buffer: Vec<u64> = vec![0; size as usize / 8 + 512];
    size = (buffer.len() * 8) as u32;
    if read(buffer.as_mut_ptr().cast(), &mut size) != 0 {
        return Vec::new();
    }
    let start = buffer.as_ptr().cast::<u8>();
    let first = size_of::<u32>().next_multiple_of(align_of::<Row>());
    let room = (buffer.len() * 8 - first) / size_of::<Row>();
    let count = unsafe { *start.cast::<u32>() } as usize;
    (0..count.min(room))
        .map(|index| unsafe { start.add(first + index * size_of::<Row>()).cast::<Row>().read_unaligned() })
        .collect()
}

fn tcp<Row: Copy>(family: u16) -> Vec<Row> {
    table(|buffer, size| unsafe {
        GetExtendedTcpTable(buffer, size, 0, family as u32, TCP_TABLE_OWNER_PID_CONNECTIONS, 0)
    })
}

fn udp<Row: Copy>(family: u16) -> Vec<Row> {
    table(|buffer, size| unsafe { GetExtendedUdpTable(buffer, size, 0, family as u32, UDP_TABLE_OWNER_PID, 0) })
}

pub fn processes_online() -> HashSet<u32> {
    let mut online = HashSet::new();
    for row in tcp::<MIB_TCPROW_OWNER_PID>(AF_INET) {
        if row.dwState == ESTABLISHED && !is_loopback_v4(row.dwRemoteAddr) {
            online.insert(row.dwOwningPid);
        }
    }
    for row in tcp::<MIB_TCP6ROW_OWNER_PID>(AF_INET6) {
        if row.dwState == ESTABLISHED && row.ucRemoteAddr != LOOPBACK_V6 {
            online.insert(row.dwOwningPid);
        }
    }
    for row in udp::<MIB_UDPROW_OWNER_PID>(AF_INET) {
        if !is_loopback_v4(row.dwLocalAddr) {
            online.insert(row.dwOwningPid);
        }
    }
    for row in udp::<MIB_UDP6ROW_OWNER_PID>(AF_INET6) {
        if row.ucLocalAddr != LOOPBACK_V6 {
            online.insert(row.dwOwningPid);
        }
    }
    online
}
