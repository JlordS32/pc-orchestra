use crate::instruments::{Instrument, Voice};
use crate::reverb::Reverb;

const MASTER_VOLUME: f32 = 0.85;
const MOST_VOICES: usize = 64;

pub struct Synth {
    rate: f32,
    voices: Vec<Voice>,
    reverb: Reverb,
    duck: f32,
}

impl Synth {
    pub fn new(rate: f32) -> Self {
        Synth { rate, voices: Vec::with_capacity(MOST_VOICES), reverb: Reverb::new(rate), duck: 0.0 }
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
            let mut sound = voice.next(self.rate);
            if !voice.instrument.is_drum() {
                sound *= 1.0 - self.duck;
            }
            let angle = (voice.pan + 1.0) * std::f32::consts::FRAC_PI_4;
            left += sound * angle.cos();
            right += sound * angle.sin();
            wet += sound * voice.instrument.reverb();
        }
        self.voices.retain(|voice| !voice.is_over());
        let (wet_left, wet_right) = self.reverb.run(wet);
        (((left + wet_left) * MASTER_VOLUME).tanh(), ((right + wet_right) * MASTER_VOLUME).tanh())
    }
}
