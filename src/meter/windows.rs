use super::connections::processes_online;
use super::names::Names;
use super::system::{self, DiskCounter, ProcessorClock};
use crate::activity::{share_traffic, Activity};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

const READINGS_PER_CONNECTION_CHECK: u32 = 5;

pub struct Meter {
    clock: Instant,
    processor: ProcessorClock,
    disk: Option<DiskCounter>,
    network_bytes: u64,
    traffic: HashMap<u32, u64>,
    online: HashSet<u32>,
    names: Names,
    readings: u32,
}

impl Meter {
    pub fn new() -> Self {
        Meter {
            clock: Instant::now(),
            processor: ProcessorClock::new(),
            disk: DiskCounter::open(),
            network_bytes: system::network_bytes(),
            traffic: system::processes().into_iter().map(|process| (process.id, process.other_bytes)).collect(),
            online: HashSet::new(),
            names: Names::default(),
            readings: 0,
        }
    }

    pub fn read(&mut self) -> Activity {
        let seconds = self.clock.elapsed().as_secs_f64().max(0.001);
        self.clock = Instant::now();
        if self.readings.is_multiple_of(READINGS_PER_CONNECTION_CHECK) {
            self.online = processes_online();
        }
        self.readings = self.readings.wrapping_add(1);

        let network_bytes = system::network_bytes();
        let network = network_bytes.saturating_sub(self.network_bytes) as f64 / seconds;
        self.network_bytes = network_bytes;

        let processes = system::processes();
        let mut moved = Vec::new();
        for process in &processes {
            let before = self.traffic.get(&process.id).copied().unwrap_or(process.other_bytes);
            let bytes = process.other_bytes.saturating_sub(before);
            if bytes > 0 && self.online.contains(&process.id) {
                moved.push((self.names.of(process.id, &process.file), bytes));
            }
        }
        self.traffic = processes.iter().map(|process| (process.id, process.other_bytes)).collect();

        Activity {
            processor: self.processor.read(),
            disk_bytes_per_second: self.disk.as_ref().map_or(0.0, DiskCounter::read),
            apps: share_traffic(network, &moved),
        }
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
        assert!(meter.read().processor > 0.4);
    }
}
