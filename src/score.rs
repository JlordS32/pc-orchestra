use crate::instruments::{Instrument, Instrument::*};
use crate::styles::{Feel, Moment, Style, STEPS_PER_BAR};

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

struct Beat {
    kick: f32,
    snare: f32,
    hat: f32,
    tom: f32,
}

const SILENT: Beat = Beat { kick: 0.0, snare: 0.0, hat: 0.0, tom: 0.0 };

fn beat(feel: Feel, level: f32, step: usize) -> Beat {
    let from = |start: f32, strength: f32| if level > start { strength } else { 0.0 };
    let resting = level <= 0.12;
    if resting {
        let kick = match step {
            0 | 8 => 1.0,
            3 | 11 => 0.6,
            _ => 0.0,
        };
        return Beat { kick, ..SILENT };
    }
    match feel {
        Feel::Relaxed => Beat {
            kick: match step {
                0 | 8 => 1.0,
                10 => from(0.4, 0.8),
                4 | 12 => from(0.55, 0.9),
                7 => from(0.75, 0.7),
                _ => 0.0,
            },
            snare: match step {
                4 | 12 => from(0.2, 1.0),
                7 | 9 | 15 => from(0.7, 0.3),
                _ => 0.0,
            },
            hat: match step % 4 {
                2 => from(0.16, 0.7),
                0 => from(0.32, 0.9),
                _ => from(0.5, 0.5),
            },
            tom: 0.0,
        },
        Feel::Driving => Beat {
            kick: match step {
                0 | 8 => 1.0,
                4 | 12 => from(0.25, 1.0),
                14 => from(0.7, 0.6),
                _ => 0.0,
            },
            snare: if matches!(step, 4 | 12) { from(0.18, 1.0) } else { 0.0 },
            hat: match step % 4 {
                2 => from(0.14, 0.9),
                0 => from(0.45, 0.5),
                _ => from(0.6, 0.6),
            },
            tom: 0.0,
        },
        Feel::Gentle => Beat {
            kick: if matches!(step, 0 | 8) { 0.7 } else { 0.0 },
            snare: if step == 8 { from(0.5, 0.35) } else { 0.0 },
            hat: match step % 4 {
                0 => from(0.2, 0.5),
                2 => from(0.45, 0.4),
                _ => from(0.75, 0.3),
            },
            tom: if matches!(step, 6 | 14) { from(0.65, 0.4) } else { 0.0 },
        },
        Feel::Marching => Beat {
            kick: match step {
                0 | 8 => 1.0,
                6 | 14 => from(0.5, 0.8),
                _ => 0.0,
            },
            snare: match step {
                4 | 12 => from(0.3, 1.0),
                2 | 3 | 10 | 11 => from(0.6, 0.45),
                _ => 0.0,
            },
            hat: if step.is_multiple_of(4) { from(0.4, 0.8) } else { 0.0 },
            tom: match step {
                0 | 3 | 6 => from(0.15, 0.9),
                8 | 11 | 14 => from(0.25, 0.8),
                10 | 12 | 13 => from(0.7, 0.7),
                _ => 0.0,
            },
        },
    }
}

pub fn drums(style: &Style, level: f32, moment: &Moment) -> Vec<Note> {
    let mut notes = Vec::new();
    let step = moment.step;
    let strength = 0.45 + 0.55 * level;
    let gentle = style.feel == Feel::Gentle;
    let mut hit = |instrument, pitch, accent: f32, steps| {
        if accent > 0.0 {
            notes.push(note(instrument, pitch, strength * accent, steps));
        }
    };
    let beat = beat(style.feel, level, step);
    let filling = moment.bar % 4 == 3 && step >= 12 && level > 0.6 && !gentle;
    let fill = if filling { 0.5 + 0.12 * (step - 12) as f32 } else { 0.0 };
    hit(Kick, 36, beat.kick, 4.0);
    hit(Snare, 38, beat.snare.max(fill), 2.0);
    hit(Tom, 45 - (step % 8) as i32, beat.tom, 3.0);
    if step % 4 == 2 && level > 0.65 && !gentle {
        hit(OpenHat, 46, 1.0, 2.0);
    } else {
        hit(Hat, 42, beat.hat, 1.0);
    }
    if step == 0 && moment.bar.is_multiple_of(4) && level > 0.5 && !gentle {
        hit(Crash, 49, 1.0, 16.0);
    }
    notes
}

