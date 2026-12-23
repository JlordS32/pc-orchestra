#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feel {
    Relaxed,
    Driving,
    Gentle,
    Marching,
}

pub struct Chord {
    pub root: i32,
    pub tones: [i32; 4],
}

pub const BARS: usize = 8;

pub struct Style {
    pub name: &'static str,
    pub feel: Feel,
    pub calm_tempo: f32,
    pub extra_tempo: f32,
    pub swing: f32,
    pub sections: [[Chord; BARS]; 2],
}

const fn chord(root: i32, tones: [i32; 4]) -> Chord {
    Chord { root, tones }
}

const C: Chord = chord(36, [55, 60, 64, 67]);
const C_MAJOR_7: Chord = chord(36, [55, 59, 60, 64]);
const D_MINOR: Chord = chord(38, [57, 60, 62, 65]);
const E_MINOR: Chord = chord(28, [55, 59, 62, 64]);
const F: Chord = chord(29, [57, 60, 64, 65]);
const G: Chord = chord(31, [55, 59, 62, 67]);
const A_MINOR: Chord = chord(33, [57, 60, 64, 67]);

pub const STYLES: [Style; 4] = [
    Style {
        name: "Daydream",
        feel: Feel::Relaxed,
        calm_tempo: 84.0,
        extra_tempo: 40.0,
        swing: 0.08,
        sections: [[A_MINOR, F, C, G, A_MINOR, F, D_MINOR, E_MINOR], [F, G, E_MINOR, A_MINOR, F, G, C, C]],
    },
    Style {
        name: "Night Drive",
        feel: Feel::Driving,
        calm_tempo: 100.0,
        extra_tempo: 28.0,
        swing: 0.0,
        sections: [[A_MINOR, A_MINOR, F, F, C, C, G, G], [F, F, A_MINOR, A_MINOR, D_MINOR, D_MINOR, E_MINOR, E_MINOR]],
    },
    Style {
        name: "Lullaby",
        feel: Feel::Gentle,
        calm_tempo: 66.0,
        extra_tempo: 26.0,
        swing: 0.12,
        sections: [
            [C_MAJOR_7, F, C_MAJOR_7, F, A_MINOR, D_MINOR, G, C_MAJOR_7],
            [F, E_MINOR, D_MINOR, C_MAJOR_7, F, E_MINOR, D_MINOR, G],
        ],
    },
    Style {
        name: "Grand Finale",
        feel: Feel::Marching,
        calm_tempo: 92.0,
        extra_tempo: 48.0,
        swing: 0.0,
        sections: [[D_MINOR, D_MINOR, F, C, D_MINOR, D_MINOR, G, A_MINOR], [F, C, G, D_MINOR, F, C, E_MINOR, A_MINOR]],
    },
];
const KEY_CHANGES: [i32; 4] = [0, 0, 3, -2];

pub struct Moment {
    pub round: usize,
    pub bar: usize,
    pub step: usize,
    pub key: i32,
}

pub const STEPS_PER_BAR: usize = 16;

impl Moment {
    pub fn new(bar: usize, step: usize) -> Self {
        let round = bar / BARS;
        Moment { round, bar: bar % BARS, step, key: KEY_CHANGES[round / 2 % KEY_CHANGES.len()] }
    }
}

impl Style {
    pub fn chord(&self, moment: &Moment) -> Chord {
        let chord = &self.sections[moment.round % 2][moment.bar];
        Chord { root: chord.root + moment.key, tones: chord.tones.map(|tone| tone + moment.key) }
    }
}
