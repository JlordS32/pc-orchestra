use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instrument {
    Kick,
    Snare,
    Tom,
    Hat,
    OpenHat,
    Crash,
    Bass,
    Choir,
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
            Kick | Snare | Tom | Hat | OpenHat | Crash => "drums",
            Bass => "bass",
            Choir => "voice",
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
        matches!(self, Kick | Snare | Tom | Hat | OpenHat | Crash)
    }

    fn character(self) -> Character {
        let sound = |volume, reverb, attack, release, decay| Character { volume, reverb, attack, release, decay };
        match self {
            Kick => sound(0.62, 0.02, 0.002, 1.2, 6.5),
            Snare => sound(0.36, 0.16, 0.002, 1.2, 15.0),
            Tom => sound(0.42, 0.18, 0.002, 1.2, 8.0),
            Hat => sound(0.2, 0.06, 0.002, 1.2, 65.0),
            OpenHat => sound(0.16, 0.06, 0.002, 1.2, 11.0),
            Crash => sound(0.22, 0.16, 0.002, 1.2, 2.4),
            Bass => sound(0.28, 0.02, 0.004, 0.05, 0.8),
            Choir => sound(0.1, 0.5, 0.5, 0.9, 0.0),
            Keys => sound(0.1, 0.25, 0.002, 0.25, 1.5),
            Harp => sound(0.36, 0.45, 0.002, 1.2, 3.0),
            Bells => sound(0.14, 0.55, 0.002, 1.2, 1.8),
            Flute => sound(0.14, 0.45, 0.05, 0.12, 0.0),
            Marimba => sound(0.29, 0.25, 0.002, 1.2, 6.0),
            Violin => sound(0.18, 0.45, 0.14, 0.45, 0.0),
            Trumpet => sound(0.23, 0.35, 0.03, 0.12, 0.0),
        }
    }
}

#[derive(Clone, Copy)]
struct Character {
    volume: f32,
    reverb: f32,
    attack: f32,
    release: f32,
    decay: f32,
}

pub fn pitch(note: i32) -> f32 {
    440.0 * 2f32.powf((note - 69) as f32 / 12.0)
}

fn wave(phase: f32) -> f32 {
    let turn = phase + 1.0;
    let x = 1.0 - 2.0 * (turn - turn as i32 as f32);
    let rough = 4.0 * x * (1.0 - x.abs());
    rough + 0.225 * (rough * rough.abs() - rough)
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
    opening: f32,
    share: f32,
}

const DAMPING: f32 = 1.2;

impl Filter {
    fn tune(&mut self, cutoff: f32, rate: f32) {
        self.opening = (std::f32::consts::PI * (cutoff / rate).min(0.45)).tan();
        self.share = 1.0 / (1.0 + self.opening * (self.opening + DAMPING));
    }

    fn run(&mut self, input: f32) -> (f32, f32) {
        let high = (input - self.low - (self.opening + DAMPING) * self.band) * self.share;
        let band = self.opening * high + self.band;
        let low = self.opening * band + self.low;
        self.band = self.opening * high + band;
        self.low = self.opening * band + low;
        (low, high)
    }
}

const SAMPLES_PER_ADJUSTMENT: u32 = 16;

#[derive(Clone, Copy)]
pub struct Voice {
    pub instrument: Instrument,
    pub left: f32,
    pub right: f32,
    pub reverb: f32,
    character: Character,
    frequency: f32,
    strength: f32,
    hold: f32,
    age: f32,
    phases: [f32; 3],
    steps: [f32; 3],
    filter: Filter,
    shine: f32,
    level: f32,
    level_step: f32,
    until_adjustment: u32,
    noise: u32,
}

impl Voice {
    pub fn new(instrument: Instrument, note: i32, strength: f32, hold: f32, pan: f32) -> Self {
        let noise = 0x9E37_79B9 ^ (note as u32).wrapping_mul(7_919) ^ (strength * 1e6) as u32;
        let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        let character = instrument.character();
        Voice {
            instrument,
            left: angle.cos(),
            right: angle.sin(),
            reverb: character.reverb,
            character,
            frequency: pitch(note),
            strength,
            hold,
            age: 0.0,
            phases: [0.0, 0.33, 0.71],
            steps: [0.0; 3],
            filter: Filter::default(),
            shine: 0.0,
            level: 0.0,
            level_step: 0.0,
            until_adjustment: 0,
            noise: noise | 1,
        }
    }

    pub fn is_over(&self) -> bool {
        self.age > self.hold + self.character.release || self.age * self.character.decay > 9.0
    }

