const COMBS: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const SPREADERS: [usize; 4] = [556, 441, 341, 225];
const STEREO_GAP: usize = 23;
const TUNED_FOR: f32 = 44_100.0;
const LENGTH: f32 = 0.84;
const DAMPING: f32 = 0.35;
const SILENCE: f32 = 1e-15;

pub fn audible(value: f32) -> f32 {
    if value.abs() < SILENCE {
        0.0
    } else {
        value
    }
}

struct Line {
    buffer: Vec<f32>,
    position: usize,
    dull: f32,
}

impl Line {
    fn new(length: usize) -> Self {
        Line { buffer: vec![0.0; length.max(1)], position: 0, dull: 0.0 }
    }

    fn swap(&mut self, value: f32) {
        self.buffer[self.position] = audible(value);
        self.position = (self.position + 1) % self.buffer.len();
    }

    fn comb(&mut self, input: f32) -> f32 {
        let output = self.buffer[self.position];
        self.dull = audible(output * (1.0 - DAMPING) + self.dull * DAMPING);
        self.swap(input + self.dull * LENGTH);
        output
    }

    fn spread(&mut self, input: f32) -> f32 {
        let delayed = self.buffer[self.position];
        self.swap(input + delayed * 0.5);
        delayed - input
    }
}

struct Side {
    combs: Vec<Line>,
    spreaders: Vec<Line>,
}

impl Side {
    fn new(rate: f32, gap: usize) -> Self {
        let lines = |lengths: &[usize]| {
            lengths.iter().map(|length| Line::new(((length + gap) as f32 * rate / TUNED_FOR) as usize)).collect()
        };
        Side { combs: lines(&COMBS), spreaders: lines(&SPREADERS) }
    }

    fn run(&mut self, input: f32) -> f32 {
        let sum = self.combs.iter_mut().map(|comb| comb.comb(input)).sum();
        self.spreaders.iter_mut().fold(sum, |sound, spreader| spreader.spread(sound))
    }
}

pub struct Reverb {
    left: Side,
    right: Side,
}

impl Reverb {
    pub fn new(rate: f32) -> Self {
        Reverb { left: Side::new(rate, 0), right: Side::new(rate, STEREO_GAP) }
    }

    pub fn run(&mut self, input: f32) -> (f32, f32) {
        let input = input * 0.06;
        (self.left.run(input), self.right.run(input))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_echo_ends_in_real_silence() {
        let mut reverb = Reverb::new(8_000.0);
        reverb.run(1.0);
        for _ in 0..8_000 * 20 {
            reverb.run(0.0);
        }
        assert_eq!(reverb.run(0.0), (0.0, 0.0));
        assert!(reverb.left.combs.iter().all(|line| line.dull == 0.0 && line.buffer.iter().all(|value| *value == 0.0)));
    }
}
