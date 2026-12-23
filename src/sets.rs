use crate::paint::*;
use crate::theme;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

pub const HORIZON: f32 = 322.0;

#[derive(Clone, Copy, Default)]
pub struct Mood {
    pub clock: f32,
    pub road: f32,
    pub kick: f32,
    pub processor: f32,
    pub disk: f32,
    pub memory: f32,
}

pub fn draw(canvas: &Canvas, style: usize, mood: Mood) {
    match style {
        1 => night_drive(canvas, mood),
        2 => lullaby(canvas, mood),
        3 => grand_finale(canvas, mood),
        _ => daydream(canvas, mood),
    }
}

fn sky(canvas: &Canvas, top: Color, bottom: Color) {
    let view = canvas.view();
    if view.top() < 0.0 {
        canvas.shaded(Rect::new(view.x, view.y, view.w, -view.y), top, top);
    }
    canvas.shaded(Rect::new(view.x, 0.0, view.w, HORIZON), top, bottom);
}

fn ground(canvas: &Canvas, far: Color, near: Color) {
    let view = canvas.view();
    canvas.shaded(Rect::new(view.x, HORIZON, view.w, HEIGHT - HORIZON), far, near);
    if view.bottom() > HEIGHT {
        canvas.shaded(Rect::new(view.x, HEIGHT, view.w, view.bottom() - HEIGHT), near, near);
    }
}

fn daydream(canvas: &Canvas, mood: Mood) {
    let view = canvas.view();
    sky(canvas, color(0x72C4EE), color(0xFFE6C4));
    sun(canvas, mood);
    for cloud in 0..6 {
        let span = view.w + 300.0;
        let drift = scatter(cloud, 1) * span + mood.clock * (5.0 + 6.0 * scatter(cloud, 2));
        let x = view.x - 150.0 + drift % span;
        let y = 70.0 + 26.0 * (cloud % 4) as f32 + 20.0 * scatter(cloud, 3);
        puff(canvas, x, y, 0.55 + 0.45 * scatter(cloud, 4), fade(PAPER, 0.92));
    }
    for cloud in 0..(-view.y / 80.0).max(0.0) as usize {
        let span = view.w + 300.0;
        let drift = scatter(cloud, 12) * span + mood.clock * (4.0 + 5.0 * scatter(cloud, 13));
        let y = view.y + 120.0 + 80.0 * cloud as f32;
        puff(canvas, view.x - 150.0 + drift % span, y, 0.6 + 0.7 * scatter(cloud, 14), PAPER);
    }
    hills(canvas, 318.0, 92.0, color(0xA9DB92), 5);
    hills(canvas, 340.0, 62.0, color(0x74C181), 9);
    let first = (view.x / 190.0).floor() as i32;
    for tree in first..=first + (view.w / 190.0) as i32 + 1 {
        let index = (tree + 40) as usize;
        let x = tree as f32 * 190.0 + 120.0 * scatter(index, 6);
        let tall = 24.0 + 18.0 * scatter(index, 7);
        canvas.line((x, HORIZON), (x, HORIZON - tall), 5.0, color(0x7A5138));
        canvas.circle(x, HORIZON - tall - 10.0, 14.0 + 7.0 * scatter(index, 8), color(0x4FA46E));
    }
    ground(canvas, color(0xEDB97D), color(0xC98450));
    planks(canvas, fade(color(0x8A4F2C), 0.35));
    bunting(canvas, mood);
}

fn sun(canvas: &Canvas, mood: Mood) {
    let (x, y) = (600.0, 128.0);
    let turn = mood.clock * 0.08;
    for ray in 0..14 {
        let angle = turn + ray as f32 / 14.0 * TAU;
        let reach = 150.0 + 30.0 * mood.kick;
        let edge = |a: f32| (x + a.cos() * reach, y + a.sin() * reach);
        canvas.triangle((x, y), edge(angle - 0.09), edge(angle + 0.09), fade(PAPER, 0.28));
    }
    canvas.circle(x, y, 64.0 + 7.0 * mood.kick, color(0xFFE08A));
    canvas.circle(x, y, 52.0 + 6.0 * mood.kick, color(0xFFCB47));
}