    fn hiss(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    fn envelope(&self, age: f32) -> f32 {
        let Character { attack, release, decay, volume, .. } = self.character;
        let rise = (age / attack).min(1.0);
        let fall = (1.0 - (age - self.hold).max(0.0) / release).max(0.0);
        rise * (-age * decay).exp() * fall * fall * self.strength * volume
    }

    fn adjust(&mut self, rate: f32) {
        let t = self.age;
        let f = self.frequency;
        let vibrato = |speed: f32, depth: f32| 1.0 + depth * (t * 2.5).min(1.0) * (t * speed * TAU).sin();
        let falling = |speed: f32| (-t * speed).exp();
        let (pitches, cutoff, shine) = match self.instrument {
            Kick => ([47.0 + 150.0 * falling(32.0), 0.0, 0.0], 1_000.0, falling(300.0) * 0.4),
            Snare => ([190.0, 0.0, 0.0], 1_400.0, falling(12.0) * 0.9),
            Tom => ([f * (1.0 + 0.6 * falling(18.0)), 0.0, 0.0], 1_000.0, falling(60.0) * 0.2),
            Hat | OpenHat => ([0.0; 3], 7_500.0, 0.0),
            Crash => ([0.0; 3], 4_500.0, 0.0),
            Bass => ([f, f, 0.0], 260.0 + (500.0 + 1_900.0 * self.strength) * falling(7.0), 0.0),
            Choir => {
                let sway = vibrato(4.6, 0.004);
                ([f * sway, f * sway * 1.004, f * sway * 0.996], 900.0 + 500.0 * self.strength, 0.0)
            }
            Keys => ([f, f * 14.0, f * 1.002], 1_000.0, falling(9.0) * 0.12 * self.strength),
            Harp => ([f, f * 1.003, 0.0], f * (1.4 + 9.0 * falling(8.0)), 0.0),
            Bells => ([f, f * 3.5, 0.0], 1_000.0, falling(3.0) * 0.22),
            Flute => ([f * vibrato(5.2, 0.005), 0.0, 0.0], f * 2.0, 0.0),
            Marimba => ([f, f * 3.98, 0.0], 1_000.0, falling(28.0) * 0.4),
            Violin => {
                let sway = vibrato(5.6, 0.004);
                ([f * sway, f * sway * 1.005, f * sway * 0.995], 3_600.0, 0.0)
            }
            Trumpet => {
                let swell = 1.0 - falling(18.0);
                ([f * vibrato(5.0, 0.004), 0.0, 0.0], f * (1.4 + (2.4 + 3.0 * self.strength) * swell), 0.0)
            }
        };
        self.steps = pitches.map(|pitch| pitch / rate);
        self.shine = shine;
        self.filter.tune(cutoff, rate);
        let ahead = self.envelope(t + SAMPLES_PER_ADJUSTMENT as f32 / rate);
        self.level_step = (ahead - self.level) / SAMPLES_PER_ADJUSTMENT as f32;
        self.until_adjustment = SAMPLES_PER_ADJUSTMENT;
    }

    pub fn next_sample(&mut self, rate: f32) -> f32 {
        if self.until_adjustment == 0 {
            self.adjust(rate);
        }
        self.until_adjustment -= 1;
        let [a, b, c] = self.phases;
        let [x, y, z] = self.steps;
        let shine = self.shine;
        let sound = match self.instrument {
            Kick | Tom => wave(a) + self.hiss() * shine,
            Snare => {
                let hiss = self.hiss();
                self.filter.run(hiss).1 * 0.8 + wave(a) * shine
            }
            Hat | OpenHat | Crash => {
                let hiss = self.hiss();
                self.filter.run(hiss).1
            }
            Bass => self.filter.run(saw(a, x)).0 * 1.1 + wave(b) * 0.6,
            Choir => {
                let (low, high) = self.filter.run((saw(a, x) + saw(b, y) + saw(c, z)) * 0.5);
                low + high * 0.05
            }
            Keys => wave(a + wave(b) * shine + wave(c) * 0.12),
            Harp => self.filter.run((saw(a, x) + saw(b, y)) * 0.5).0,
            Bells => wave(a + wave(b) * shine),
            Flute => {
                let hiss = self.hiss();
                wave(a) + wave(a * 2.0) * 0.25 + wave(a * 3.0) * 0.1 + self.filter.run(hiss).0 * 0.06
            }
            Marimba => wave(a) + wave(b) * shine,
            Violin => self.filter.run((saw(a, x) + saw(b, y) + saw(c, z)) * 0.45).0,
            Trumpet => self.filter.run(saw(a, x)).0,
        };
        for (phase, step) in self.phases.iter_mut().zip(self.steps) {
            *phase += step;
            if *phase >= 1.0 {
                *phase -= 1.0;
            }
        }
        self.level += self.level_step;
        self.age += 1.0 / rate;
        sound * self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quick_sine_is_close_to_the_real_one() {
        for step in -90..300 {
            let phase = step as f32 / 100.0;
            assert!((wave(phase) - (phase * TAU).sin()).abs() < 0.002, "at {phase}");
        }
    }

    #[test]
    fn notes_have_the_right_pitch() {
        assert_eq!(pitch(69), 440.0);
        assert!((pitch(60) - 261.63).abs() < 0.01);
    }
}
