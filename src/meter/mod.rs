use crate::activity::Activity;
use crate::speaker::SharedBand;
use std::sync::PoisonError;
use std::time::Duration;

mod traffic;

#[cfg(windows)]
mod connections;
#[cfg(windows)]
mod names;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as this_system;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod sockets;
#[cfg(target_os = "linux")]
use linux as this_system;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as this_system;

const BETWEEN_READINGS: Duration = Duration::from_millis(200);

pub struct Meter(this_system::Meter);

impl Meter {
    pub fn new() -> Self {
        Meter(this_system::Meter::new())
    }

    pub fn read(&mut self) -> Activity {
        self.0.read()
    }
}

impl Default for Meter {
    fn default() -> Self {
        Meter::new()
    }
}

pub fn listen(band: SharedBand) {
    std::thread::spawn(move || {
        let mut meter = Meter::new();
        loop {
            std::thread::sleep(BETWEEN_READINGS);
            let activity = meter.read();
            band.lock().unwrap_or_else(PoisonError::into_inner).activity = activity;
        }
    });
}

pub(crate) fn tidy(file: &str) -> String {
    let stem = file.strip_suffix(".exe").unwrap_or(file);
    let mut letters = stem.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_tidied() {
        assert_eq!(tidy("steam.exe"), "Steam");
        assert_eq!(tidy("node"), "Node");
        assert_eq!(tidy(""), "");
    }
}
