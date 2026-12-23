use crate::activity::{disk_loudness, memory_loudness, processor_loudness, Activity};
use crate::instruments::{Voice, PLAYERS};
use crate::recorder::Tape;
use crate::score::{self, Note};
use crate::seats::{Seats, SEATS};
use crate::settings::Settings;
use crate::styles::{Moment, Style, STEPS_PER_BAR, STYLES};
use crate::synth::Synth;

const MOST_HITS: usize = 256;
const ENTRANCE_STEPS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Player {
    Drums,
    Bass,
    Singer,
    Seat(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub player: Player,
    pub note: Note,
}

#[derive(Clone, Copy, Default)]
pub struct Loudness {
    pub processor: f32,
    pub disk: f32,
    pub memory: f32,
}

pub struct Band {
    pub activity: Activity,
    pub settings: Settings,
    pub hushed: bool,
    pub seats: Seats,
    pub loudness: Loudness,
    pub tape: Option<Tape>,
    hits: Vec<Hit>,
    synth: Synth,
    rate: f32,
    tempo: f32,
    volume: f32,
    presence: f32,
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
    pub fn new(rate: f32, settings: Settings) -> Self {
        Band {
            activity: Activity::default(),
            tempo: STYLES[settings.style].calm_tempo,
            volume: settings.volume,
            settings,
            hushed: false,
            seats: Seats::default(),
            loudness: Loudness::default(),
            tape: None,
            hits: Vec::with_capacity(MOST_HITS),
            synth: Synth::new(rate),
            rate,
            presence: 0.0,
            until_next_step: 0.0,
            bar: 0,
            step: 0,
        }
    }

    pub fn style(&self) -> &'static Style {
        &STYLES[self.settings.style]
    }

    pub fn rate(&self) -> f32 {
        self.rate
    }

    pub fn change_rate(&mut self, rate: f32) {
        if rate != self.rate {
            self.rate = rate;
            self.synth = Synth::new(rate);
            self.tape = None;
        }
    }

    pub fn change_style(&mut self, style: usize) {
        self.settings.style = style % STYLES.len();
        self.tempo = self.style().calm_tempo + self.style().extra_tempo * self.loudness.processor;
        (self.bar, self.step) = (0, 0);
    }

    pub fn name_of(&self, player: Player) -> Option<String> {
        match player {
            Player::Drums => Some("Processor".to_string()),
            Player::Bass => Some("Disk".to_string()),
            Player::Singer => Some("Memory".to_string()),
            Player::Seat(seat) => self.seats.musicians[seat].as_ref().map(|musician| musician.name.clone()),
        }
    }

    pub fn is_muted(&self, player: Player) -> bool {
        self.name_of(player).is_some_and(|name| self.settings.muted.contains(&name))
    }

    pub fn toggle_mute(&mut self, player: Player) {
        let Some(name) = self.name_of(player) else { return };
        if !self.settings.muted.remove(&name) {
            self.settings.muted.insert(name);
        }
    }

    pub fn next_instrument(&mut self, player: Player) {
        let Player::Seat(seat) = player else { return };
        let Some(musician) = &mut self.seats.musicians[seat] else { return };
        let now = PLAYERS.iter().position(|instrument| *instrument == musician.instrument).unwrap_or(0);
        musician.instrument = PLAYERS[(now + 1) % PLAYERS.len()];
        musician.steps_on_stage = 0;
        self.settings.instruments.insert(musician.name.clone(), musician.instrument);
    }

    pub fn take_hits(&mut self) -> Vec<Hit> {
        std::mem::take(&mut self.hits)
    }

    pub fn next_sample(&mut self) -> (f32, f32) {
        if self.until_next_step <= 0.0 {
            self.play_step();
        }
        self.until_next_step -= 1.0;
        let glide = 12.0 / self.rate;
        self.presence += (if self.hushed { 0.0 } else { 1.0 } - self.presence) * glide;
        self.volume += (self.settings.volume.powi(2) - self.volume) * glide;
        let (left, right) = self.synth.next_sample();
        let (left, right) = (left * self.presence, right * self.presence);
        if let Some(tape) = &mut self.tape {
            tape.add(left, right);
        }
        (left * self.volume, right * self.volume)
    }

    fn step_seconds(&self) -> f32 {
        let swing = self.style().swing;
        let swing = if self.step.is_multiple_of(2) { 1.0 + swing } else { 1.0 - swing };
        60.0 / self.tempo / 4.0 * swing
    }

    fn play_step(&mut self) {
        let seconds = self.step_seconds();
        self.until_next_step += seconds * self.rate;
        self.listen(seconds);

        let style = self.style();
        let moment = Moment::new(self.bar, self.step);
        for note in score::drums(style, self.loudness.processor, &moment) {
            self.play(Player::Drums, note, 0.0, seconds);
        }
        if let Some(note) = score::bass(style, self.loudness.disk, &moment) {
            self.play(Player::Bass, note, -0.1, seconds);
        }
        for (index, note) in score::choir(style, self.loudness.memory, &moment).into_iter().enumerate() {
            self.play(Player::Singer, note, 0.3 * (index as f32 - 1.0), seconds);
        }
        for seat in 0..SEATS {
            let Some(musician) = &mut self.seats.musicians[seat] else { continue };
            let (instrument, seed, loudness) = (musician.instrument, musician.seed, musician.loudness);
            let entering = musician.steps_on_stage;
            musician.steps_on_stage += 1;
            let notes = if entering < ENTRANCE_STEPS {
                vec![score::entrance(instrument, style, &moment, entering)]
            } else {
                score::part(instrument, seed, style, loudness, &moment)
            };
            for note in notes {
                self.play(Player::Seat(seat), note, seat_pan(seat), seconds);
            }
        }

        self.step += 1;
        if self.step == STEPS_PER_BAR {
            self.step = 0;
            self.bar += 1;
        }
    }

    fn listen(&mut self, seconds: f32) {
        let now = &self.activity;
        let heard = &mut self.loudness;
        follow(&mut heard.processor, processor_loudness(now.processor), seconds, 0.25, 1.0);
        follow(&mut heard.disk, disk_loudness(now.disk_bytes_per_second), seconds, 0.2, 0.8);
        follow(&mut heard.memory, memory_loudness(now.memory), seconds, 1.5, 1.5);
        let tempo = STYLES[self.settings.style].calm_tempo + STYLES[self.settings.style].extra_tempo * heard.processor;
        follow(&mut self.tempo, tempo, seconds, 3.0, 5.0);
        self.seats.update(&now.apps, &self.settings, seconds);
    }

    fn play(&mut self, player: Player, note: Note, pan: f32, step_seconds: f32) {
        if self.is_muted(player) {
            return;
        }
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

    const RATE: usize = 48_000;

    fn busy() -> Activity {
        let apps = (0..SEATS).map(|n| App { name: format!("app {n}"), bytes_per_second: 2e7 }).collect();
        Activity { processor: 1.0, memory: 1.0, disk_bytes_per_second: 5e8, apps }
    }

    fn busy_band() -> Band {
        let mut band = Band::new(RATE as f32, Settings { volume: 1.0, ..Default::default() });
        band.activity = busy();
        band
    }

    #[test]
    fn full_blast_stays_in_range_in_every_style() {
        for style in 0..STYLES.len() {
            let mut band = busy_band();
            band.change_style(style);
            for _ in 0..RATE * 12 {
                let (left, right) = band.next_sample();
                assert!(left.is_finite() && right.is_finite());
                assert!(left.abs() <= 1.0 && right.abs() <= 1.0);
            }
            let hits = band.take_hits();
            for player in [Player::Drums, Player::Bass, Player::Singer, Player::Seat(5)] {
                assert!(hits.iter().any(|hit| hit.player == player), "{player:?} is silent");
            }
        }
    }

    #[test]
    fn hush_and_no_volume_are_quiet() {
        let mut hushed = busy_band();
        hushed.hushed = true;
        let mut off = Band::new(RATE as f32, Settings { volume: 0.0, ..Default::default() });
        off.activity = busy();
        for mut band in [hushed, off] {
            let loudest = (0..RATE * 4).map(|_| band.next_sample().0.abs()).fold(0.0, f32::max);
            assert!(loudest < 0.001);
        }
    }

    #[test]
    fn a_muted_player_stays_silent() {
        let mut band = busy_band();
        band.toggle_mute(Player::Drums);
        for _ in 0..RATE * 3 {
            band.next_sample();
        }
        let hits = band.take_hits();
        assert!(!hits.iter().any(|hit| hit.player == Player::Drums));
        assert!(hits.iter().any(|hit| hit.player == Player::Bass));
        band.toggle_mute(Player::Drums);
        assert!(!band.is_muted(Player::Drums));
    }

    #[test]
    fn changing_an_instrument_is_remembered() {
        let mut band = busy_band();
        band.next_sample();
        let before = band.seats.musicians[2].as_ref().unwrap().instrument;
        band.next_instrument(Player::Seat(2));
        let after = band.seats.musicians[2].as_ref().unwrap().instrument;
        assert_ne!(before, after);
        assert_eq!(band.settings.instruments["app 2"], after);
    }

    #[test]
    fn a_spike_is_heard_within_half_a_second() {
        let mut band = Band::new(RATE as f32, Settings::default());
        for _ in 0..RATE * 5 {
            band.next_sample();
        }
        band.activity = busy();
        for _ in 0..RATE / 2 {
            band.next_sample();
        }
        assert!(band.loudness.processor > 0.7);
    }
}
