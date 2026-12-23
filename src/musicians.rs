use crate::instruments::{Instrument, Instrument::*};
use crate::paint::*;
use macroquad::prelude::Color;

#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub energy: f32,
    pub beat: usize,
    pub awake: bool,
    pub blink: bool,
}

pub fn color_of(instrument: Instrument) -> Color {
    match instrument {
        Kick | Snare | Tom | Hat | OpenHat | Crash => color(0xFF6B5E),
        Bass => color(0x5E8BFF),
        Choir => color(0x4FD1A5),
        Keys => color(0xFF9F45),
        Harp => color(0x5FD6E8),
        Bells => color(0xFFA6D0),
        Flute => color(0x8BE38B),
        Marimba => color(0xFF7F9C),
        Violin => color(0xB78BFF),
        Trumpet => color(0xF7DC52),
    }
}

pub fn draw(canvas: &Canvas, instrument: Instrument, pose: Pose) {
    let (x, floor) = (0.0, 0.0);
    let skin = color_of(instrument);
    let hop = pose.energy * 14.0;
    let y = floor - hop;
    canvas.oval(x, floor, 48.0, 9.0, fade(INK, 0.35));
    canvas.oval(x - 16.0, floor - 2.0, 13.0, 7.0, darker(skin));
    canvas.oval(x + 16.0, floor - 2.0, 13.0, 7.0, darker(skin));
    canvas.soft_block(x - 34.0, y - 100.0, 68.0, 98.0, 34.0, skin);
    face(canvas, x, y - 70.0, pose);
    match instrument {
        Bass => upright(canvas, x, y, skin, pose),
        Choir => microphone(canvas, x, floor, skin, pose),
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

fn face(canvas: &Canvas, x: f32, y: f32, pose: Pose) {
    for side in [-1.0, 1.0] {
        let eye = x + side * 13.0;
        if !pose.awake || pose.blink {
            canvas.line((eye - 5.0, y), (eye + 5.0, y), 3.0, INK);
        } else if pose.energy > 0.45 {
            canvas.line((eye - 6.0, y + 2.0), (eye, y - 4.0), 3.5, INK);
            canvas.line((eye, y - 4.0), (eye + 6.0, y + 2.0), 3.5, INK);
        } else {
            canvas.circle(eye, y, 4.5, INK);
            canvas.circle(eye + 1.5, y - 1.5, 1.5, PAPER);
        }
    }
    if pose.awake {
        canvas.oval(x, y + 10.0, 4.0, 2.0 + 4.0 * pose.energy, INK);
    }
}

fn swing(pose: Pose, side: usize) -> f32 {
    if pose.beat % 2 == side {
        pose.energy
    } else {
        0.0
    }
}

fn upright(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    let c = x + 34.0;
    canvas.line((c, y - 146.0), (c, y - 40.0), 8.0, INK);
    canvas.circle(c, y - 146.0, 8.0, WOOD);
    canvas.oval(c, y - 60.0, 19.0, 20.0, WOOD);
    canvas.oval(c, y - 28.0, 27.0, 28.0, WOOD);
    for string in [-3.0, 0.0, 3.0] {
        canvas.line((c + string, y - 140.0), (c + string, y - 18.0), 1.0, PAPER);
    }
    canvas.limb((x - 26.0, y - 48.0), (c - 4.0, y - 38.0 + 10.0 * swing(pose, 0)), 11.0, darker(skin));
    canvas.limb((x + 24.0, y - 56.0), (c, y - 104.0 + 16.0 * swing(pose, 1)), 11.0, darker(skin));
}

fn microphone(canvas: &Canvas, x: f32, floor: f32, skin: Color, pose: Pose) {
    let stand = x + 6.0;
    canvas.line((stand, floor), (stand, floor - 44.0), 4.0, INK);
    canvas.oval(stand, floor, 18.0, 5.0, INK);
    canvas.line((stand, floor - 40.0), (stand, floor - 52.0), 7.0, SILVER);
    canvas.circle(stand, floor - 54.0, 7.0, INK);
    let sway = 10.0 * pose.energy;
    canvas.limb((x - 28.0, floor - 42.0), (x - 50.0, floor - 34.0 - sway * 2.0), 11.0, darker(skin));
    canvas.limb((x + 28.0, floor - 42.0), (stand + 4.0, floor - 34.0), 11.0, darker(skin));
}

fn fiddle(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    canvas.limb((x + 20.0, y - 48.0), (x + 56.0, y - 50.0), 11.0, darker(skin));
    canvas.line((x + 18.0, y - 50.0), (x + 72.0, y - 62.0), 6.0, INK);
    canvas.oval(x + 16.0, y - 49.0, 16.0, 12.0, WOOD);
    canvas.oval(x + 34.0, y - 53.0, 12.0, 9.0, WOOD);
    let bow = if pose.beat.is_multiple_of(2) { pose.energy } else { 1.0 - pose.energy } * 20.0;
    canvas.line((x - 2.0 + bow, y - 24.0), (x + 40.0 + bow, y - 78.0), 3.0, PAPER);
    canvas.limb((x - 26.0, y - 44.0), (x + bow, y - 26.0), 11.0, darker(skin));
}

fn keyboard(canvas: &Canvas, x: f32, y: f32, floor: f32, skin: Color, pose: Pose) {
    canvas.line((x - 40.0, floor), (x + 36.0, floor - 34.0), 5.0, INK);
    canvas.line((x + 40.0, floor), (x - 36.0, floor - 34.0), 5.0, INK);
    canvas.soft_block(x - 58.0, floor - 46.0, 116.0, 18.0, 5.0, INK);
    canvas.block(x - 52.0, floor - 44.0, 104.0, 9.0, PAPER);
    for key in 0..13 {
        if ![2, 6, 9].contains(&key) {
            canvas.block(x - 47.0 + key as f32 * 8.0, floor - 44.0, 4.0, 5.0, INK);
        }
    }
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let hand = floor - 60.0 + 12.0 * swing(pose, side);
        canvas.limb((x + sign * 28.0, y - 50.0), (x + sign * 34.0, hand), 11.0, darker(skin));
    }
}

fn mallet(canvas: &Canvas, from: (f32, f32), hand: (f32, f32), head: (f32, f32), skin: Color, tip: Color) {
    canvas.line(hand, head, 3.0, PAPER);
    canvas.circle(head.0, head.1, 6.0, tip);
    canvas.limb(from, hand, 11.0, darker(skin));
}

fn bars(canvas: &Canvas, x: f32, y: f32, floor: f32, skin: Color, pose: Pose) {
    canvas.line((x - 44.0, floor), (x - 44.0, floor - 30.0), 5.0, INK);
    canvas.line((x + 44.0, floor), (x + 44.0, floor - 30.0), 5.0, INK);
    for bar in 0..8 {
        let tall = 26.0 - bar as f32 * 1.8;
        canvas.soft_block(x - 58.0 + bar as f32 * 15.0, floor - 30.0 - tall / 2.0, 12.0, tall, 3.0, WOOD);
    }
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let down = 22.0 * swing(pose, side);
        let hand = (x + sign * 40.0, y - 62.0 + down * 0.4);
        mallet(canvas, (x + sign * 26.0, y - 48.0), hand, (x + sign * 26.0, floor - 72.0 + down), skin, CURTAIN);
    }
}

