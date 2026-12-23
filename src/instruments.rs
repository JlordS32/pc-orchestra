use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instrument {
    Kick,
    Snare,
    Hat,
    OpenHat,
    Crash,
    Bass,
    Keys,
    Harp,
    Bells,
    Flute,
    Marimba,
    Violin,
    Trumpet,
}

use Instrument::*;

pub const PLAYERS: [Instrument; 7] = [Keys, Harp, Bells, Flute, Marimba, Violin, Trumpet];

impl Instrument {
    pub fn title(self) -> &'static str {
        match self {
            Kick | Snare | Hat | OpenHat | Crash => "drums",
            Bass => "bass",
            Keys => "keys",
            Harp => "harp",
            Bells => "bells",
            Flute => "flute",
            Marimba => "marimba",
            Violin => "violin",
            Trumpet => "trumpet",
        }
    }

    pub fn is_drum(self) -> bool {
        matches!(self, Kick | Snare | Hat | OpenHat | Crash)
    }

    fn volume(self) -> f32 {
        match self {
            Kick => 0.62,
            Snare => 0.34,
            Hat => 0.12,
            OpenHat => 0.11,
            Crash => 0.17,
            Bass => 0.30,
            Keys => 0.09,
            Harp => 0.34,
            Bells => 0.13,
            Flute => 0.14,
            Marimba => 0.27,
            Violin => 0.18,
            Trumpet => 0.23,
        }
    }

    pub fn reverb(self) -> f32 {
        match self {
            Kick | Bass => 0.02,
            Hat | OpenHat => 0.06,
            Snare | Crash => 0.16,
            Keys | Marimba => 0.25,
            Trumpet => 0.35,
            Harp | Flute | Violin => 0.45,
            Bells => 0.55,
        }
    }

    fn attack(self) -> f32 {
        match self {
            Flute => 0.05,
            Violin => 0.14,
            Trumpet => 0.03,
            _ => 0.002,
        }
    }

    fn release(self) -> f32 {
        match self {
            Bass => 0.05,
            Flute | Trumpet => 0.12,
            Keys => 0.25,
            Violin => 0.45,
            _ => 1.2,
        }
    }

    fn decay_rate(self) -> f32 {
        match self {
            Kick => 6.5,
            Snare => 15.0,
            Hat => 65.0,
            OpenHat => 11.0,
            Crash => 2.4,
            Bass => 0.8,
            Keys => 1.5,
            Harp => 3.0,
            Bells => 1.8,
            Marimba => 6.0,
            Flute | Violin | Trumpet => 0.0,
        }
    }
}

pub fn pitch(note: i32) -> f32 {
    440.0 * 2f32.powf((note - 69) as f32 / 12.0)
}

fn wave(phase: f32) -> f32 {
    (phase * TAU).sin()
}

fn saw(phase: f32, step: f32) -> f32 {
    let corner = if phase < step {
        let x = phase / step;
        2.0 * x - x * x - 1.0
    } else if phase > 1.0 - step {
        let x = (phase - 1.0) / step;
        x * x + 2.0 * x + 1.0
    } else {
        0.0
    };
    2.0 * phase - 1.0 - corner
}

#[derive(Clone, Copy, Default)]
struct Filter {
    low: f32,
    band: f32,
}

impl Filter {
    fn run(&mut self, input: f32, cutoff: f32, rate: f32) -> (f32, f32) {
        let g = (std::f32::consts::PI * (cutoff / rate).min(0.45)).tan();
        let k = 1.2;
        let v = (input - self.low - (g + k) * self.band) / (1.0 + g * (g + k));
        let band = g * v + self.band;
        let low = g * band + self.low;
        self.band = g * v + band;
        self.low = g * band + low;
        (low, v)
    }
}

#[derive(Clone, Copy)]
pub struct Voice {
    pub instrument: Instrument,
    pub pan: f32,
    frequency: f32,
    strength: f32,
    hold: f32,
    age: f32,
    phases: [f32; 3],
    filter: Filter,
    noise: u32,
}

impl Voice {
    pub fn new(instrument: Instrument, note: i32, strength: f32, hold: f32, pan: f32) -> Self {
        let noise = 0x9E37_79B9 ^ (note as u32).wrapping_mul(7_919) ^ (strength * 1e6) as u32;
        Voice {
            instrument,
            pan,
            frequency: pitch(note),
            strength,
            hold,
            age: 0.0,
            phases: [0.0, 0.33, 0.71],
            filter: Filter::default(),
            noise: noise | 1,
        }
    }

    pub fn is_over(&self) -> bool {
        let released = self.age > self.hold + self.instrument.release();
        released || self.age * self.instrument.decay_rate() > 9.0
    }