fn puff(canvas: &Canvas, x: f32, y: f32, size: f32, color: Color) {
    let solid = Color { a: 1.0, ..color };
    for (dx, dy, r) in [(-38.0, 4.0, 20.0), (-10.0, -8.0, 30.0), (24.0, -2.0, 24.0), (46.0, 8.0, 16.0)] {
        canvas.circle(x + dx * size, y + dy * size, r * size, solid);
    }
    canvas.soft_block(x - 56.0 * size, y + 4.0 * size, 116.0 * size, 22.0 * size, 11.0 * size, solid);
}

fn hills(canvas: &Canvas, base: f32, tall: f32, color: Color, salt: u32) {
    let view = canvas.view();
    let first = (view.x / 260.0).floor() as i32 - 1;
    for hill in first..=first + (view.w / 260.0) as i32 + 3 {
        let index = (hill + 40) as usize;
        let x = hill as f32 * 260.0 + 140.0 * scatter(index, salt);
        canvas.oval(x, base, 230.0, tall * (0.6 + 0.6 * scatter(index, salt + 1)), color);
    }
}

fn planks(canvas: &Canvas, seam: Color) {
    let view = canvas.view();
    let (mut y, mut gap, mut row) = (HORIZON, 16.0, 0);
    while y < view.bottom() {
        canvas.line((view.x, y), (view.right(), y), 2.0, seam);
        let long = 150.0 + gap * 5.0;
        let mut x = view.x + long * scatter(row, 11);
        while x < view.right() {
            canvas.line((x, y), (x, y + gap), 2.0, seam);
            x += long;
        }
        y += gap;
        gap += 7.0;
        row += 1;
    }
}

fn bunting(canvas: &Canvas, mood: Mood) {
    let view = canvas.view();
    let top = view.y.max(-600.0);
    let sag = |x: f32| top + 26.0 + 22.0 * ((x / 400.0) * PI).sin().abs();
    let flags = [CORAL, SUN, MINT, color(0x8E7CF0), PAPER];
    let first = (view.x / 62.0).floor() as i32;
    for flag in first..=first + (view.w / 62.0) as i32 + 1 {
        let x = flag as f32 * 62.0;
        let (next, sway) = (x + 62.0, 4.0 * (mood.clock * 1.7 + flag as f32).sin());
        let tip = (x + 31.0 + sway, sag(x + 31.0) + 36.0);
        canvas.inked_triangle(
            (x + 12.0, sag(x + 12.0)),
            (x + 50.0, sag(x + 50.0)),
            tip,
            flags[flag.rem_euclid(5) as usize],
        );
        canvas.line((x, sag(x)), (x + 31.0, sag(x + 31.0)), 3.0, INK);
        canvas.line((x + 31.0, sag(x + 31.0)), (next, sag(next)), 3.0, INK);
    }
}

fn night_drive(canvas: &Canvas, mood: Mood) {
    let view = canvas.view();
    let (high, middle, low) = (color(0x0F0A2A), color(0x3B1763), color(0xE4487E));
    sky(canvas, high, middle);
    canvas.shaded(Rect::new(view.x, 170.0, view.w, HORIZON - 170.0), mix(high, middle, 170.0 / HORIZON), low);
    for star in 0..70 {
        let x = view.x + view.w * scatter(star, 21);
        let y = view.y + (150.0 - view.y) * scatter(star, 22);
        let twinkle = 0.35 + 0.35 * (mood.clock * 2.0 + star as f32).sin().abs();
        canvas.circle(x, y, 1.0 + 1.4 * scatter(star, 23), fade(PAPER, twinkle));
    }
    striped_sun(canvas, mood);
    skyline(canvas, mood);
    for (x, lean) in [(70.0_f32, 1.0), (1130.0, -1.0)] {
        palm(canvas, x.clamp(view.x + 30.0, view.right() - 30.0), lean, mood);
    }
    ground(canvas, color(0x2A1158), color(0x0C0720));
    road(canvas, mood);
}

