use std::mem::{offset_of, zeroed};
use std::ptr::{null_mut, read_unaligned};
use windows_sys::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::System::Performance::*;
use windows_sys::Win32::System::Threading::GetSystemTimes;

const TOO_SMALL: i32 = 0xC000_0004_u32 as i32;
const HARDWARE: u8 = 1;
const FILTER: u8 = 2;

#[repr(C)]
struct ProcessRow {
    next: u32,
    threads: u32,
    before_name: [u64; 6],
    name_bytes: u16,
    name_capacity: u16,
    name: *const u16,
    priority: i32,
    id: usize,
    before_traffic: [u64; 20],
    other_bytes: u64,
}

const _: () = assert!(offset_of!(ProcessRow, name_bytes) == 56);
const _: () = assert!(offset_of!(ProcessRow, id) == 80);
const _: () = assert!(offset_of!(ProcessRow, other_bytes) == 248);

pub struct Process {
    pub id: u32,
    pub file: String,
    pub other_bytes: u64,
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn processes() -> Vec<Process> {
    let mut buffer: Vec<u64> = vec![0; 128 * 1024];
    loop {
        let size = (buffer.len() * 8) as u32;
        let status =
            unsafe { NtQuerySystemInformation(SystemProcessInformation, buffer.as_mut_ptr().cast(), size, null_mut()) };
        if status == TOO_SMALL && buffer.len() < 16 * 1024 * 1024 {
            buffer.resize(buffer.len() * 2, 0);
            continue;
        }
        return if status >= 0 { read_processes(&buffer) } else { Vec::new() };
    }
}

fn read_processes(buffer: &[u64]) -> Vec<Process> {
    let start = buffer.as_ptr().cast::<u8>();
    let end = buffer.len() * 8;
    let mut found = Vec::new();
    let mut offset = 0;
    while offset + size_of::<ProcessRow>() <= end {
        let row = unsafe { read_unaligned(start.add(offset).cast::<ProcessRow>()) };
        let file = if row.name.is_null() {
            String::new()
        } else {
            String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(row.name, row.name_bytes as usize / 2) })
        };
        found.push(Process { id: row.id as u32, file, other_bytes: row.other_bytes });
        if row.next == 0 {
            break;
        }
        offset += row.next as usize;
    }
    found
}

pub fn network_bytes() -> u64 {
    let mut table: *mut MIB_IF_TABLE2 = null_mut();
    if unsafe { GetIfTable2(&mut table) } != 0 || table.is_null() {
        return 0;
    }
    let rows = unsafe { std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize) };
    let bytes = rows
        .iter()
        .filter(|row| {
            let flags = row.InterfaceAndOperStatusFlags._bitfield;
            row.OperStatus == IfOperStatusUp && flags & HARDWARE != 0 && flags & FILTER == 0
        })
        .map(|row| row.InOctets + row.OutOctets)
        .sum();
    unsafe { FreeMibTable(table.cast()) };
    bytes
}

pub struct ProcessorClock {
    idle: u64,
    total: u64,
}

impl ProcessorClock {
    pub fn new() -> Self {
        let (idle, total) = Self::now();
        ProcessorClock { idle, total }
    }

    fn now() -> (u64, u64) {
        let mut times: [FILETIME; 3] = unsafe { zeroed() };
        let [idle, kernel, user] = &mut times;
        unsafe { GetSystemTimes(idle, kernel, user) };
        let ticks = |time: &FILETIME| (time.dwHighDateTime as u64) << 32 | time.dwLowDateTime as u64;
        (ticks(&times[0]), ticks(&times[1]) + ticks(&times[2]))
    }

    pub fn read(&mut self) -> f64 {
        let (idle, total) = Self::now();
        let passed = total.saturating_sub(self.total);
        let rested = idle.saturating_sub(self.idle);
        (self.idle, self.total) = (idle, total);
        if passed == 0 {
            return 0.0;
        }
        (1.0 - rested as f64 / passed as f64).clamp(0.0, 1.0)
    }
}

pub struct DiskCounter {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}

unsafe impl Send for DiskCounter {}

impl DiskCounter {
    pub fn open() -> Option<Self> {
        let mut disk = DiskCounter { query: unsafe { zeroed() }, counter: unsafe { zeroed() } };
        let path = wide(r"\PhysicalDisk(_Total)\Disk Bytes/sec");
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut disk.query) != 0 {
                std::mem::forget(disk);
                return None;
            }
            if PdhAddEnglishCounterW(disk.query, path.as_ptr(), 0, &mut disk.counter) != 0 {
                return None;
            }
            PdhCollectQueryData(disk.query);
        }
        Some(disk)
    }

    pub fn read(&self) -> f64 {
        unsafe {
            let mut value: PDH_FMT_COUNTERVALUE = zeroed();
            let read = PdhCollectQueryData(self.query) == 0
                && PdhGetFormattedCounterValue(self.counter, PDH_FMT_DOUBLE, null_mut(), &mut value) == 0;
            if read {
                value.Anonymous.doubleValue
            } else {
                0.0
            }
        }
    }
}

impl Drop for DiskCounter {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}
