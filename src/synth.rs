use crate::instruments::{Instrument, Voice};
use crate::reverb::{audible, Reverb};

const MASTER_VOLUME: f32 = 0.85;
const LEAN_SPEED: f32 = 30.0;
const MOST_VOICES: usize = 64;

pub struct Synth {
    rate: f32,
    voices: Vec<Voice>,
    reverb: Reverb,
    duck: f32,
    lean: [f32; 2],
}

impl Synth {
    pub fn new(rate: f32) -> Self {
        Synth { rate, voices: Vec::with_capacity(MOST_VOICES), reverb: Reverb::new(rate), duck: 0.0, lean: [0.0; 2] }
    }

    pub fn play(&mut self, voice: Voice) {
        if voice.instrument == Instrument::Kick {
            self.duck = 0.45;
        }
        if self.voices.len() == MOST_VOICES {
            self.voices.remove(0);
        }
        self.voices.push(voice);
    }

    pub fn next_sample(&mut self) -> (f32, f32) {
        let (mut left, mut right, mut wet) = (0.0, 0.0, 0.0);
        self.duck *= 1.0 - 9.0 / self.rate;
        for voice in &mut self.voices {
            let mut sound = voice.next_sample(self.rate);
            if !voice.instrument.is_drum() {
                sound *= 1.0 - self.duck;
            }
            left += sound * voice.left;
            right += sound * voice.right;
            wet += sound * voice.reverb;
        }
        self.voices.retain(|voice| !voice.is_over());
        let (wet_left, wet_right) = self.reverb.run(wet);
        (self.finish(0, left + wet_left), self.finish(1, right + wet_right))
    }

    fn finish(&mut self, side: usize, sound: f32) -> f32 {
        let lean = &mut self.lean[side];
        *lean = audible(*lean + (sound - *lean) * LEAN_SPEED / self.rate);
        ((sound - *lean) * MASTER_VOLUME).tanh()
    }
}
