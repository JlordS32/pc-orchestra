use crate::instruments::{Instrument, Instrument::*};
use crate::paint::*;
use macroquad::prelude::Color;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub energy: f32,
    pub beat: usize,
    pub awake: bool,
    pub blink: bool,
}

struct Body {
    top: f32,
    bottom: f32,
    tall: f32,
    square: f32,
}

const fn body(top: f32, bottom: f32, tall: f32, square: f32) -> Body {
    Body { top, bottom, tall, square }
}

fn body_of(instrument: Instrument) -> Body {
    match instrument {
        Kick | Snare | Tom | Hat | OpenHat | Crash => body(38.0, 42.0, 118.0, 0.7),
        Bass => body(27.0, 32.0, 116.0, 0.66),
        Choir => body(36.0, 40.0, 104.0, 0.86),
        Keys => body(36.0, 36.0, 100.0, 0.5),
        Harp => body(24.0, 40.0, 108.0, 0.8),
        Bells => body(34.0, 36.0, 92.0, 0.9),
        Flute => body(27.0, 29.0, 112.0, 0.82),
        Marimba => body(40.0, 36.0, 96.0, 0.66),
        Violin => body(27.0, 39.0, 104.0, 0.9),
        Trumpet => body(40.0, 30.0, 102.0, 0.74),
    }
}

pub fn color_of(instrument: Instrument) -> Color {
    match instrument {
        Kick | Snare | Tom | Hat | OpenHat | Crash => CORAL,
        Bass => color(0x5B8DFF),
        Choir => MINT,
        Keys => color(0xFF9B42),
        Harp => color(0x63D3F0),
        Bells => color(0xFF9CCB),
        Flute => color(0x9BDD5E),
        Marimba => color(0xFF6F91),
        Violin => color(0xB18AFF),
        Trumpet => SUN,
    }
}

pub fn draw(canvas: &Canvas, instrument: Instrument, pose: Pose) {
    let (x, floor) = (0.0, 0.0);
    let skin = color_of(instrument);
    let shape = body_of(instrument);
    let hop = pose.energy * 14.0;
    let squash = pose.energy * 4.0;
    let y = floor - hop;
    canvas.oval(x, floor, 50.0 - hop * 0.6, 9.0, fade(INK, 0.3));
    canvas.inked_oval(x - 17.0, floor - 4.0 - hop * 0.4, 13.0, 6.0, darker(skin));
    canvas.inked_oval(x + 17.0, floor - 4.0 - hop * 0.4, 13.0, 6.0, darker(skin));
    let tall = shape.tall - squash;
    canvas.shape(&torso(&shape, y - 5.0, tall, OUTLINE), INK);
    canvas.shape(&torso(&shape, y - 5.0, tall, 0.0), skin);
    canvas.oval(x - shape.top * 0.55, y - tall + 18.0, 5.0, 10.0, fade(PAPER, 0.45));
    let eyes = y - tall + 28.0;
    face(canvas, x, eyes, pose);
    accessory(canvas, instrument, shape.top, y - 5.0 - tall, eyes, skin, pose);
    match instrument {
        Bass => upright(canvas, x, y, skin, pose),
        Choir => microphone(canvas, x, floor, y, skin, pose),
        Violin => fiddle(canvas, x, y, skin, pose),
        Keys => keyboard(canvas, x, y, floor, skin, pose),
        Marimba => bars(canvas, x, y, floor, skin, pose),
        Harp => harp(canvas, x, y, skin, pose),
        Bells => bells(canvas, x, y, skin, pose),
        Flute => flute(canvas, x, y, skin, pose),
        Trumpet => trumpet(canvas, x, y, skin, pose),
        Kick | Snare | Tom | Hat | OpenHat | Crash => kit(canvas, x, y, floor, skin, pose),
    }
}

fn torso(shape: &Body, feet: f32, tall: f32, grow: f32) -> Vec<(f32, f32)> {
    let middle = feet - tall / 2.0;
    (0..48)
        .map(|step| {
            let angle = step as f32 / 48.0 * TAU;
            let bend = |value: f32| value.signum() * value.abs().powf(shape.square);
            let (across, down) = (bend(angle.cos()), bend(angle.sin()));
            let half = shape.top + (shape.bottom - shape.top) * (down + 1.0) / 2.0;
            (across * (half + grow), middle + down * (tall / 2.0 + grow))
        })
        .collect()
}

