use crate::instruments::{Instrument, Instrument::*};

pub const STEPS_PER_BAR: usize = 16;
const BARS: usize = 8;

struct Chord {
    root: i32,
    tones: [i32; 4],
}

const SONG: [Chord; BARS] = [
    Chord { root: 33, tones: [57, 60, 64, 67] },
    Chord { root: 29, tones: [57, 60, 64, 65] },
    Chord { root: 36, tones: [55, 60, 64, 67] },
    Chord { root: 31, tones: [55, 59, 62, 67] },
    Chord { root: 33, tones: [57, 60, 64, 67] },
    Chord { root: 29, tones: [57, 60, 64, 65] },
    Chord { root: 38, tones: [57, 60, 62, 65] },
    Chord { root: 28, tones: [55, 59, 62, 64] },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub instrument: Instrument,
    pub pitch: i32,
    pub strength: f32,
    pub steps: f32,
}

fn note(instrument: Instrument, pitch: i32, strength: f32, steps: f32) -> Note {
    Note { instrument, pitch, strength, steps }
}

fn dice(seed: u32, salt: usize) -> f32 {
    let mut x = seed ^ (salt as u32).wrapping_mul(0x9E37_79B9);
    x = (x ^ (x >> 16)).wrapping_mul(0x45D9_F3B5);
    x = (x ^ (x >> 16)).wrapping_mul(0x45D9_F3B5);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

fn chord(bar: usize) -> &'static Chord {
    &SONG[bar % BARS]
}

pub fn drums(level: f32, bar: usize, step: usize) -> Vec<Note> {
    let mut notes = Vec::new();
    let strength = 0.45 + 0.55 * level;
    let on_beat = step.is_multiple_of(4);
    let last_bar = bar % 4 == 3;
    let kick = match step {
        0 => true,
        8 => true,
        3 | 11 => level <= 0.12,
        4 | 12 => level > 0.55,
        10 => level > 0.4,
        7 => level > 0.75,
        _ => false,
    };
    let filling = last_bar && level > 0.6 && step >= 12;
    if kick {
        let echo = matches!(step, 3 | 11);
        notes.push(note(Kick, 36, if echo { strength * 0.6 } else { strength }, 4.0));
    }
    if matches!(step, 4 | 12) && level > 0.2 {
        notes.push(note(Snare, 38, strength, 2.0));
    } else if filling {
        notes.push(note(Snare, 38, 0.5 + 0.12 * (step - 12) as f32, 1.0));
    } else if matches!(step, 7 | 9 | 15) && level > 0.7 {
        notes.push(note(Snare, 38, 0.25, 1.0));
    }
    let hat = match step % 4 {
        2 => level > 0.16,
        0 => level > 0.32,
        _ => level > 0.5,
    };
    if step % 4 == 2 && level > 0.65 {
        notes.push(note(OpenHat, 46, strength, 2.0));
    } else if hat {
        let accent = if on_beat { 0.9 } else { 0.6 };
        notes.push(note(Hat, 42, strength * accent, 1.0));
    }
    if step == 0 && bar.is_multiple_of(4) && level > 0.5 {
        notes.push(note(Crash, 49, strength, 16.0));
    }
    notes
}

pub fn bass(level: f32, bar: usize, step: usize) -> Option<Note> {
    let root = chord(bar).root;
    if level < 0.04 {
        return None;
    }
    let strength = 0.45 + 0.55 * level;
    let played = |pitch: i32, steps: f32| Some(note(Bass, pitch, strength, steps));
    if level < 0.3 {
        return match step {
            0 => played(root, 6.0),
            10 => played(root, 4.0),
            _ => None,
        };
    }
    if level < 0.6 {
        return match step {
            0 | 3 | 6 | 8 | 11 => played(root, 2.0),
            14 => played(root + 7, 1.5),
            _ => None,
        };
    }
    match step % 4 {
        0 => played(root, 0.9),
        2 => played(root + 12, 0.9),
        _ if level > 0.8 => played(root, 0.7),
        _ => None,
    }
}

