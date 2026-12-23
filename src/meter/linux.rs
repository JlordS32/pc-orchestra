use super::sockets;
use super::traffic::{Counters, Traffic};
use crate::activity::Activity;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

const EVERYTHING_ELSE: &str = "System";
const BYTES_PER_SECTOR: u64 = 512;
const READINGS_PER_OWNER_CHECK: u32 = 5;

pub struct Meter {
    clock: Instant,
    processor: (u64, u64),
    disks: Counters<u64>,
    adapters: Counters<u64>,
    connections: Counters<u64>,
    owners: HashMap<u64, String>,
    traffic: Traffic,
    readings: u32,
}

impl Meter {
    pub fn new() -> Self {
        let mut meter = Meter {
            clock: Instant::now(),
            processor: processor_ticks(),
            disks: Counters::new(),
            adapters: Counters::new(),
            connections: Counters::new(),
            owners: HashMap::new(),
            traffic: Traffic::default(),
            readings: 0,
        };
        meter.read();
        meter
    }

    pub fn read(&mut self) -> Activity {
        let seconds = self.clock.elapsed().as_secs_f64();
        self.clock = Instant::now();
        let disk: u64 = self.disks.moved(disk_bytes(), false).iter().map(|(_, bytes)| bytes).sum();
        let total = self.adapters.moved(adapter_bytes(), false).iter().map(|(_, bytes)| bytes).sum();
        let mut connections = sockets::connections();
        if self.readings.is_multiple_of(READINGS_PER_OWNER_CHECK)
            && connections.keys().any(|socket| !self.owners.contains_key(socket))
        {
            self.owners = socket_owners();
        }
        self.readings = self.readings.wrapping_add(1);
        connections.retain(|socket, _| self.owners.contains_key(socket));
        let moved = self.connections.moved(connections, true);
        let apps = moved.into_iter().filter_map(|(socket, bytes)| Some((self.owners.get(&socket)?.clone(), bytes)));
        self.traffic.add(seconds, total, apps.collect());

        let (busy, all) = processor_ticks();
        let passed = all.saturating_sub(self.processor.1).max(1);
        let worked = busy.saturating_sub(self.processor.0);
        self.processor = (busy, all);
        Activity {
            processor: worked as f64 / passed as f64,
            memory: memory_used(),
            disk_bytes_per_second: disk as f64 / seconds.max(0.001),
            apps: self.traffic.apps(true, EVERYTHING_ELSE),
        }
    }
}

fn numbers(text: &str) -> Vec<u64> {
    text.split_whitespace().filter_map(|word| word.parse().ok()).collect()
}

fn processor_ticks() -> (u64, u64) {
    let text = fs::read_to_string("/proc/stat").unwrap_or_default();
    let ticks = numbers(text.lines().next().unwrap_or_default());
    let all = ticks.iter().take(8).sum::<u64>();
    let idle = ticks.iter().skip(3).take(2).sum::<u64>();
    (all - idle, all)
}

fn memory_used() -> f64 {
    let text = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let value = |name: &str| {
        text.lines().find(|line| line.starts_with(name)).and_then(|line| numbers(line).first().copied()).unwrap_or(0)
    };
    let total = value("MemTotal:");
    if total == 0 {
        return 0.0;
    }
    1.0 - value("MemAvailable:") as f64 / total as f64
}

fn disk_bytes() -> HashMap<u64, u64> {
    let text = fs::read_to_string("/proc/diskstats").unwrap_or_default();
    text.lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let name = words.get(2)?;
            if !Path::new("/sys/block").join(name).join("device").exists() {
                return None;
            }
            let count = |index: usize| words.get(index).and_then(|word| word.parse::<u64>().ok());
            let key = count(0)? << 32 | count(1)?;
            Some((key, (count(5)? + count(9)?) * BYTES_PER_SECTOR))
        })
        .collect()
}

fn adapter_bytes() -> HashMap<u64, u64> {
    let read = |folder: &Path, file: &str| fs::read_to_string(folder.join(file)).ok();
    let count = |folder: &Path, file: &str| read(folder, file)?.trim().parse::<u64>().ok();
    let Ok(folders) = fs::read_dir("/sys/class/net") else { return HashMap::new() };
    let adapters: Vec<_> = folders.flatten().map(|entry| entry.path()).filter(|path| !path.ends_with("lo")).collect();
    let any_hardware = adapters.iter().any(|path| path.join("device").exists());
    let mut found: HashMap<u64, u64> = HashMap::new();
    for path in adapters.iter().filter(|path| !any_hardware || path.join("device").exists()) {
        let received = count(path, "statistics/rx_bytes");
        let sent = count(path, "statistics/tx_bytes");
        let address = read(path, "address").unwrap_or_default().trim().replace(':', "");
        let address = u64::from_str_radix(&address, 16).ok().filter(|address| *address != 0);
        let Some(key) = address.or_else(|| count(path, "ifindex")) else { continue };
        let bytes = found.entry(key).or_default();
        *bytes = (*bytes).max(received.unwrap_or(0) + sent.unwrap_or(0));
    }
    found
}

fn socket_owners() -> HashMap<u64, String> {
    let mut owners = HashMap::new();
    let Ok(processes) = fs::read_dir("/proc") else { return owners };
    for process in processes.flatten() {
        let Ok(files) = fs::read_dir(process.path().join("fd")) else { continue };
        for file in files.flatten() {
            let Ok(target) = fs::read_link(file.path()) else { continue };
            let target = target.to_string_lossy();
            let Some(socket) = target.strip_prefix("socket:[").and_then(|rest| rest.strip_suffix(']')) else {
                continue;
            };
            if let Ok(socket) = socket.parse() {
                owners.insert(socket, app_name(&process.path()));
            }
        }
    }
    owners
}

fn app_name(process: &Path) -> String {
    let program = fs::read_link(process.join("exe")).ok();
    let file = program.as_ref().and_then(|path| path.file_name()).map(|name| name.to_string_lossy().into_owned());
    let name = file.or_else(|| fs::read_to_string(process.join("comm")).ok()).unwrap_or_default();
    super::readable([super::tidy(name.trim_end_matches(" (deleted)").trim_end_matches("-bin").trim())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};

    #[test]
    fn the_numbers_make_sense() {
        let activity = Meter::new().read();
        assert!((0.0..=1.0).contains(&activity.processor));
        assert!(activity.memory > 0.0 && activity.memory < 1.0);
    }

    #[test]
    fn a_connection_is_counted_and_belongs_to_this_program() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut sender = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut receiver, _) = listener.accept().unwrap();
        sender.write_all(&[7; 50_000]).unwrap();
        receiver.read_exact(&mut [0; 50_000]).unwrap();
        let owners = socket_owners();
        let program = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        let mine: Vec<u64> = sockets::all_connections()
            .into_iter()
            .filter(|connection| {
                owners.get(&connection.socket).is_some_and(|name| *name == crate::meter::tidy(&program))
            })
            .map(|connection| connection.bytes)
            .collect();
        assert!(mine.iter().filter(|bytes| (50_000..52_000).contains(*bytes)).count() == 2, "{mine:?}");
    }
}
