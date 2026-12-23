use crate::activity::{disk_loudness, processor_loudness, Activity};
use crate::instruments::Voice;
use crate::score::{self, Note, STEPS_PER_BAR};
use crate::seats::{Seats, SEATS};
use crate::synth::Synth;

const CALM_TEMPO: f32 = 84.0;
const EXTRA_TEMPO: f32 = 40.0;
const SWING: f32 = 0.08;
const MOST_HITS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Player {
    Drums,
    Bass,
    Seat(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub player: Player,
    pub note: Note,
}

pub struct Band {
    pub activity: Activity,
    pub hushed: bool,
    pub seats: Seats,
    pub processor: f32,
    pub disk: f32,
    hits: Vec<Hit>,
    synth: Synth,
    rate: f32,
    tempo: f32,
    volume: f32,
    until_next_step: f32,
    bar: usize,
    step: usize,
}

fn follow(value: &mut f32, target: f32, seconds: f32, up: f32, down: f32) {
    let reaction = if target > *value { up } else { down };
    *value += (target - *value) * (1.0 - (-seconds / reaction).exp());
}

fn seat_pan(seat: usize) -> f32 {
    (seat as f32 / (SEATS - 1) as f32 * 2.0 - 1.0) * 0.7
}

impl Band {
    pub fn new(rate: f32) -> Self {
        Band {
            activity: Activity::default(),
            hushed: false,
            seats: Seats::default(),
            processor: 0.0,
            disk: 0.0,
            hits: Vec::with_capacity(MOST_HITS),
            synth: Synth::new(rate),
            rate,
            tempo: CALM_TEMPO,
            volume: 0.0,
            until_next_step: 0.0,
            bar: 0,
            step: 0,
        }
    }

    pub fn change_rate(&mut self, rate: f32) {
        if rate != self.rate {
            self.rate = rate;
            self.synth = Synth::new(rate);
        }
    }

    pub fn take_hits(&mut self) -> Vec<Hit> {
        std::mem::take(&mut self.hits)
    }

    pub fn next_sample(&mut self) -> (f32, f32) {
        if self.until_next_step <= 0.0 {
            self.play_step();
        }
        self.until_next_step -= 1.0;
        let target = if self.hushed { 0.0 } else { 1.0 };
        self.volume += (target - self.volume) * (12.0 / self.rate);
        let (left, right) = self.synth.next_sample();
        (left * self.volume, right * self.volume)
    }

    fn step_seconds(&self) -> f32 {
        let swing = if self.step.is_multiple_of(2) { 1.0 + SWING } else { 1.0 - SWING };
        60.0 / self.tempo / 4.0 * swing
    }

    fn play_step(&mut self) {
        let seconds = self.step_seconds();
        self.until_next_step += seconds * self.rate;
        follow(&mut self.processor, processor_loudness(self.activity.processor), seconds, 0.25, 1.0);
        follow(&mut self.disk, disk_loudness(self.activity.disk_bytes_per_second), seconds, 0.2, 0.8);
        follow(&mut self.tempo, CALM_TEMPO + EXTRA_TEMPO * self.processor, seconds, 3.0, 5.0);
        self.seats.update(&self.activity.apps, seconds);

        let (bar, step) = (self.bar, self.step);
        for note in score::drums(self.processor, bar, step) {
            self.play(Player::Drums, note, 0.0, seconds);
        }
        if let Some(note) = score::bass(self.disk, bar, step) {
            self.play(Player::Bass, note, -0.1, seconds);
        }
        for seat in 0..SEATS {
            let Some(musician) = &self.seats.musicians[seat] else { continue };
            for note in score::part(musician.instrument, musician.seed, musician.loudness, bar, step) {
                self.play(Player::Seat(seat), note, seat_pan(seat), seconds);
            }
        }

        self.step += 1;
        if self.step == STEPS_PER_BAR {
            self.step = 0;
            self.bar += 1;
        }
    }

    fn play(&mut self, player: Player, note: Note, pan: f32, step_seconds: f32) {
        self.synth.play(Voice::new(note.instrument, note.pitch, note.strength, note.steps * step_seconds, pan));
        if self.hits.len() < MOST_HITS {
            self.hits.push(Hit { player, note });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::activity::App;

    fn busy() -> Activity {
        let apps = (0..SEATS).map(|n| App { name: format!("app {n}"), bytes_per_second: 2e7 }).collect();
        Activity { processor: 1.0, disk_bytes_per_second: 5e8, apps }
    }

    #[test]
    fn full_blast_stays_in_range() {
        let mut band = Band::new(48_000.0);
        band.activity = busy();
        for _ in 0..48_000 * 20 {
            let (left, right) = band.next_sample();
            assert!(left.is_finite() && right.is_finite());
            assert!(left.abs() <= 1.0 && right.abs() <= 1.0);
        }
        let hits = band.take_hits();
        assert!(hits.iter().any(|hit| hit.player == Player::Drums));
        assert!(hits.iter().any(|hit| hit.player == Player::Bass));
        assert!(hits.iter().any(|hit| hit.player == Player::Seat(5)));
    }

    #[test]
    fn hush_goes_quiet() {
        let mut band = Band::new(48_000.0);
        band.activity = busy();
        band.hushed = true;
        let loudest = (0..48_000 * 4).map(|_| band.next_sample().0.abs()).fold(0.0, f32::max);
        assert!(loudest < 0.001);
    }

    #[test]
    fn a_spike_is_heard_within_half_a_second() {
        let mut band = Band::new(48_000.0);
        for _ in 0..48_000 * 5 {
            band.next_sample();
        }
        band.activity = busy();
        for _ in 0..24_000 {
            band.next_sample();
        }
        assert!(band.processor > 0.7);
    }
}