fn rhythm(seed: u32, step: usize) -> f32 {
    let weight = match step {
        0 => 0.0,
        8 => 0.12,
        4 | 12 => 0.22,
        s if s % 2 == 0 => 0.35,
        _ => 0.6,
    };
    weight + 0.4 * dice(seed, step)
}

pub fn part(instrument: Instrument, seed: u32, level: f32, bar: usize, step: usize) -> Vec<Note> {
    if level < 0.02 {
        return Vec::new();
    }
    let tones = &chord(bar).tones;
    let strength = 0.4 + 0.6 * level;
    let phrase = seed.wrapping_add((bar / 4 % 2) as u32);
    match instrument {
        Violin => {
            let long = level < 0.55;
            if step != 0 && (long || step != 8) {
                return Vec::new();
            }
            let steps = if long { 15.0 } else { 7.0 };
            let first = (seed as usize + step / 8) % 4;
            vec![
                note(Violin, tones[first] + 12, strength, steps),
                note(Violin, tones[(first + 2) % 4] + 12, strength * 0.8, steps),
            ]
        }
        Keys => {
            if rhythm(phrase, step) > 0.12 + 0.5 * level {
                return Vec::new();
            }
            tones[..3].iter().map(|tone| note(Keys, *tone, strength, 3.0)).collect()
        }
        Flute | Trumpet => {
            if step % 2 == 1 || rhythm(phrase, step) > 0.14 + 0.5 * level {
                return Vec::new();
            }
            let tone = tones[(dice(phrase, step + 40) * 4.0) as usize % 4];
            let octave = if instrument == Flute { 12 } else { 0 };
            let steps = if level < 0.4 { 6.0 } else { 2.5 };
            vec![note(instrument, tone + octave, strength, steps)]
        }
        _ => {
            if rhythm(phrase, step) > 0.12 + 0.9 * level {
                return Vec::new();
            }
            let climb = (dice(phrase, step + 80) * 8.0) as usize % 8;
            let octave = match instrument {
                Bells => 24,
                Harp => 12,
                _ => 0,
            };
            let pitch = tones[climb % 4] + octave + if climb >= 4 && instrument != Bells { 12 } else { 0 };
            vec![note(instrument, pitch, strength * (0.8 + 0.2 * dice(seed, step + 120)), 3.0)]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruments::PLAYERS;

    const SCALE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

    fn count(level: f32, play: impl Fn(f32, usize, usize) -> usize) -> usize {
        (0..BARS).flat_map(|bar| (0..STEPS_PER_BAR).map(move |step| (bar, step))).map(|(b, s)| play(level, b, s)).sum()
    }

    #[test]
    fn busier_means_more_notes() {
        let drummed = |level| count(level, |l, b, s| drums(l, b, s).len());
        assert!(drummed(0.05) < drummed(0.4) && drummed(0.4) < drummed(0.9));
        let bassed = |level| count(level, |l, b, s| bass(l, b, s).iter().count());
        assert!(bassed(0.1) < bassed(0.5) && bassed(0.5) < bassed(0.9));
        for instrument in PLAYERS {
            let played = |level| count(level, |l, b, s| part(instrument, 77, l, b, s).len());
            assert!(played(0.1) > 0, "{instrument:?} never plays quietly");
            assert!(played(0.1) < played(0.9), "{instrument:?} does not get busier");
        }
    }

    #[test]
    fn silence_is_silent() {
        assert_eq!(count(0.0, |l, b, s| bass(l, b, s).iter().count()), 0);
        for instrument in PLAYERS {
            assert_eq!(count(0.0, |l, b, s| part(instrument, 5, l, b, s).len()), 0);
        }
    }

    #[test]
    fn every_note_is_in_key() {
        for seed in 0..50 {
            for instrument in PLAYERS {
                for bar in 0..BARS {
                    for step in 0..STEPS_PER_BAR {
                        let notes = part(instrument, seed, 1.0, bar, step);
                        for played in notes.iter().chain(bass(1.0, bar, step).iter()) {
                            assert!(SCALE.contains(&played.pitch.rem_euclid(12)), "{played:?}");
                        }
                    }
                }
            }
        }
    }
}