pub fn bass(style: &Style, level: f32, moment: &Moment) -> Option<Note> {
    if level < 0.04 {
        return None;
    }
    let root = style.chord(moment).root;
    let step = moment.step;
    let (interval, steps) = match style.feel {
        _ if level < 0.3 => match step {
            0 => (0, 6.0),
            10 => (0, 4.0),
            _ => return None,
        },
        Feel::Gentle => match step {
            0 => (0, 6.0),
            8 => (7, 4.0),
            12 if level > 0.6 => (12, 3.0),
            4 if level > 0.6 => (12, 3.0),
            _ => return None,
        },
        Feel::Driving if level < 0.6 => {
            if step % 2 == 1 {
                return None;
            }
            (0, 1.6)
        }
        Feel::Marching if level < 0.6 => match step {
            0 | 8 => (0, 2.5),
            3 | 6 | 11 | 14 => (0, 1.5),
            _ => return None,
        },
        _ if level < 0.6 => match step {
            0 | 3 | 6 | 8 | 11 => (0, 2.0),
            14 => (7, 1.5),
            _ => return None,
        },
        _ => match step % 4 {
            0 => (0, 0.9),
            2 => (12, 0.9),
            _ if level > 0.8 => (0, 0.7),
            _ => return None,
        },
    };
    Some(note(Bass, root + interval, 0.45 + 0.55 * level, steps))
}

pub fn choir(style: &Style, level: f32, moment: &Moment) -> Vec<Note> {
    if level < 0.04 || moment.step != 0 {
        return Vec::new();
    }
    let tones = style.chord(moment).tones;
    let voices = if level < 0.45 { 2 } else { 3 };
    tones.iter().take(voices).map(|tone| note(Choir, *tone, 0.3 + 0.7 * level, 15.5)).collect()
}

fn weight(seed: u32, step: usize) -> f32 {
    let place = match step {
        0 => 0.0,
        8 => 0.12,
        4 | 12 => 0.22,
        s if s % 2 == 0 => 0.35,
        _ => 0.6,
    };
    place + 0.4 * dice(seed, step)
}

fn plays(seed: u32, step: usize, threshold: f32, only_even: bool) -> bool {
    let steps = || (0..STEPS_PER_BAR).filter(|step| !only_even || step % 2 == 0);
    let first = steps().min_by(|a, b| weight(seed, *a).total_cmp(&weight(seed, *b)));
    steps().any(|allowed| allowed == step) && (first == Some(step) || weight(seed, step) <= threshold)
}

pub fn entrance(instrument: Instrument, style: &Style, moment: &Moment, step: usize) -> Note {
    let tones = style.chord(moment).tones;
    note(instrument, tones[step % 4] + 12, 0.65 + 0.08 * step as f32, 2.0)
}

