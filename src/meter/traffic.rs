use crate::activity::{share_traffic, App};
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

const WINDOW_SECONDS: f64 = 2.4;
const UNKNOWN_SHARE: f64 = 0.4;
const UNKNOWN_SPEED: f64 = 20_000.0;

#[derive(Default)]
pub struct Counters<Key> {
    last: Option<HashMap<Key, u64>>,
}

impl<Key: Hash + Eq + Copy> Counters<Key> {
    pub fn new() -> Self {
        Counters { last: None }
    }

    pub fn moved(&mut self, now: HashMap<Key, u64>, new_ones_start_at_zero: bool) -> Vec<(Key, u64)> {
        let moved = self.last.as_ref().map_or(Vec::new(), |last| {
            now.iter()
                .map(|(key, bytes)| {
                    let before = last.get(key).copied().unwrap_or(if new_ones_start_at_zero { 0 } else { *bytes });
                    (*key, bytes.saturating_sub(before))
                })
                .filter(|(_, bytes)| *bytes > 0)
                .collect()
        });
        self.last = Some(now);
        moved
    }
}

struct Slice {
    seconds: f64,
    total: u64,
    apps: Vec<(String, u64)>,
}

#[derive(Default)]
pub struct Traffic {
    slices: VecDeque<Slice>,
}

impl Traffic {
    pub fn add(&mut self, seconds: f64, total: u64, apps: Vec<(String, u64)>) {
        self.slices.push_back(Slice { seconds, total, apps });
        while self.slices.len() > 1 && self.seconds() - self.slices[0].seconds >= WINDOW_SECONDS {
            self.slices.pop_front();
        }
    }

    fn seconds(&self) -> f64 {
        self.slices.iter().map(|slice| slice.seconds).sum()
    }

    pub fn apps(&self, measured_in_bytes: bool, everything_else: &str) -> Vec<App> {
        let total = self.slices.iter().map(|slice| slice.total).sum::<u64>();
        let speed = total as f64 / self.seconds().max(0.001);
        let mut apps: Vec<(String, u64)> = self.slices.iter().flat_map(|slice| slice.apps.iter().cloned()).collect();
        let known: u64 = apps.iter().map(|(_, bytes)| bytes).sum();
        let unknown = total.saturating_sub(known);
        let noticeable = unknown as f64 > total as f64 * UNKNOWN_SHARE && speed > UNKNOWN_SPEED;
        if noticeable && (measured_in_bytes || known == 0) {
            apps.push((everything_else.to_string(), unknown));
        }
        share_traffic(speed, &apps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, bytes: u64) -> (String, u64) {
        (name.to_string(), bytes)
    }

    #[test]
    fn an_adapter_that_comes_back_makes_no_burst() {
        let mut counters = Counters::new();
        counters.moved(HashMap::from([(1, 5_000), (2, 900_000_000)]), false);
        assert_eq!(counters.moved(HashMap::from([(1, 6_000)]), false), [(1, 1_000)]);
        assert_eq!(counters.moved(HashMap::from([(1, 6_000), (2, 900_000_000)]), false), []);
        assert_eq!(counters.moved(HashMap::from([(1, 6_000), (2, 900_000_700)]), false), [(2, 700)]);
    }

    #[test]
    fn a_new_process_counts_from_its_start() {
        let mut counters = Counters::new();
        assert_eq!(counters.moved(HashMap::from([(7, 100)]), true), []);
        assert_eq!(counters.moved(HashMap::from([(7, 100), (8, 40)]), true), [(8, 40)]);
    }

    #[test]
    fn late_counts_are_smoothed_out() {
        let mut traffic = Traffic::default();
        for reading in 0..20 {
            let counted = if reading % 5 == 0 { vec![app("Steam", 5_000_000)] } else { Vec::new() };
            traffic.add(0.2, 1_000_000, counted);
            let apps = traffic.apps(true, "Windows");
            assert_eq!(apps[0].name, "Steam", "reading {reading}");
            assert!((apps[0].bytes_per_second - 5_000_000.0).abs() < 1.0);
        }
    }

    #[test]
    fn traffic_nobody_owns_goes_to_the_system() {
        let mut traffic = Traffic::default();
        traffic.add(1.0, 10_000_000, vec![app("Discord", 50_000)]);
        let apps = traffic.apps(true, "Windows");
        assert_eq!(apps[0].name, "Windows");
        assert!((apps[1].bytes_per_second - 50_000.0).abs() < 1.0);
        let guessed = traffic.apps(false, "Windows");
        assert_eq!(guessed.len(), 1);
        assert_eq!(guessed[0].name, "Discord");
    }
}
