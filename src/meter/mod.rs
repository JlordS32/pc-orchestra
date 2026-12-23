use crate::activity::Activity;
use crate::speaker::SharedBand;
use std::sync::PoisonError;
use std::time::Duration;

#[cfg(windows)]
mod connections;
#[cfg(windows)]
mod names;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
use windows::Meter as SystemMeter;

#[cfg(not(windows))]
use practice::Meter as SystemMeter;

const BETWEEN_READINGS: Duration = Duration::from_millis(200);

pub struct Meter(SystemMeter);

impl Meter {
    pub fn new() -> Self {
        Meter(SystemMeter::new())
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

#[cfg(not(windows))]
mod practice {
    use crate::activity::Activity;
    use crate::rehearsal;
    use std::time::Instant;

    pub struct Meter(Instant);

    impl Meter {
        pub fn new() -> Self {
            Meter(Instant::now())
        }

        pub fn read(&mut self) -> Activity {
            rehearsal::activity_at(self.0.elapsed().as_secs_f64())
        }
    }
}
