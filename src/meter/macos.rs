use super::traffic::{Counters, Traffic};
use crate::activity::Activity;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader};
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;
use sysinfo::{Disks, Networks, System};

const HEADER: &str = ",bytes_in";
const EVERYTHING_ELSE: &str = "System";
const WEB_PAGES: &str = "com.apple.WebKit.Networking";
const READINGS_PER_DISK_CHECK: u32 = 5;
const LONGEST_PATH: usize = 4_096;

type Processes = Arc<Mutex<HashMap<u32, u64>>>;

pub struct Meter {
    clock: Instant,
    system: System,
    networks: Networks,
    disks: Disks,
    disk_clock: Instant,
    disk_speed: f64,
    adapters: Counters<u64>,
    connections: Counters<u32>,
    processes: Processes,
    names: HashMap<u32, String>,
    traffic: Traffic,
    readings: u32,
}

impl Meter {
    pub fn new() -> Self {
        let processes = Processes::default();
        let mut meter = Meter {
            clock: Instant::now(),
            system: System::new(),
            networks: Networks::new_with_refreshed_list(),
            disks: Disks::new_with_refreshed_list(),
            disk_clock: Instant::now(),
            disk_speed: 0.0,
            adapters: Counters::new(),
            connections: Counters::new(),
            processes,
            names: HashMap::new(),
            traffic: Traffic::default(),
            readings: 0,
        };
        start_nettop(meter.processes.clone());
        meter.read();
        meter
    }

    pub fn read(&mut self) -> Activity {
        let seconds = self.clock.elapsed().as_secs_f64();
        self.clock = Instant::now();
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.networks.refresh(true);
        if self.readings.is_multiple_of(READINGS_PER_DISK_CHECK) {
            self.read_disks();
        }
        self.readings = self.readings.wrapping_add(1);

        let adapters = self.networks.iter().filter(|(name, _)| name.starts_with("en"));
        let adapters = adapters.map(|(name, data)| (key(name), data.total_received() + data.total_transmitted()));
        let total = self.adapters.moved(adapters.collect(), false).iter().map(|(_, bytes)| bytes).sum();
        let now = self.processes.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let moved = if now.is_empty() { Vec::new() } else { self.connections.moved(now, true) };
        let names = &mut self.names;
        let apps =
            moved.into_iter().map(|(id, bytes)| (names.entry(id).or_insert_with(|| app_name(id)).clone(), bytes));
        self.traffic.add(seconds, total, apps.collect());

        let memory = self.system.total_memory().max(1);
        Activity {
            processor: (self.system.global_cpu_usage() as f64 / 100.0).clamp(0.0, 1.0),
            memory: self.system.used_memory() as f64 / memory as f64,
            disk_bytes_per_second: self.disk_speed,
            apps: self.traffic.apps(true, EVERYTHING_ELSE),
        }
    }

    fn read_disks(&mut self) {
        let seconds = self.disk_clock.elapsed().as_secs_f64().max(0.001);
        self.disk_clock = Instant::now();
        self.disks.refresh(true);
        let busiest =
            self.disks.iter().map(|disk| disk.usage()).map(|usage| usage.read_bytes + usage.written_bytes).max();
        self.disk_speed = busiest.unwrap_or(0) as f64 / seconds;
    }
}