fn striped_sun(canvas: &Canvas, mood: Mood) {
    let radius = 205.0 + 12.0 * mood.kick;
    let (x, y) = (600.0, HORIZON - 52.0);
    let half = |row: f32| (radius * radius - (row - y).powi(2)).max(0.0).sqrt();
    let mut row = y - radius;
    while row < HORIZON {
        let down = (row - (y - radius)) / radius;
        let striped = down > 0.34;
        let thick: f32 = if striped { 15.0 } else { 6.0 };
        let gap = if striped { 2.0 + 6.0 * (down - 0.34) } else { -0.4 };
        let (from, to) = (row, (row + thick - gap).min(HORIZON));
        let shade = mix(color(0xFFE066), color(0xFF4F93), down * 0.85);
        let slice = [(x - half(from), from), (x + half(from), from), (x + half(to), to), (x - half(to), to)];
        canvas.shape(&slice, shade);
        row += thick;
    }
}

fn skyline(canvas: &Canvas, mood: Mood) {
    let view = canvas.view();
    let wide = 74.0;
    let first = (view.x / wide).floor() as i32;
    for block in first..=first + (view.w / wide) as i32 + 1 {
        let index = (block + 60) as usize;
        let x = block as f32 * wide;
        let from_middle = ((x + wide / 2.0 - 600.0).abs() / 420.0).min(1.0);
        let tall = 26.0 + (22.0 + 118.0 * from_middle) * scatter(index, 31);
        let top = HORIZON - tall;
        canvas.block(x + 3.0, top, wide - 8.0, tall, color(0x1C0F42));
        canvas.block(x + 3.0, top, wide - 8.0, 3.0, color(0x6B3AA8));
        for window in 0..((tall - 12.0) / 16.0) as usize * 4 {
            let chosen = scatter(index * 97 + window, 32) < 0.1 + 0.65 * mood.disk;
            if chosen {
                let (column, row) = (window % 4, window / 4);
                let glow = if scatter(index * 97 + window, 33) < 0.6 { color(0xFFD166) } else { color(0x5CE1FF) };
                let (left, down) = (x + 12.0 + 13.0 * column as f32, top + 10.0 + 16.0 * row as f32);
                canvas.block(left, down, 6.0, 8.0, fade(glow, 0.85));
            }
        }
    }
}

fn palm(canvas: &Canvas, x: f32, lean: f32, mood: Mood) {
    let dark = color(0x140A30);
    let top = (x + 34.0 * lean, 140.0);
    canvas.limb((x, HORIZON), (x + 10.0 * lean, 236.0), 14.0, dark);
    canvas.limb((x + 10.0 * lean, 236.0), top, 11.0, dark);
    let sway = 4.0 * (mood.clock * 1.3 + lean).sin();
    for (dx, dy) in [(-72.0, 8.0), (-52.0, -34.0), (6.0, -52.0), (58.0, -30.0), (74.0, 14.0)] {
        let tip = (top.0 + dx + sway, top.1 + dy + 16.0);
        let bend = (top.0 + dx * 0.55, top.1 + dy - 6.0);
        canvas.triangle(top, bend, tip, dark);
        canvas.triangle(top, (bend.0, bend.1 + 18.0), tip, dark);
    }
}

fn road(canvas: &Canvas, mood: Mood) {
    let view = canvas.view();
    let line = color(0x4FE6FF);
    canvas.line((view.x, HORIZON), (view.right(), HORIZON), 4.0, color(0xFF8FC0));
    let depth = view.bottom() - HORIZON;
    let reach = view.w / 100.0;
    for lane in -(reach as i32)..=reach as i32 {
        let top = (600.0 + lane as f32 * 62.0, HORIZON);
        let bottom = (600.0 + lane as f32 * 62.0 * (1.0 + depth / 120.0), view.bottom());
        canvas.line(top, bottom, 2.0, fade(line, 0.22));
    }
    let phase = mood.road.fract();
    for row in 0..12 {
        let near = (row as f32 + phase) / 10.0;
        let y = HORIZON + near * near * 430.0;
        if y < view.bottom() {
            canvas.line((view.x, y), (view.right(), y), 1.0 + 2.0 * near, fade(line, 0.08 + 0.3 * near.min(1.0)));
        }
    }
}

