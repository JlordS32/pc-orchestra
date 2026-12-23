use crate::activity::{network_loudness, App};
use crate::instruments::{Instrument, PLAYERS};
use crate::settings::Settings;
use std::collections::HashMap;

pub const SEATS: usize = 6;
pub const ENTRANCE_STEPS: usize = 4;
const JOIN_AT: f32 = 0.05;
const LEAVE_AFTER_SECONDS: f32 = 12.0;
const KNOWN_FOR_SECONDS: f32 = 60.0;
const TAKE_OVER_MARGIN: f32 = 0.15;

#[derive(Clone, Debug)]
pub struct Musician {
    pub name: String,
    pub instrument: Instrument,
    pub seed: u32,
    pub loudness: f32,
    pub bytes_per_second: f64,
    pub steps_on_stage: usize,
    quiet_seconds: f32,
}

#[derive(Default)]
pub struct Seats {
    pub musicians: [Option<Musician>; SEATS],
    resting: HashMap<String, f32>,
}

pub fn seed_of(name: &str) -> u32 {
    name.bytes().fold(2_166_136_261, |hash, byte| (hash ^ byte as u32).wrapping_mul(16_777_619))
}

impl Seats {
    pub fn update(&mut self, apps: &[App], settings: &Settings, seconds: f32) {
        self.resting.retain(|_, rested| {
            *rested += seconds;
            *rested < KNOWN_FOR_SECONDS
        });
        for seat in &mut self.musicians {
            let Some(musician) = seat else { continue };
            let speed = apps.iter().find(|app| app.name == musician.name).map_or(0.0, |app| app.bytes_per_second);
            let target = network_loudness(speed);
            let reaction = if target > musician.loudness { 0.25 } else { 1.2 };
            musician.loudness += (target - musician.loudness) * (1.0 - (-seconds / reaction).exp());
            musician.bytes_per_second = speed;
            musician.quiet_seconds = if target > 0.0 { 0.0 } else { musician.quiet_seconds + seconds };
            if musician.quiet_seconds > LEAVE_AFTER_SECONDS {
                self.resting.insert(std::mem::take(&mut musician.name), 0.0);
                *seat = None;
            }
        }
        for app in apps {
            let loudness = network_loudness(app.bytes_per_second);
            let seated = self.musicians.iter().flatten().any(|musician| musician.name == app.name);
            if loudness < JOIN_AT || seated {
                continue;
            }
            if let Some(index) = self.seat_for(loudness) {
                if let Some(leaving) = self.musicians[index].take() {
                    self.resting.insert(leaving.name, 0.0);
                }
                self.musicians[index] = Some(self.hire(app, settings));
            }
        }
    }

    fn seat_for(&self, loudness: f32) -> Option<usize> {
        if let Some(empty) = self.musicians.iter().position(Option::is_none) {
            return Some(empty);
        }
        let level = |index: &usize| {
            let musician = self.musicians[*index].as_ref();
            musician.map_or(0.0, |musician| musician.loudness.max(network_loudness(musician.bytes_per_second)))
        };
        let quietest = (0..SEATS).min_by(|a, b| level(a).total_cmp(&level(b)))?;
        (loudness > level(&quietest) + TAKE_OVER_MARGIN).then_some(quietest)
    }

    fn hire(&self, app: &App, settings: &Settings) -> Musician {
        let seed = seed_of(&app.name);
        let taken = |instrument: Instrument| self.musicians.iter().flatten().any(|m| m.instrument == instrument);
        let first = seed as usize % PLAYERS.len();
        let instrument = (0..PLAYERS.len())
            .map(|step| PLAYERS[(first + step) % PLAYERS.len()])
            .find(|&instrument| !taken(instrument))
            .unwrap_or(PLAYERS[first]);
        let instrument = settings.instruments.get(&app.name).copied().unwrap_or(instrument);
        Musician {
            name: app.name.clone(),
            instrument,
            seed,
            loudness: 0.0,
            bytes_per_second: app.bytes_per_second,
            steps_on_stage: if self.resting.contains_key(&app.name) { ENTRANCE_STEPS } else { 0 },
            quiet_seconds: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, bytes_per_second: f64) -> App {
        App { name: name.to_string(), bytes_per_second }
    }

    #[test]
    fn everyone_gets_a_different_instrument() {
        let mut seats = Seats::default();
        let apps: Vec<App> = (0..SEATS).map(|n| app(&format!("app {n}"), 1e6)).collect();
        seats.update(&apps, &Settings::default(), 0.1);
        let mut instruments: Vec<_> = seats.musicians.iter().flatten().map(|m| m.instrument as usize).collect();
        instruments.sort();
        instruments.dedup();
        assert_eq!(instruments.len(), SEATS);
    }

    #[test]
    fn a_quiet_app_leaves_after_a_while() {
        let mut seats = Seats::default();
        seats.update(&[app("Steam", 1e6)], &Settings::default(), 0.1);
        seats.update(&[], &Settings::default(), LEAVE_AFTER_SECONDS - 1.0);
        assert!(seats.musicians[0].is_some());
        seats.update(&[], &Settings::default(), 2.0);
        assert!(seats.musicians[0].is_none());
    }

    #[test]
    fn only_newcomers_make_an_entrance() {
        let mut seats = Seats::default();
        let steps = |seats: &Seats| seats.musicians[0].as_ref().unwrap().steps_on_stage;
        seats.update(&[app("Mail", 1e6)], &Settings::default(), 0.1);
        assert_eq!(steps(&seats), 0);
        seats.update(&[], &Settings::default(), LEAVE_AFTER_SECONDS + 1.0);
        seats.update(&[app("Mail", 1e6)], &Settings::default(), 0.1);
        assert_eq!(steps(&seats), ENTRANCE_STEPS);
        seats.update(&[], &Settings::default(), LEAVE_AFTER_SECONDS + 1.0);
        seats.update(&[], &Settings::default(), KNOWN_FOR_SECONDS);
        seats.update(&[app("Mail", 1e6)], &Settings::default(), 0.1);
        assert_eq!(steps(&seats), 0);
    }

    #[test]
    fn a_loud_app_takes_the_quietest_seat() {
        let mut seats = Seats::default();
        let mut apps: Vec<App> = (0..SEATS).map(|n| app(&format!("app {n}"), 1e6)).collect();
        apps[3].bytes_per_second = 5_000.0;
        seats.update(&apps, &Settings::default(), 5.0);
        seats.update(&apps, &Settings::default(), 5.0);
        apps.insert(0, app("Download", 2e7));
        for _ in 0..50 {
            seats.update(&apps, &Settings::default(), 0.1);
            assert_eq!(seats.musicians[3].as_ref().unwrap().name, "Download");
        }
        assert!(seats.musicians[3].as_ref().unwrap().loudness > 0.9);
    }

    #[test]
    fn a_chosen_instrument_is_remembered() {
        let mut settings = Settings::default();
        settings.instruments.insert("Steam".to_string(), Instrument::Violin);
        let mut seats = Seats::default();
        seats.update(&[app("Steam", 1e6)], &settings, 0.1);
        assert_eq!(seats.musicians[0].as_ref().unwrap().instrument, Instrument::Violin);
    }
}
