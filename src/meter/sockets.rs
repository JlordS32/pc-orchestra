use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const DUMP_SOCKETS: u16 = 20;
const WANT_TCP_INFO: u8 = 1 << 1;
const TCP_INFO: u16 = 2;
const ESTABLISHED: u32 = 1 << 1;
const HEADER: usize = 16;
const REQUEST: usize = HEADER + 56;
const MESSAGE: usize = 72;
const REMOTE_ADDRESS: usize = 24;
const SOCKET_NUMBER: usize = 68;
const BYTES_SENT: usize = 120;
const BYTES_RECEIVED: usize = 128;

pub struct Connection {
    pub socket: u64,
    pub remote: IpAddr,
    pub bytes: u64,
}

pub fn connections() -> HashMap<u64, u64> {
    let outside = |connection: &Connection| !connection.remote.to_canonical().is_loopback();
    all_connections().into_iter().filter(outside).map(|connection| (connection.socket, connection.bytes)).collect()
}

pub fn all_connections() -> Vec<Connection> {
    [libc::AF_INET, libc::AF_INET6].into_iter().flat_map(|family| dump(family).unwrap_or_default()).collect()
}

fn dump(family: i32) -> Option<Vec<Connection>> {
    let mut request = [0u8; REQUEST];
    request[0..4].copy_from_slice(&(REQUEST as u32).to_ne_bytes());
    request[4..6].copy_from_slice(&DUMP_SOCKETS.to_ne_bytes());
    request[6..8].copy_from_slice(&((libc::NLM_F_REQUEST | libc::NLM_F_DUMP) as u16).to_ne_bytes());
    request[HEADER] = family as u8;
    request[HEADER + 1] = libc::IPPROTO_TCP as u8;
    request[HEADER + 2] = WANT_TCP_INFO;
    request[HEADER + 4..HEADER + 8].copy_from_slice(&ESTABLISHED.to_ne_bytes());

    let mut found = Vec::new();
    unsafe {
        let line = libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, libc::NETLINK_SOCK_DIAG);
        if line < 0 {
            return None;
        }
        let patience = libc::timeval { tv_sec: 0, tv_usec: 200_000 };
        let size = size_of::<libc::timeval>() as u32;
        libc::setsockopt(line, libc::SOL_SOCKET, libc::SO_RCVTIMEO, (&raw const patience).cast(), size);
        if libc::send(line, request.as_ptr().cast(), REQUEST, 0) == REQUEST as isize {
            let mut buffer = vec![0u8; 64 * 1024];
            loop {
                let length = libc::recv(line, buffer.as_mut_ptr().cast(), buffer.len(), 0);
                if length <= 0 || !read_messages(&buffer[..length as usize], &mut found) {
                    break;
                }
            }
        }
        libc::close(line);
    }
    Some(found)
}

fn number<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at + N)?.try_into().ok()
}

fn read_messages(mut bytes: &[u8], found: &mut Vec<Connection>) -> bool {
    while let (Some(length), Some(kind)) =
        (number(bytes, 0).map(u32::from_ne_bytes), number(bytes, 4).map(u16::from_ne_bytes))
    {
        let length = length as usize;
        if kind != DUMP_SOCKETS || length < HEADER || length > bytes.len() {
            return false;
        }
        found.extend(read_connection(&bytes[HEADER..length]));
        bytes = &bytes[length.next_multiple_of(4).min(bytes.len())..];
    }
    true
}

fn read_connection(message: &[u8]) -> Option<Connection> {
    let remote = if message.first()? == &(libc::AF_INET as u8) {
        IpAddr::V4(Ipv4Addr::from(number::<4>(message, REMOTE_ADDRESS)?))
    } else {
        IpAddr::V6(Ipv6Addr::from(number::<16>(message, REMOTE_ADDRESS)?))
    };
    let socket = u32::from_ne_bytes(number(message, SOCKET_NUMBER)?) as u64;
    let mut details = message.get(MESSAGE..)?;
    loop {
        let length = u16::from_ne_bytes(number(details, 0)?) as usize;
        let kind = u16::from_ne_bytes(number(details, 2)?);
        if length < 4 {
            return None;
        }
        if kind == TCP_INFO {
            let info = details.get(4..length)?;
            let sent = u64::from_ne_bytes(number(info, BYTES_SENT)?);
            let received = u64::from_ne_bytes(number(info, BYTES_RECEIVED)?);
            return Some(Connection { socket, remote, bytes: sent + received });
        }
        details = details.get(length.next_multiple_of(4)..)?;
    }
}