fn lullaby(canvas: &Canvas, mood: Mood) {
    let view = canvas.view();
    let (high, low) = (color(0x0C1540), color(0x5368B0));
    sky(canvas, high, low);
    for star in 0..(60 + (80.0 * mood.memory) as usize) {
        let x = view.x + view.w * scatter(star, 41);
        let y = view.y + (HORIZON - 40.0 - view.y) * scatter(star, 42);
        let twinkle = 0.3 + 0.55 * (mood.clock * (0.6 + scatter(star, 43)) + star as f32).sin().abs();
        canvas.circle(x, y, 0.9 + 1.6 * scatter(star, 44), fade(PAPER, twinkle));
    }
    moon(canvas, mood, mix(high, low, 126.0 / HORIZON));
    for (hanger, (x, long)) in [(120.0, 96.0), (268.0, 58.0), (932.0, 70.0), (1082.0, 108.0)].into_iter().enumerate() {
        let swing = (mood.clock * 0.8 + hanger as f32 * 2.1).sin() * 9.0;
        let top = view.y;
        canvas.line((x, top), (x + swing, long), 1.5, fade(PAPER, 0.5));
        star(canvas, x + swing, long + 16.0, 19.0, swing * 0.02, color(0xFFE39A));
    }
    let first = (view.x / 130.0).floor() as i32;
    for (base, shade, salt) in [(292.0, color(0x6F7FC6), 45), (316.0, color(0x8E9BDB), 47)] {
        for cloud in first..=first + (view.w / 130.0) as i32 + 1 {
            let index = (cloud + 40) as usize;
            let x = cloud as f32 * 130.0 + 60.0 * scatter(index, salt);
            let bob = 3.0 * (mood.clock * 0.7 + cloud as f32).sin();
            puff(canvas, x, base + 14.0 * scatter(index, salt + 1) + bob, 1.3, shade);
        }
    }
    ground(canvas, color(0x55639F), color(0x283068));
    quilt(canvas);
}

fn moon(canvas: &Canvas, mood: Mood, behind: Color) {
    let (x, y) = (600.0, 126.0);
    let cream = color(0xFFF1C2);
    for ring in [128.0, 104.0, 84.0] {
        canvas.circle(x, y, ring + 5.0 * mood.kick, fade(cream, 0.05));
    }
    canvas.circle(x, y, 68.0, cream);
    canvas.circle(x + 36.0, y - 18.0, 58.0, mix(behind, cream, 0.14));
    for (dx, dy) in [(-44.0, -4.0), (-16.0, 10.0)] {
        canvas.limb((x + dx - 7.0, y + dy), (x + dx, y + dy + 4.0), 3.5, INK);
        canvas.limb((x + dx, y + dy + 4.0), (x + dx + 7.0, y + dy), 3.5, INK);
    }
    canvas.oval(x - 26.0, y + 34.0, 7.0, 5.0 + 3.0 * mood.kick, INK);
    canvas.circle(x - 48.0, y + 20.0, 7.0, fade(CORAL, 0.45));
}

fn star(canvas: &Canvas, x: f32, y: f32, size: f32, turn: f32, color: Color) {
    let points: Vec<(f32, f32)> = (0..10)
        .map(|point| {
            let angle = turn - PI / 2.0 + point as f32 * PI / 5.0;
            let reach = if point % 2 == 0 { size } else { size * 0.5 };
            (x + angle.cos() * reach, y + angle.sin() * reach)
        })
        .collect();
    canvas.shape(&points, color);
}

fn quilt(canvas: &Canvas) {
    let view = canvas.view();
    let stitch = fade(PAPER, 0.16);
    let deep = view.bottom() - HORIZON;
    let first = ((view.x - deep * 1.6) / 150.0).floor() as i32;
    let last = ((view.right() + deep * 1.6) / 150.0).ceil() as i32;
    for seam in first..=last {
        for slant in [1.6, -1.6] {
            let x = seam as f32 * 150.0;
            for dash in 0..(deep / 14.0) as i32 {
                let (from, to) = (dash as f32 * 14.0, dash as f32 * 14.0 + 7.0);
                canvas.line((x + slant * from, HORIZON + from), (x + slant * to, HORIZON + to), 2.0, stitch);
            }
        }
    }
}