    fn hiss(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    fn turn(&mut self, index: usize, frequency: f32, rate: f32) -> (f32, f32) {
        let step = frequency / rate;
        let phase = self.phases[index];
        self.phases[index] = (phase + step).fract();
        (phase, step)
    }

    fn envelope(&self) -> f32 {
        let attack = (self.age / self.instrument.attack()).min(1.0);
        let decay = (-self.age * self.instrument.decay_rate()).exp();
        let release = (1.0 - (self.age - self.hold).max(0.0) / self.instrument.release()).max(0.0);
        attack * decay * release * release
    }

    pub fn next(&mut self, rate: f32) -> f32 {
        let t = self.age;
        let f = self.frequency;
        let sound = match self.instrument {
            Kick => {
                let (phase, _) = self.turn(0, 47.0 + 150.0 * (-t * 32.0).exp(), rate);
                let click = self.hiss() * (-t * 400.0).exp() * 0.25;
                wave(phase) + click
            }
            Snare => {
                let (phase, _) = self.turn(0, 190.0, rate);
                let hiss = self.hiss();
                let (_, bright) = self.filter.run(hiss, 1_400.0, rate);
                bright * 0.8 + wave(phase) * (-t * 12.0).exp() * 0.9
            }
            Hat | OpenHat | Crash => {
                let hiss = self.hiss();
                let cutoff = if self.instrument == Crash { 4_500.0 } else { 7_500.0 };
                self.filter.run(hiss, cutoff, rate).1
            }
            Bass => {
                let (phase, step) = self.turn(0, f, rate);
                let (sub, _) = self.turn(1, f, rate);
                let cutoff = 180.0 + (300.0 + 1_500.0 * self.strength) * (-t * 7.0).exp();
                self.filter.run(saw(phase, step), cutoff, rate).0 * 0.9 + wave(sub) * 0.7
            }
            Keys => {
                let (carrier, _) = self.turn(0, f, rate);
                let (tine, _) = self.turn(1, f * 14.0, rate);
                let (body, _) = self.turn(2, f * 1.002, rate);
                let shine = wave(tine) * (-t * 9.0).exp() * 0.12 * self.strength;
                wave(carrier + shine + wave(body) * 0.16 * (-t * 2.5).exp())
            }
            Harp => {
                let (a, step) = self.turn(0, f, rate);
                let (b, other) = self.turn(1, f * 1.003, rate);
                let cutoff = f * (1.2 + 7.0 * (-t * 9.0).exp());
                self.filter.run((saw(a, step) + saw(b, other)) * 0.5, cutoff, rate).0
            }
            Bells => {
                let (carrier, _) = self.turn(0, f, rate);
                let (ring, _) = self.turn(1, f * 3.5, rate);
                wave(carrier + wave(ring) * 0.22 * (-t * 3.0).exp())
            }
            Flute => {
                let vibrato = 1.0 + 0.005 * (t * 3.0).min(1.0) * (t * 5.2 * TAU).sin();
                let (a, _) = self.turn(0, f * vibrato, rate);
                let hiss = self.hiss();
                let breath = self.filter.run(hiss, f * 2.0, rate).0 * 0.05;
                wave(a) + wave(a * 2.0) * 0.22 + wave(a * 3.0) * 0.07 + breath
            }
            Marimba => {
                let (a, _) = self.turn(0, f, rate);
                let (b, _) = self.turn(1, f * 3.98, rate);
                wave(a) + wave(b) * 0.35 * (-t * 28.0).exp()
            }
            Violin => {
                let vibrato = 1.0 + 0.004 * (t * 2.0).min(1.0) * (t * 5.6 * TAU).sin();
                let (a, x) = self.turn(0, f * vibrato, rate);
                let (b, y) = self.turn(1, f * vibrato * 1.005, rate);
                let (c, z) = self.turn(2, f * vibrato * 0.995, rate);
                self.filter.run((saw(a, x) + saw(b, y) + saw(c, z)) * 0.45, 2_600.0, rate).0
            }
            Trumpet => {
                let vibrato = 1.0 + 0.004 * (t * 2.5).min(1.0) * (t * 5.0 * TAU).sin();
                let (a, step) = self.turn(0, f * vibrato, rate);
                let swell = 1.0 - (-t * 18.0).exp();
                let cutoff = f * (1.2 + (2.0 + 2.5 * self.strength) * swell);
                self.filter.run(saw(a, step), cutoff, rate).0
            }
        };
        let level = self.envelope() * self.strength * self.instrument.volume();
        self.age += 1.0 / rate;
        sound * level
    }
}