pub fn part(instrument: Instrument, seed: u32, style: &Style, level: f32, moment: &Moment) -> Vec<Note> {
    if level < 0.02 {
        return Vec::new();
    }
    let step = moment.step;
    let tones = style.chord(moment).tones;
    let strength = 0.4 + 0.6 * level;
    let phrase = seed.wrapping_add((moment.round % 2 * 2 + moment.bar / 4) as u32);
    let tune = phrase.wrapping_add((moment.round / 2 % 3 * 101) as u32);
    match instrument {
        Violin => {
            let long = level < 0.55;
            if step != 0 && (long || step != 8) {
                return Vec::new();
            }
            let steps = if long { 15.0 } else { 7.0 };
            let first = (tune as usize + step / 8 + moment.bar) % 4;
            vec![
                note(Violin, tones[first] + 12, strength, steps),
                note(Violin, tones[(first + 2) % 4] + 12, strength * 0.8, steps),
            ]
        }
        Keys => {
            if !plays(phrase, step, 0.12 + 0.5 * level, false) {
                return Vec::new();
            }
            tones[..3].iter().map(|tone| note(Keys, *tone, strength, 3.0)).collect()
        }
        Flute | Trumpet => {
            if !plays(phrase, step, 0.14 + 0.5 * level, true) {
                return Vec::new();
            }
            let tone = tones[(dice(tune, step + 40) * 4.0) as usize % 4];
            let octave = if instrument == Flute { 12 } else { 0 };
            let steps = if level < 0.4 { 6.0 } else { 2.5 };
            vec![note(instrument, tone + octave, strength, steps)]
        }
        _ => {
            if !plays(phrase, step, 0.12 + 0.9 * level, false) {
                return Vec::new();
            }
            let climb = (dice(tune, step + 80) * 8.0) as usize % 8;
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
    use crate::styles::{BARS, STYLES};

    const SCALE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

    fn moments(bars: usize) -> impl Iterator<Item = Moment> {
        (0..bars).flat_map(|bar| (0..STEPS_PER_BAR).map(move |step| Moment::new(bar, step)))
    }

    fn count(play: impl Fn(&Moment) -> usize) -> usize {
        moments(BARS * 2).map(|moment| play(&moment)).sum()
    }

    #[test]
    fn busier_means_more_notes() {
        for style in &STYLES {
            let drummed = |level| count(|moment| drums(style, level, moment).len());
            assert!(drummed(0.05) < drummed(0.4) && drummed(0.4) < drummed(0.9), "{}", style.name);
            let bassed = |level| count(|moment| bass(style, level, moment).iter().count());
            assert!(bassed(0.1) < bassed(0.5) && bassed(0.5) < bassed(0.9), "{}", style.name);
            for instrument in PLAYERS {
                let played = |level| count(|moment| part(instrument, 77, style, level, moment).len());
                assert!(played(0.1) < played(0.9), "{instrument:?} does not get busier");
            }
        }
    }

    #[test]
    fn every_bar_has_a_note_from_the_quietest_app() {
        for seed in 0..500u32 {
            let seed = seed.wrapping_mul(2_654_435_761);
            for instrument in PLAYERS {
                for bar in 0..BARS * 2 {
                    let notes: usize = (0..STEPS_PER_BAR)
                        .map(|step| part(instrument, seed, &STYLES[0], 0.03, &Moment::new(bar, step)).len())
                        .sum();
                    assert!(notes > 0, "{instrument:?} with seed {seed} is silent in bar {bar}");
                }
            }
        }
    }

    #[test]
    fn silence_is_silent() {
        for style in &STYLES {
            assert_eq!(count(|moment| bass(style, 0.0, moment).iter().count()), 0);
            assert_eq!(count(|moment| choir(style, 0.0, moment).len()), 0);
            for instrument in PLAYERS {
                assert_eq!(count(|moment| part(instrument, 5, style, 0.0, moment).len()), 0);
            }
        }
    }

    #[test]
    fn every_note_is_in_key() {
        for style in &STYLES {
            for moment in moments(BARS * 8) {
                let mut notes = choir(style, 1.0, &moment);
                notes.extend(bass(style, 1.0, &moment));
                for instrument in PLAYERS {
                    notes.push(entrance(instrument, style, &moment, moment.step));
                    for seed in 0..12 {
                        notes.extend(part(instrument, seed, style, 1.0, &moment));
                    }
                }
                for played in notes {
                    assert!(SCALE.contains(&(played.pitch - moment.key).rem_euclid(12)), "{played:?}");
                }
            }
        }
    }

    #[test]
    fn the_second_time_round_is_different() {
        let round = |first: usize| -> Vec<i32> {
            (first * BARS..(first + 1) * BARS)
                .flat_map(|bar| (0..STEPS_PER_BAR).map(move |step| Moment::new(bar, step)))
                .flat_map(|moment| part(Harp, 9, &STYLES[0], 0.7, &moment))
                .map(|note| note.pitch)
                .collect()
        };
        assert_ne!(round(0), round(1));
        assert_ne!(round(0), round(2));
    }
}