fn face(canvas: &Canvas, x: f32, y: f32, pose: Pose) {
    for side in [-1.0, 1.0] {
        let eye = x + side * 13.0;
        if !pose.awake {
            canvas.limb((eye - 5.0, y - 1.0), (eye, y + 2.0), 3.0, INK);
            canvas.limb((eye, y + 2.0), (eye + 5.0, y - 1.0), 3.0, INK);
        } else if pose.blink {
            canvas.limb((eye - 5.0, y), (eye + 5.0, y), 3.0, INK);
        } else if pose.energy > 0.45 {
            canvas.limb((eye - 5.5, y + 2.0), (eye, y - 4.0), 3.5, INK);
            canvas.limb((eye, y - 4.0), (eye + 5.5, y + 2.0), 3.5, INK);
        } else {
            canvas.oval(eye, y, 4.5, 5.5, INK);
            canvas.circle(eye + 1.6, y - 2.0, 1.8, PAPER);
        }
        canvas.oval(x + side * 22.0, y + 10.0, 5.5, 3.5, fade(color(0xE8305A), 0.35));
    }
    if pose.awake {
        canvas.oval(x, y + 11.0, 4.0 + pose.energy, 2.0 + 5.0 * pose.energy, INK);
        if pose.energy > 0.3 {
            canvas.oval(x, y + 11.0 + 3.0 * pose.energy, 3.0, 1.5 * pose.energy, CORAL);
        }
    } else {
        canvas.limb((x - 3.0, y + 11.0), (x + 3.0, y + 11.0), 2.5, INK);
    }
}

fn accessory(canvas: &Canvas, instrument: Instrument, half: f32, crown: f32, eyes: f32, skin: Color, pose: Pose) {
    let flop = 4.0 * pose.energy;
    match instrument {
        Kick | Snare | Tom | Hat | OpenHat | Crash => {
            canvas.inked_block(-half - 1.0, crown + 9.0, half * 2.0 + 2.0, 10.0, 5.0, PAPER);
            canvas.block(-half + 3.0, crown + 13.0, half * 2.0 - 6.0, 3.0, color(0x5B8DFF));
            canvas.inked_limb((half, crown + 14.0), (half + 14.0, crown + 24.0 - flop), 4.0, PAPER);
        }
        Bass => {
            canvas.inked_oval(-6.0, crown + 3.0 - flop, 28.0, 10.0, INK);
            canvas.inked_limb((-8.0, crown - 6.0 - flop), (-4.0, crown - 13.0 - flop), 4.0, INK);
        }
        Choir => {
            for side in [-1.0, 1.0] {
                let tip = (side * 22.0, crown - 12.0 - flop);
                canvas.inked_triangle((0.0, crown), tip, (side * 20.0, crown + 10.0), CORAL);
            }
            canvas.inked_circle(0.0, crown + 1.0, 6.0, CORAL);
        }
        Keys => {
            for side in [-1.0, 1.0] {
                ring(canvas, side * 13.0, eyes, 10.5);
            }
            canvas.line((-3.0, eyes - 2.0), (3.0, eyes - 2.0), 3.0, INK);
            canvas.inked_limb((-10.0, crown + 1.0), (8.0, crown - 7.0 - flop), 9.0, darker(skin));
        }
        Harp => {
            canvas.inked_oval(0.0, crown - 14.0 - flop, 20.0, 6.0, SUN);
            canvas.oval(0.0, crown - 14.0 - flop, 11.0, 2.5, INK);
        }
        Bells => {
            canvas.inked_oval(0.0, crown + 8.0, half - 5.0, 11.0, color(0x6C5BD0));
            canvas.inked_block(-half + 3.0, crown + 11.0, half * 2.0 - 6.0, 8.0, 4.0, PAPER);
            canvas.inked_circle(flop, crown - 8.0, 8.0, PAPER);
        }
        Flute => {
            canvas.inked_limb((0.0, crown + 2.0), (2.0, crown - 14.0), 3.0, color(0x3F9E55));
            canvas.inked_oval(13.0, crown - 15.0 - flop, 12.0, 6.0, color(0x57BE68));
            canvas.inked_oval(-8.0, crown - 11.0, 8.0, 4.0, color(0x57BE68));
        }
        Marimba => {
            canvas.inked_oval(0.0, crown + 8.0, half - 9.0, 13.0, color(0x3D6FE0));
            canvas.inked_block(-half + 8.0, crown + 11.0, half * 2.0 + 2.0, 7.0, 3.5, color(0x3D6FE0));
            canvas.circle(0.0, crown - 4.0, 4.0, PAPER);
        }
        Violin => {
            let chin = eyes + 25.0;
            for side in [-1.0, 1.0] {
                canvas.inked_triangle((0.0, chin), (side * 15.0, chin - 8.0), (side * 15.0, chin + 8.0), INK);
            }
            canvas.circle(0.0, chin, 5.0, CORAL);
            for curl in 0..3 {
                let angle = PI * (0.3 + 0.2 * curl as f32);
                let tip = (-angle.cos() * 18.0, crown - angle.sin() * 9.0 - flop);
                canvas.inked_limb((0.0, crown + 4.0), tip, 5.0, INK);
            }
        }
        Trumpet => {
            canvas.inked_block(-23.0, crown - 14.0 - flop, 46.0, 22.0, 6.0, color(0xD8415B));
            canvas.block(-23.0, crown - 2.0 - flop, 46.0, 5.0, SUN);
            canvas.inked_block(-28.0, crown + 7.0 - flop, 56.0, 6.0, 3.0, INK);
            canvas.inked_circle(0.0, crown - 18.0 - flop, 5.0, SUN);
        }
    }
}