fn harp(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    let (base, top) = ((x + 22.0, y - 6.0), (x + 74.0, y - 116.0));
    canvas.limb(base, (x + 74.0, y - 10.0), 8.0, METAL);
    canvas.limb((x + 74.0, y - 10.0), top, 8.0, METAL);
    canvas.limb(top, (x + 30.0, y - 94.0), 8.0, METAL);
    canvas.limb((x + 30.0, y - 94.0), base, 8.0, METAL);
    for string in 0..5 {
        let s = x + 36.0 + string as f32 * 7.5;
        let shake = if string == pose.beat % 5 { pose.energy * 3.0 } else { 0.0 };
        canvas.line((s, y - 98.0 - string as f32 * 3.0), (s + shake, y - 12.0), 1.5, PAPER);
    }
    canvas.limb((x + 22.0, y - 52.0), (x + 46.0, y - 60.0 + 16.0 * swing(pose, 0)), 11.0, darker(skin));
    canvas.limb((x - 24.0, y - 44.0), (x + 34.0, y - 32.0 - 10.0 * swing(pose, 1)), 11.0, darker(skin));
}

fn bells(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let lift = 26.0 * swing(pose, side);
        let hand = (x + sign * 50.0, y - 56.0 - lift);
        canvas.limb((x + sign * 28.0, y - 44.0), hand, 11.0, darker(skin));
        canvas.circle(hand.0, hand.1 - 32.0, 13.0, METAL);
        canvas.triangle((hand.0, hand.1 - 44.0), (hand.0 - 19.0, hand.1 - 10.0), (hand.0 + 19.0, hand.1 - 10.0), METAL);
        canvas.circle(hand.0, hand.1 - 8.0, 4.5, INK);
    }
}