fn grand_finale(canvas: &Canvas, mood: Mood) {
    let view = canvas.view();
    sky(canvas, color(0x24081A), color(0x74203A));
    for (radius, shade) in [(330.0, 0x5A1830), (268.0, 0x3C0F24)] {
        canvas.circle(600.0, HORIZON + 20.0, radius + 9.0, color(0xC89340));
        canvas.circle(600.0, HORIZON + 20.0, radius, color(shade));
    }
    organ(canvas, mood);
    for x in [218.0, 982.0] {
        chandelier(canvas, x, mood);
    }
    ground(canvas, color(0x9A5232), color(0x3E1C16));
    boards(canvas);
    footlights(canvas, mood);
    curtains(canvas, view);
}

fn organ(canvas: &Canvas, mood: Mood) {
    for pipe in -7_i32..=7 {
        let from_middle = pipe.unsigned_abs() as f32;
        let breath = (mood.clock * 3.0 + from_middle * 0.9).sin().max(0.0) * mood.processor;
        let tall = 232.0 - from_middle * 19.0 + 12.0 * (from_middle % 2.0);
        let x = 600.0 + pipe as f32 * 32.0;
        let top = HORIZON - tall;
        let gold = mix(color(0xC8913D), color(0xFFE29A), breath * 0.8 + mood.kick * 0.25);
        canvas.soft_block(x - 12.0, top, 24.0, tall + 6.0, 12.0, gold);
        canvas.block(x - 7.0, top + 10.0, 5.0, tall - 14.0, fade(PAPER, 0.3));
        canvas.block(x + 5.0, top + 8.0, 7.0, tall - 8.0, fade(INK, 0.25));
        canvas.oval(x, HORIZON - 34.0, 6.0, 9.0, color(0x4A1A20));
    }
}

fn chandelier(canvas: &Canvas, x: f32, mood: Mood) {
    let gold = color(0xF2B84B);
    let top = canvas.view().y;
    canvas.line((x, top), (x, 112.0), 3.0, gold);
    canvas.oval(x, 112.0, 9.0, 16.0, gold);
    for (dx, dy) in [(-58.0, 130.0), (-30.0, 142.0), (30.0, 142.0), (58.0, 130.0)] {
        let flicker = (mood.clock * 7.0 + x + dx).sin() * 1.5;
        canvas.line((x, 118.0), (x + dx, dy), 4.0, gold);
        canvas.block(x + dx - 3.0, dy - 14.0, 6.0, 14.0, PAPER);
        canvas.circle(x + dx, dy - 20.0, 17.0 + 4.0 * mood.kick, fade(color(0xFFD98A), 0.14));
        canvas.oval(x + dx, dy - 21.0, 4.0, 7.0 + flicker, color(0xFFE29A));
        canvas.circle(x + dx, dy + 8.0, 3.5, fade(SILVER, 0.9));
    }
}

fn boards(canvas: &Canvas) {
    let view = canvas.view();
    let depth = view.bottom() - HORIZON;
    let reach = view.w / 140.0;
    for board in -(reach as i32) - 1..=reach as i32 + 1 {
        let top = (600.0 + board as f32 * 86.0, HORIZON);
        let bottom = (600.0 + board as f32 * 86.0 * (1.0 + depth / 320.0), view.bottom());
        canvas.line(top, bottom, 2.0, fade(color(0x2B100C), 0.5));
    }
    canvas.oval(600.0, 560.0, 430.0, 150.0, fade(color(0xFFD98A), 0.07));
}

fn footlights(canvas: &Canvas, mood: Mood) {
    let view = canvas.view();
    let first = (view.x / 84.0).floor() as i32;
    for lamp in first..=first + (view.w / 84.0) as i32 + 1 {
        let x = lamp as f32 * 84.0 + 42.0;
        canvas.oval(x, HORIZON + 2.0, 30.0, 16.0, fade(color(0xFFD98A), 0.10 + 0.14 * mood.processor));
        canvas.oval(x, HORIZON + 3.0, 9.0, 7.0, color(0xFFE29A));
        canvas.soft_block(x - 13.0, HORIZON + 4.0, 26.0, 9.0, 4.0, color(0x4A1A20));
    }
}