fn ring(canvas: &Canvas, x: f32, y: f32, radius: f32) {
    let point = |step: usize| {
        let angle = step as f32 / 16.0 * TAU;
        (x + angle.cos() * radius, y + angle.sin() * radius)
    };
    for step in 0..16 {
        canvas.limb(point(step), point(step + 1), 3.0, INK);
    }
}

fn swing(pose: Pose, side: usize) -> f32 {
    if pose.beat % 2 == side {
        pose.energy
    } else {
        0.0
    }
}

fn noodle_arm(canvas: &Canvas, from: (f32, f32), elbow: (f32, f32), to: (f32, f32), skin: Color) {
    let along = |step: usize| {
        let t = step as f32 / 12.0;
        let bend = |a: f32, b: f32, c: f32| (1.0 - t) * (1.0 - t) * a + 2.0 * (1.0 - t) * t * b + t * t * c;
        (bend(from.0, elbow.0, to.0), bend(from.1, elbow.1, to.1))
    };
    for (thickness, shade) in [(9.0 + 2.0 * OUTLINE, INK), (9.0, darker(skin))] {
        for step in 0..12 {
            canvas.limb(along(step), along(step + 1), thickness, shade);
        }
    }
    canvas.inked_circle(to.0, to.1, 6.5, skin);
}

fn arm(canvas: &Canvas, from: (f32, f32), to: (f32, f32), skin: Color) {
    canvas.inked_limb(from, to, 9.0, darker(skin));
    canvas.inked_circle(to.0, to.1, 6.5, skin);
}

fn bent_arm(canvas: &Canvas, from: (f32, f32), elbow: (f32, f32), to: (f32, f32), skin: Color) {
    canvas.inked_limb(from, elbow, 9.0, darker(skin));
    arm(canvas, elbow, to, skin);
}

fn upright(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    let c = x + 34.0;
    canvas.inked_limb((c, y - 140.0), (c, y - 40.0), 7.0, color(0x4A2E28));
    canvas.inked_circle(c, y - 144.0, 7.0, WOOD);
    canvas.oval(c, y - 60.0, 22.5, 23.5, INK);
    canvas.oval(c, y - 28.0, 30.5, 31.5, INK);
    canvas.oval(c, y - 60.0, 19.0, 20.0, WOOD);
    canvas.oval(c, y - 28.0, 27.0, 28.0, WOOD);
    canvas.oval(c, y - 30.0, 18.0, 20.0, color(0xD58F59));
    for string in [-3.0, 0.0, 3.0] {
        canvas.line((c + string, y - 138.0), (c + string, y - 16.0), 1.2, PAPER);
    }
    canvas.block(c - 9.0, y - 19.0, 18.0, 4.0, INK);
    arm(canvas, (x - 26.0, y - 48.0), (c - 4.0, y - 38.0 + 10.0 * swing(pose, 0)), skin);
    arm(canvas, (x + 22.0, y - 56.0), (c, y - 104.0 + 16.0 * swing(pose, 1)), skin);
}