fn flute(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    let tilt = 5.0 * pose.energy;
    canvas.limb((x - 8.0, y - 56.0), (x + 70.0, y - 50.0 - tilt), 7.0, SILVER);
    for hole in 0..4 {
        canvas.circle(x + 26.0 + hole as f32 * 10.0, y - 54.0 - tilt * 0.6, 2.0, INK);
    }
    canvas.limb((x + 26.0, y - 36.0), (x + 34.0, y - 48.0 - swing(pose, 0) * 6.0), 11.0, darker(skin));
    canvas.limb((x - 22.0, y - 32.0), (x + 56.0, y - 42.0 - swing(pose, 1) * 6.0), 10.0, darker(skin));
}

fn trumpet(canvas: &Canvas, x: f32, y: f32, skin: Color, pose: Pose) {
    let lift = 12.0 * pose.energy;
    let (mouth, end) = ((x + 6.0, y - 58.0), (x + 60.0, y - 62.0 - lift));
    canvas.line(mouth, end, 7.0, METAL);
    canvas.triangle((end.0 - 8.0, end.1), (end.0 + 22.0, end.1 - 18.0), (end.0 + 22.0, end.1 + 18.0), METAL);
    canvas.oval(end.0 + 22.0, end.1, 5.0, 18.0, darker(METAL));
    for valve in 0..3 {
        let press = if pose.beat % 3 == valve { pose.energy * 5.0 } else { 0.0 };
        let v = x + 24.0 + valve as f32 * 8.0;
        canvas.line((v, y - 74.0 - lift * 0.5 + press), (v, y - 50.0 - lift * 0.5), 4.0, SILVER);
    }
    canvas.limb((x + 24.0, y - 38.0), (x + 34.0, y - 50.0 - lift * 0.4), 11.0, darker(skin));
}

fn kit(canvas: &Canvas, x: f32, y: f32, floor: f32, skin: Color, pose: Pose) {
    for sign in [-1.0, 1.0] {
        let tilt = 5.0 * swing(pose, if sign > 0.0 { 1 } else { 0 });
        canvas.line((x + sign * 84.0, floor), (x + sign * 84.0, floor - 92.0), 4.0, INK);
        canvas.oval(x + sign * 84.0, floor - 92.0 + tilt, 30.0, 6.0, METAL);
        canvas.soft_block(x + sign * 56.0 - 22.0, floor - 52.0, 44.0, 32.0, 6.0, CURTAIN);
        canvas.oval(x + sign * 56.0, floor - 52.0, 22.0, 6.0, PAPER);
    }
    let thump = 1.0 + 0.05 * pose.energy;
    canvas.circle(x, floor - 30.0, 36.0 * thump, CURTAIN);
    canvas.circle(x, floor - 30.0, 30.0 * thump, PAPER);
    canvas.circle(x, floor - 30.0, 10.0 * thump, skin);
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        let down = 30.0 * swing(pose, side);
        let hand = (x + sign * 44.0, y - 78.0 + down * 0.5);
        mallet(canvas, (x + sign * 28.0, y - 62.0), hand, (x + sign * 62.0, floor - 100.0 + down), skin, WOOD);
    }
}