fn curtains(canvas: &Canvas, view: Rect) {
    let (red, fold, gold) = (color(0xB8294A), color(0x8C1A38), color(0xF2B84B));
    for (edge, inward) in [(view.x, 1.0), (view.right(), -1.0)] {
        let spare = if inward > 0.0 { -view.x } else { view.right() - WIDTH };
        let wide = spare.max(0.0) + 74.0;
        for row in 0..30 {
            let y = view.y + view.h * row as f32 / 30.0;
            let next = view.y + view.h * (row + 1) as f32 / 30.0;
            let waist = |y: f32| wide * (1.0 - 0.42 * (-((y - 430.0) / 110.0).powi(2)).exp());
            let (above, below) = (edge + inward * waist(y), edge + inward * waist(next));
            canvas.shape(&[(edge, y), (above, y), (below, next + 0.6), (edge, next + 0.6)], red);
            for pleat in [0.3, 0.68] {
                let at = |side: f32| edge + (side - edge) * pleat;
                canvas.line((at(above), y), (at(below), next), 9.0, fold);
            }
        }
        canvas.inked_limb((edge, 430.0), (edge + inward * wide * 0.58, 424.0), 9.0, gold);
    }
    let swag = 120.0;
    let top = view.y;
    let deep = top + 34.0;
    let first = (view.x / swag).floor() as i32;
    for drape in first..=first + (view.w / swag) as i32 + 1 {
        let x = drape as f32 * swag + swag / 2.0;
        canvas.oval(x, deep, swag / 2.0 + 1.0, 31.0, gold);
        canvas.oval(x, deep - 6.0, swag / 2.0, 30.0, red);
    }
    canvas.block(view.x, top, view.w, deep - top, red);
    for drape in first..=first + (view.w / swag) as i32 + 1 {
        canvas.circle(drape as f32 * swag, deep + 6.0, 9.0, gold);
    }
}

pub fn riser(canvas: &Canvas, style: usize, x: f32, half: f32) {
    let theme = theme::of(style);
    canvas.oval(x, 446.0, half + 22.0, 14.0, fade(INK, 0.25));
    canvas.inked_block(x - half, 376.0, half * 2.0, 70.0, 14.0, theme.riser);
    canvas.inked_block(x - half - 6.0, 370.0, half * 2.0 + 12.0, 24.0, 12.0, theme.riser_top);
    canvas.soft_block(x - half + 6.0, 389.0, half * 2.0 - 12.0, 4.0, 2.0, theme.riser_trim);
}

pub fn empty_seat(canvas: &Canvas, style: usize, x: f32, y: f32, invite: f32, waiting: Color) {
    let theme = theme::of(style);
    canvas.oval(x, y, 62.0 + 8.0 * invite, 15.0 + 2.0 * invite, fade(theme.accent, 0.22 + 0.4 * invite));
    canvas.oval(x, y, 50.0, 8.0, fade(INK, 0.22));
    for leg in [-18.0, 18.0] {
        canvas.inked_limb((x - 20.0 + leg * 0.8, y - 2.0), (x - 20.0, y - 32.0), 3.0, theme.chair);
    }
    canvas.inked_oval(x - 20.0, y - 36.0, 25.0, 7.0, theme.chair);
    canvas.inked_limb((x + 30.0, y - 2.0), (x + 30.0, y - 56.0), 3.0, theme.chair);
    canvas.inked_limb((x + 18.0, y - 1.0), (x + 42.0, y - 1.0), 3.0, theme.chair);
    canvas.inked_block(x + 8.0, y - 82.0, 44.0, 30.0, 4.0, mix(PAPER, theme.chair, 0.15));
    for row in 0..3 {
        let line = y - 74.0 + row as f32 * 8.0;
        canvas.line((x + 14.0, line), (x + 46.0, line), 1.5, fade(INK, 0.45));
    }
    for (across, down) in [(20.0, -66.0), (37.0, -74.0)] {
        let (note, head) = (x + across, y + down - 5.0 * invite);
        canvas.oval(note, head, 5.0, 3.8, INK);
        canvas.oval(note, head, 3.2, 2.2, waiting);
        canvas.limb((note + 4.0, head), (note + 4.0, head - 11.0), 2.0, INK);
    }
}