fn microphone(canvas: &Canvas, x: f32, floor: f32, y: f32, skin: Color, pose: Pose) {
    let stand = x + 4.0;
    canvas.inked_oval(stand, floor - 1.0, 18.0, 4.0, SILVER);
    canvas.inked_limb((stand, floor), (stand, floor - 40.0), 3.0, SILVER);
    canvas.inked_limb((stand, floor - 38.0), (stand, floor - 46.0), 8.0, INK);
    canvas.inked_circle(stand, floor - 53.0, 8.0, SILVER);
    canvas.line((stand - 7.0, floor - 53.0), (stand + 7.0, floor - 53.0), 2.0, INK);
    let sway = 10.0 * pose.energy;
    arm(canvas, (x - 28.0, y - 42.0), (x - 52.0, y - 36.0 - sway * 2.6), skin);
    arm(canvas, (x + 28.0, y - 42.0), (stand + 6.0, floor - 36.0), skin);
}

fn fiddle_body(canvas: &Canvas, x: f32, y: f32) {
    canvas.inked_limb((x + 18.0, y - 44.0), (x + 70.0, y - 58.0), 6.0, color(0x4A2E28));
    canvas.inked_circle(x + 72.0, y - 59.0, 5.0, WOOD);
    canvas.inked_oval(x + 14.0, y - 41.0, 17.0, 13.0, WOOD);
    canvas.oval(x + 33.0, y - 46.0, 15.5, 12.5, INK);
    canvas.oval(x + 33.0, y - 46.0, 12.0, 9.0, WOOD);
    canvas.line((x + 8.0, y - 39.0), (x + 70.0, y - 58.0), 1.2, PAPER);
}

fn fiddle(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    arm(canvas, (x + 20.0, y - 40.0), (x + 56.0, y - 46.0), skin);
    fiddle_body(canvas, x, y);
    let bow = if pose.beat.is_multiple_of(2) { pose.energy } else { 1.0 - pose.energy } * 20.0;
    canvas.inked_limb((x - 2.0 + bow, y - 16.0), (x + 40.0 + bow, y - 70.0), 2.5, PAPER);
    arm(canvas, (x - 26.0, y - 40.0), (x + bow, y - 18.0), skin);
}

fn keyboard(canvas: &Canvas, x: f32, y: f32, floor: f32, skin: Color, pose: Pose) {
    keyboard_stand(canvas, x, floor);
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let hand = floor - 56.0 + 10.0 * swing(pose, side);
        arm(canvas, (x + sign * 30.0, y - 46.0), (x + sign * 36.0, hand), skin);
    }
}

fn keyboard_stand(canvas: &Canvas, x: f32, floor: f32) {
    canvas.inked_limb((x - 40.0, floor - 2.0), (x + 36.0, floor - 34.0), 4.0, SILVER);
    canvas.inked_limb((x + 40.0, floor - 2.0), (x - 36.0, floor - 34.0), 4.0, SILVER);
    canvas.inked_block(x - 58.0, floor - 48.0, 116.0, 20.0, 6.0, color(0x4A3D6B));
    canvas.block(x - 52.0, floor - 45.0, 104.0, 12.0, PAPER);
    for key in 0..13 {
        if ![2, 6, 9].contains(&key) {
            canvas.block(x - 47.0 + key as f32 * 8.0, floor - 45.0, 4.0, 7.0, INK);
        }
    }
}

fn mallet(canvas: &Canvas, from: (f32, f32), hand: (f32, f32), head: (f32, f32), skin: Color, tip: Color) {
    canvas.inked_limb(hand, head, 2.5, PAPER);
    canvas.inked_circle(head.0, head.1, 6.0, tip);
    arm(canvas, from, hand, skin);
}

fn bars(canvas: &Canvas, x: f32, y: f32, floor: f32, skin: Color, pose: Pose) {
    bar_frame(canvas, x, floor);
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let down = 22.0 * swing(pose, side);
        let hand = (x + sign * 44.0, y - 58.0 + down * 0.4);
        mallet(canvas, (x + sign * 30.0, y - 42.0), hand, (x + sign * 26.0, floor - 68.0 + down), skin, CORAL);
    }
}

