use super::connections::processes_online;
use super::names::{Names, WINDOWS_ITSELF};
use super::system::{self, DiskCounter, Process, ProcessorClock};
use super::traffic::{Counters, Traffic};
use crate::activity::Activity;
use std::collections::HashSet;
use std::time::Instant;

const READINGS_PER_CONNECTION_CHECK: u32 = 5;

pub struct Meter {
    clock: Instant,
    processor: ProcessorClock,
    disk: Option<DiskCounter>,
    adapters: Counters<u64>,
    bytes: Counters<u32>,
    operations: Counters<u32>,
    windows_counts_bytes: bool,
    traffic: Traffic,
    online: HashSet<u32>,
    names: Names,
    readings: u32,
}

impl Meter {
    pub fn new() -> Self {
        let mut meter = Meter {
            clock: Instant::now(),
            processor: ProcessorClock::new(),
            disk: DiskCounter::open(),
            adapters: Counters::new(),
            bytes: Counters::new(),
            operations: Counters::new(),
            windows_counts_bytes: false,
            traffic: Traffic::default(),
            online: HashSet::new(),
            names: Names::default(),
            readings: 0,
        };
        meter.listen_to_network();
        meter
    }

    pub fn read(&mut self) -> Activity {
        self.listen_to_network();
        Activity {
            processor: self.processor.read(),
            memory: system::memory_used(),
            disk_bytes_per_second: self.disk.as_ref().map_or(0.0, DiskCounter::read),
            apps: self.traffic.apps(self.windows_counts_bytes, WINDOWS_ITSELF),
        }
    }

    fn listen_to_network(&mut self) {
        let seconds = self.clock.elapsed().as_secs_f64();
        self.clock = Instant::now();
        let total = system::adapters().map_or(Vec::new(), |now| self.adapters.moved(now, false));
        let total = total.iter().map(|(_, bytes)| bytes).sum();
        let processes = system::processes();
        let moved = self.moved_by_process(&processes);
        let apps = moved
            .into_iter()
            .filter_map(|(id, amount)| {
                let process = processes.iter().find(|process| process.id == id)?;
                Some((self.names.of(id, &process.file), amount))
            })
            .collect();
        self.traffic.add(seconds, total, apps);
        self.readings = self.readings.wrapping_add(1);
    }

    fn moved_by_process(&mut self, processes: &[Process]) -> Vec<(u32, u64)> {
        if processes.is_empty() {
            return Vec::new();
        }
        let bytes = processes.iter().filter_map(|process| Some((process.id, system::network_bytes_of(process.id)?)));
        let bytes = self.bytes.moved(bytes.collect(), true);
        let operations = processes.iter().map(|process| (process.id, process.other_operations));
        let mut operations = self.operations.moved(operations.collect(), true);
        self.windows_counts_bytes |= !bytes.is_empty();
        if self.windows_counts_bytes {
            return bytes;
        }
        if self.readings.is_multiple_of(READINGS_PER_CONNECTION_CHECK) {
            self.online = processes_online();
        }
        operations.retain(|(id, _)| self.online.contains(id));
        operations
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn finds_this_process_by_name() {
        let here = std::process::id();
        let mine = system::processes().into_iter().find(|process| process.id == here).expect("this process is listed");
        let file = std::env::current_exe().unwrap();
        assert_eq!(mine.file, file.file_name().unwrap().to_str().unwrap());
    }

    #[test]
    fn a_busy_processor_is_noticed() {
        let mut meter = Meter::new();
        let start = Instant::now();
        let spinners: Vec<_> = (0..std::thread::available_parallelism().unwrap().get())
            .map(|_| std::thread::spawn(move || while start.elapsed() < Duration::from_secs(1) {}))
            .collect();
        for spinner in spinners {
            spinner.join().unwrap();
        }
        let activity = meter.read();
        assert!(activity.processor > 0.4);
        assert!(activity.memory > 0.0 && activity.memory <= 1.0);
    }
}