fn key(name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

fn start_nettop(processes: Processes) -> Option<()> {
    let (ours, theirs) = open_terminal()?;
    let mut nettop = Command::new("/usr/bin/nettop");
    nettop
        .args(["-P", "-x", "-L", "0", "-s", "1", "-t", "external", "-J", "bytes_in,bytes_out"])
        .stdin(Stdio::null())
        .stdout(theirs)
        .stderr(Stdio::null());
    unsafe { nettop.pre_exec(take_terminal) };
    nettop.spawn().ok()?;
    drop(nettop);
    std::thread::spawn(move || {
        let mut listed = HashSet::new();
        for line in BufReader::new(ours).lines().map_while(Result::ok) {
            let mut processes = processes.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((id, bytes)) = read_line(&line) {
                listed.insert(id);
                processes.insert(id, bytes);
            } else if line.starts_with(HEADER) {
                processes.retain(|id, _| listed.contains(id));
                listed.clear();
            }
        }
    });
    Some(())
}

fn take_terminal() -> std::io::Result<()> {
    unsafe {
        if libc::setsid() < 0 || libc::ioctl(libc::STDOUT_FILENO, libc::TIOCSCTTY as _, 0) < 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

fn open_terminal() -> Option<(File, OwnedFd)> {
    let (mut ours, mut theirs) = (-1, -1);
    let nothing = std::ptr::null_mut();
    let result = unsafe { libc::openpty(&mut ours, &mut theirs, nothing, nothing.cast(), nothing.cast()) };
    if result != 0 {
        return None;
    }
    unsafe {
        libc::fcntl(ours, libc::F_SETFD, libc::FD_CLOEXEC);
        libc::fcntl(theirs, libc::F_SETFD, libc::FD_CLOEXEC);
        Some((File::from_raw_fd(ours), OwnedFd::from_raw_fd(theirs)))
    }
}

fn read_line(line: &str) -> Option<(u32, u64)> {
    let mut columns = line.trim_end_matches(',').rsplit(',');
    let sent: u64 = columns.next()?.trim().parse().ok()?;
    let received: u64 = columns.next()?.trim().parse().ok()?;
    let id = columns.next()?.rsplit('.').next()?.parse().ok()?;
    Some((id, sent + received))
}

fn app_name(id: u32) -> String {
    let mut path = vec![0u8; LONGEST_PATH];
    let length = unsafe { libc::proc_pidpath(id as i32, path.as_mut_ptr().cast(), LONGEST_PATH as u32) };
    path.truncate(length.max(0) as usize);
    name_in_path(&String::from_utf8_lossy(&path))
}

fn name_in_path(path: &str) -> String {
    if path.contains(WEB_PAGES) {
        return "Safari".to_string();
    }
    if path.is_empty() || path.starts_with("/usr/libexec/") || path.starts_with("/System/Library/") {
        return EVERYTHING_ELSE.to_string();
    }
    let app = path.split('/').find_map(|part| part.strip_suffix(".app"));
    let file = path.rsplit('/').next().unwrap_or(path);
    super::readable([super::tidy(app.unwrap_or_default()), super::tidy(file)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nettop_lines_are_understood() {
        assert_eq!(read_line("Google Chrome H.812,1200,300,"), Some((812, 1500)));
        assert_eq!(read_line("com.apple.WebKit.77,5,6,"), Some((77, 11)));
        assert_eq!(read_line(",bytes_in,bytes_out,"), None);
    }

    #[test]
    fn helpers_carry_the_name_of_their_app() {
        let helper = "/Applications/Google Chrome.app/Contents/Frameworks/Helper.app/Contents/MacOS/Helper";
        assert_eq!(name_in_path(helper), "Google Chrome");
        assert_eq!(name_in_path("/opt/homebrew/bin/node"), "Node");
    }

    #[test]
    fn web_pages_belong_to_safari() {
        let service = "WebKit.framework/XPCServices/com.apple.WebKit.Networking.xpc/com.apple.WebKit.Networking";
        assert_eq!(name_in_path(&format!("/System/Library/Frameworks/{service}")), "Safari");
        assert_eq!(name_in_path(&format!("/System/Volumes/Preboot/Cryptexes/OS/{service}")), "Safari");
        assert_eq!(name_in_path("/System/Library/CoreServices/Finder"), "System");
    }

    #[test]
    fn the_numbers_make_sense() {
        let activity = Meter::new().read();
        assert!((0.0..=1.0).contains(&activity.processor));
        assert!(activity.memory > 0.0 && activity.memory <= 1.0);
    }
}