fn bar_frame(canvas: &Canvas, x: f32, floor: f32) {
    canvas.inked_limb((x - 46.0, floor - 2.0), (x - 46.0, floor - 30.0), 4.0, SILVER);
    canvas.inked_limb((x + 46.0, floor - 2.0), (x + 46.0, floor - 30.0), 4.0, SILVER);
    let tones = [CORAL, color(0xFF9B42), SUN, color(0x9BDD5E), MINT, color(0x63D3F0), color(0x5B8DFF), color(0xB18AFF)];
    for (bar, tone) in tones.into_iter().enumerate() {
        let tall = 28.0 - bar as f32 * 1.8;
        canvas.inked_block(x - 59.0 + bar as f32 * 15.2, floor - 30.0 - tall / 2.0, 11.0, tall, 4.0, tone);
    }
}

fn harp(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    harp_frame(canvas, x, y, pose);
    arm(canvas, (x + 20.0, y - 48.0), (x + 46.0, y - 60.0 + 16.0 * swing(pose, 0)), skin);
    let hand = (x + 36.0, y - 30.0 - 10.0 * swing(pose, 1));
    bent_arm(canvas, (x - 24.0, y - 40.0), (x - 2.0, y - 22.0), hand, skin);
}

fn harp_frame(canvas: &Canvas, x: f32, y: f32, pose: Pose) {
    let frame = [(x + 22.0, y - 8.0), (x + 74.0, y - 12.0), (x + 76.0, y - 114.0), (x + 32.0, y - 90.0)];
    for side in 0..4 {
        canvas.limb(frame[side], frame[(side + 1) % 4], 15.0, INK);
    }
    for side in 0..4 {
        canvas.limb(frame[side], frame[(side + 1) % 4], 8.0, SUN);
    }
    canvas.inked_circle(x + 76.0, y - 118.0, 7.0, SUN);
    for string in 0..5 {
        let s = x + 37.0 + string as f32 * 7.5;
        let shake = if string == pose.beat % 5 { pose.energy * 3.0 } else { 0.0 };
        canvas.line((s, y - 90.0 - string as f32 * 4.0), (s + shake, y - 14.0), 1.8, PAPER);
    }
}

fn bells(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let lift = 26.0 * swing(pose, side);
        let hand = (x + sign * 52.0, y - 36.0 - lift);
        arm(canvas, (x + sign * 30.0, y - 34.0), hand, skin);
        hand_bell(canvas, hand);
    }
}

fn hand_bell(canvas: &Canvas, hand: (f32, f32)) {
    let top = hand.1 - 36.0;
    canvas.inked_limb(hand, (hand.0, top + 24.0), 4.0, WOOD);
    canvas.inked_circle(hand.0, top, 12.0, SUN);
    canvas.inked_block(hand.0 - 17.0, top + 9.0, 34.0, 9.0, 4.0, SUN);
    canvas.block(hand.0 - 12.0, top - 1.0, 24.0, 13.0, SUN);
    canvas.oval(hand.0 - 5.0, top - 2.0, 3.0, 6.0, fade(PAPER, 0.7));
}

fn flute(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    let tilt = 7.0 * pose.energy;
    let along = |across: f32| (x + across, y - 64.0 + (across + 16.0) * (10.0 - tilt) / 88.0);
    flute_tube(canvas, along(-16.0), along(72.0));
    let flap = 7.0 * pose.energy;
    let near = along(20.0 + 3.0 * swing(pose, 0));
    noodle_arm(canvas, (x - 24.0, y - 40.0), (x - 6.0, y - 14.0 - flap), (near.0, near.1 + 5.0), skin);
    let far = along(50.0 - 3.0 * swing(pose, 1));
    noodle_arm(canvas, (x + 24.0, y - 38.0), (x + 56.0, y - 22.0 - flap), (far.0, far.1 + 5.0), skin);
}

fn flute_tube(canvas: &Canvas, from: (f32, f32), to: (f32, f32)) {
    let at = |share: f32| (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);
    canvas.inked_limb(from, to, 7.0, SILVER);
    for hole in 0..4 {
        let (x, y) = at(0.5 + 0.12 * hole as f32);
        canvas.circle(x, y, 2.0, INK);
    }
}

