use std::collections::HashMap;
use std::mem::{offset_of, zeroed};
use std::ptr::{null_mut, read_unaligned};
use windows_sys::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
use windows_sys::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::System::Performance::*;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{GetSystemTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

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
    before_operations: [u64; 17],
    other_operations: u64,
    bytes: [u64; 3],
}

const _: () = assert!(offset_of!(ProcessRow, name_bytes) == 56);
const _: () = assert!(offset_of!(ProcessRow, id) == 80);
const _: () = assert!(offset_of!(ProcessRow, other_operations) == 224);

pub struct Process {
    pub id: u32,
    pub file: String,
    pub other_operations: u64,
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
        found.push(Process { id: row.id as u32, file, other_operations: row.other_operations });
        if row.next == 0 {
            break;
        }
        offset += row.next as usize;
    }
    found
}

pub fn adapters() -> Option<HashMap<u64, u64>> {
    let mut table: *mut MIB_IF_TABLE2 = null_mut();
    if unsafe { GetIfTable2(&mut table) } != 0 || table.is_null() {
        return None;
    }
    let rows = unsafe { std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize) };
    let mut adapters: HashMap<u64, u64> = HashMap::new();
    for row in rows {
        let flags = row.InterfaceAndOperStatusFlags._bitfield;
        if row.OperStatus != IfOperStatusUp || flags & HARDWARE == 0 || flags & FILTER != 0 {
            continue;
        }
        let address = row.PhysicalAddress[..8].iter().fold(0, |address, byte| address << 8 | *byte as u64);
        let key = if address == 0 { unsafe { row.InterfaceLuid.Value } } else { address };
        let bytes = adapters.entry(key).or_default();
        *bytes = (*bytes).max(row.InOctets + row.OutOctets);
    }
    unsafe { FreeMibTable(table.cast()) };
    Some(adapters)
}

#[link(name = "ntdll")]
extern "system" {
    fn NtQueryInformationProcess(process: HANDLE, what: i32, out: *mut u64, size: u32, used: *mut u32) -> i32;
}

const PROCESS_ENERGY_VALUES: i32 = 76;
const NETWORK_BYTES: usize = 11;

pub fn network_bytes_of(process: u32) -> Option<u64> {
    let mut values = [0u64; 54];
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return None;
        }
        let size = size_of_val(&values) as u32;
        let status = NtQueryInformationProcess(handle, PROCESS_ENERGY_VALUES, values.as_mut_ptr(), size, null_mut());
        CloseHandle(handle);
        (status >= 0).then(|| values[NETWORK_BYTES])
    }
}

pub fn memory_used() -> f64 {
    unsafe {
        let mut memory = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..zeroed() };
        GlobalMemoryStatusEx(&mut memory);
        if memory.ullTotalPhys == 0 {
            return 0.0;
        }
        1.0 - memory.ullAvailPhys as f64 / memory.ullTotalPhys as f64
    }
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