fn trumpet(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    let lift = 12.0 * pose.energy;
    trumpet_horn(canvas, x, y, pose);
    arm(canvas, (x + 20.0, y - 36.0), (x + 34.0, y - 52.0 - lift * 0.4), skin);
}

fn trumpet_horn(canvas: &Canvas, x: f32, y: f32, pose: Pose) {
    let lift = 12.0 * pose.energy;
    let (mouth, end) = ((x + 8.0, y - 60.0), (x + 58.0, y - 62.0 - lift));
    for valve in 0..3 {
        let press = if pose.beat % 3 == valve { pose.energy * 5.0 } else { 0.0 };
        let v = x + 24.0 + valve as f32 * 9.0;
        canvas.inked_limb((v, y - 76.0 - lift * 0.5 + press), (v, y - 56.0 - lift * 0.5), 3.5, SILVER);
    }
    canvas.inked_limb(mouth, end, 7.0, SUN);
    canvas.inked_triangle((end.0 - 8.0, end.1), (end.0 + 22.0, end.1 - 19.0), (end.0 + 22.0, end.1 + 19.0), SUN);
    canvas.inked_oval(end.0 + 22.0, end.1, 5.0, 18.0, color(0xD99A1E));
}

pub fn resting(canvas: &Canvas, instrument: Instrument, seat: (f32, f32)) {
    let (x, y) = seat;
    let still = Pose::default();
    match instrument {
        Keys => keyboard_stand(&canvas.zoom(x - 12.0, y, 0.7), 0.0, 0.0),
        Marimba => bar_frame(&canvas.zoom(x - 12.0, y, 0.68), 0.0, 0.0),
        Harp => harp_frame(&canvas.zoom(x - 20.0, y - 40.0, 0.62), -50.0, 8.0, still),
        Violin => fiddle_body(&canvas.zoom(x - 20.0, y - 52.0, 0.72), -40.0, 46.0),
        Trumpet => trumpet_horn(&canvas.zoom(x - 22.0, y - 56.0, 0.7), -41.0, 61.0, still),
        Flute => flute_tube(&canvas.zoom(x - 20.0, y - 46.0, 0.9), (-32.0, 2.0), (32.0, -4.0)),
        Bells => {
            let shelf = canvas.zoom(x - 20.0, y - 43.0, 0.74);
            hand_bell(&shelf, (-17.0, 0.0));
            hand_bell(&shelf, (19.0, 0.0));
        }
        _ => {}
    }
}

fn kit(canvas: &Canvas, x: f32, y: f32, floor: f32, skin: Color, pose: Pose) {
    let shell = color(0x5B8DFF);
    for sign in [-1.0, 1.0] {
        let tilt = 5.0 * swing(pose, if sign > 0.0 { 1 } else { 0 });
        canvas.inked_limb((x + sign * 86.0, floor - 2.0), (x + sign * 86.0, floor - 90.0), 3.0, SILVER);
        canvas.inked_oval(x + sign * 86.0, floor - 92.0 + tilt, 30.0, 5.0, SUN);
        canvas.inked_block(x + sign * 58.0 - 22.0, floor - 52.0, 44.0, 32.0, 6.0, shell);
        canvas.inked_oval(x + sign * 58.0, floor - 52.0, 20.0, 5.0, PAPER);
        canvas.inked_limb((x + sign * 58.0, floor - 2.0), (x + sign * 58.0, floor - 18.0), 3.0, SILVER);
    }
    let thump = 1.0 + 0.07 * pose.energy;
    canvas.inked_circle(x, floor - 34.0, 36.0 * thump, shell);
    canvas.circle(x, floor - 34.0, 28.0 * thump, PAPER);
    for (bar, tall) in [(-1.0, 14.0), (0.0, 26.0), (1.0, 19.0)] {
        let tall = tall * thump;
        canvas.soft_block(
            x + bar * 12.0 - 5.0,
            floor - 21.0 - tall,
            10.0,
            tall,
            5.0,
            [skin, SUN, MINT][(bar + 1.0) as usize],
        );
    }
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let down = 30.0 * swing(pose, side);
        let hand = (x + sign * 50.0, y - 62.0 + down * 0.5);
        mallet(canvas, (x + sign * 34.0, y - 48.0), hand, (x + sign * 66.0, floor - 98.0 + down), skin, WOOD);
    }
}
