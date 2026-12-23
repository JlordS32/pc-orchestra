use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;

pub const WIDTH: f32 = 1200.0;
pub const HEIGHT: f32 = 750.0;
pub const OUTLINE: f32 = 3.5;
const SMALLEST_LETTERS: f32 = 10.0;
const SPREAD: f32 = 1080.0;
const STAGE_BOTTOM: f32 = 688.0;
const BAR_ROOM: f32 = 62.0;
const BAR_SPAN: f32 = 724.0;
const SKY_SHARE: f32 = 0.66;
const PANEL: (f32, f32) = (660.0, 590.0);
const PANEL_MIDDLE: f32 = 373.0;
const SMALLEST_LABELS: f32 = 0.72;
const TIGHT_TAG_TOP: f32 = 626.0;
const TIGHT_TAG_HEIGHT: f32 = 50.0;

pub const INK: Color = color(0x241A36);
pub const PAPER: Color = color(0xFFF7EA);
pub const MIST: Color = color(0xBDB3D6);
pub const CORAL: Color = color(0xFF6B5E);
pub const SUN: Color = color(0xFFCB47);
pub const MINT: Color = color(0x45D6B0);
pub const WOOD: Color = color(0xB86F45);
pub const SILVER: Color = color(0xE3E9F7);

const fn part(hex: u32, shift: u32) -> f32 {
    ((hex >> shift) & 0xFF) as f32 / 255.0
}

pub const fn color(hex: u32) -> Color {
    Color { r: part(hex, 16), g: part(hex, 8), b: part(hex, 0), a: 1.0 }
}

pub fn fade(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

pub fn darker(color: Color) -> Color {
    Color { r: color.r * 0.76, g: color.g * 0.72, b: color.b * 0.8, a: color.a }
}

pub fn mix(from: Color, to: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    let step = |a: f32, b: f32| a + (b - a) * amount;
    Color { r: step(from.r, to.r), g: step(from.g, to.g), b: step(from.b, to.b), a: step(from.a, to.a) }
}

pub fn scatter(index: usize, salt: u32) -> f32 {
    let mut x = (index as u32).wrapping_add(salt.wrapping_mul(0x9E37_79B9)).wrapping_add(1);
    x = (x ^ (x >> 16)).wrapping_mul(0x45D9_F3B5);
    x = (x ^ (x >> 16)).wrapping_mul(0x45D9_F3B5);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

pub fn fill_oval(center: Vec2, across: f32, down: f32, color: Color) {
    let sides = (across.max(down).sqrt() * 5.0).clamp(12.0, 72.0) as u16;
    let mut previous = center + vec2(across, 0.0);
    for side in 1..=sides {
        let angle = side as f32 / sides as f32 * std::f32::consts::TAU;
        let next = center + vec2(angle.cos() * across, angle.sin() * down);
        draw_triangle(center, previous, next, color);
        previous = next;
    }
}

pub fn bar_room() -> f32 {
    BAR_ROOM * interface_scale()
}

fn interface_scale() -> f32 {
    let (wide, high) = (screen_width(), screen_height());
    (wide / WIDTH).min(high / HEIGHT).max(1.0).min(wide / BAR_SPAN)
}

pub struct Canvas<'a> {
    pub font: &'a Font,
    pub scale: f32,
    pub left: f32,
    pub top: f32,
}

impl<'a> Canvas<'a> {
    pub fn fit(font: &'a Font) -> Self {
        let (wide, high) = (screen_width(), screen_height());
        let room = high - bar_room();
        let fitted = |bottom: f32| (wide / SPREAD).min(room / bottom);
        let tags = TIGHT_TAG_TOP + TIGHT_TAG_HEIGHT * (SMALLEST_LABELS / fitted(STAGE_BOTTOM)).max(1.0);
        let bottom = tags.max(STAGE_BOTTOM);
        let scale = fitted(bottom);
        Canvas { font, scale, left: (wide - WIDTH * scale) / 2.0, top: (room - bottom * scale) * SKY_SHARE }
    }

    pub fn along_bottom(font: &'a Font) -> Self {
        let scale = interface_scale();
        Canvas { font, scale, left: (screen_width() - WIDTH * scale) / 2.0, top: screen_height() - HEIGHT * scale }
    }

    pub fn along_top(font: &'a Font) -> Self {
        let scale = interface_scale();
        Canvas { font, scale, left: (screen_width() - WIDTH * scale) / 2.0, top: 0.0 }
    }

    pub fn top_right(font: &'a Font) -> Self {
        let scale = interface_scale();
        Canvas { font, scale, left: screen_width() - WIDTH * scale, top: 0.0 }
    }

    pub fn panel(font: &'a Font) -> Self {
        let (wide, high) = (screen_width(), screen_height());
        let scale = (wide / PANEL.0).min(high / PANEL.1).min(interface_scale().max(1.0));
        Canvas { font, scale, left: wide / 2.0 - WIDTH / 2.0 * scale, top: high / 2.0 - PANEL_MIDDLE * scale }
    }

    pub fn label_zoom(&self) -> f32 {
        (SMALLEST_LABELS / self.scale).max(1.0)
    }

    pub fn at(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.left + x * self.scale, self.top + y * self.scale)
    }

    pub fn back(&self, point: Vec2) -> (f32, f32) {
        ((point.x - self.left) / self.scale, (point.y - self.top) / self.scale)
    }

    pub fn view(&self) -> Rect {
        let (left, top) = self.back(vec2(0.0, 0.0));
        Rect::new(left, top, screen_width() / self.scale, screen_height() / self.scale)
    }

    pub fn zoom(&self, x: f32, y: f32, times: f32) -> Self {
        let origin = self.at(x, y);
        Canvas { font: self.font, scale: self.scale * times, left: origin.x, top: origin.y }
    }

    pub fn circle(&self, x: f32, y: f32, radius: f32, color: Color) {
        self.oval(x, y, radius, radius, color);
    }

    pub fn oval(&self, x: f32, y: f32, across: f32, down: f32, color: Color) {
        let p = self.at(x, y);
        fill_oval(p, across * self.scale, down * self.scale, color);
    }

    pub fn inked_circle(&self, x: f32, y: f32, radius: f32, color: Color) {
        self.inked_oval(x, y, radius, radius, color);
    }

    pub fn inked_oval(&self, x: f32, y: f32, across: f32, down: f32, color: Color) {
        self.oval(x, y, across + OUTLINE, down + OUTLINE, fade(INK, color.a));
        self.oval(x, y, across, down, color);
    }

    pub fn block(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let p = self.at(x, y);
        draw_rectangle(p.x, p.y, w * self.scale, h * self.scale, color);
    }

    pub fn shaded(&self, area: Rect, top: Color, bottom: Color) {
        let corners = [
            ((area.left(), area.top()), top),
            ((area.right(), area.top()), top),
            ((area.right(), area.bottom()), bottom),
            ((area.left(), area.bottom()), bottom),
        ];
        self.blend(&corners, &[0, 1, 2, 0, 2, 3]);
    }

    pub fn beam(&self, lamp: (f32, f32), foot: (f32, f32), half: f32, color: Color) {
        let corners = [(lamp, fade(color, 0.0)), ((foot.0 - half, foot.1), color), ((foot.0 + half, foot.1), color)];
        self.blend(&corners, &[0, 1, 2]);
    }

    fn blend(&self, corners: &[((f32, f32), Color)], indices: &[u16]) {
        let vertices = corners
            .iter()
            .map(|&((x, y), color)| {
                let p = self.at(x, y);
                Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, color)
            })
            .collect();
        draw_mesh(&Mesh { vertices, indices: indices.to_vec(), texture: None });
    }

    pub fn soft_block(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
        let r = radius.min(w / 2.0).min(h / 2.0);
        let corners = [(x + w - r, y + h - r), (x + r, y + h - r), (x + r, y + r), (x + w - r, y + r)];
        let mut points = Vec::with_capacity(36);
        for (quarter, (cx, cy)) in corners.into_iter().enumerate() {
            for step in 0..=8 {
                let angle = (quarter as f32 + step as f32 / 8.0) * std::f32::consts::FRAC_PI_2;
                points.push((cx + r * angle.cos(), cy + r * angle.sin()));
            }
        }
        self.shape(&points, color);
    }

    pub fn inked_block(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
        let o = OUTLINE;
        self.soft_block(x - o, y - o, w + 2.0 * o, h + 2.0 * o, radius + o, fade(INK, color.a));
        self.soft_block(x, y, w, h, radius, color);
    }

    pub fn shape(&self, points: &[(f32, f32)], color: Color) {
        let count = points.len() as f32;
        let sum = points.iter().fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
        let middle = self.at(sum.0 / count, sum.1 / count);
        let mut previous = points[points.len() - 1];
        for &point in points {
            draw_triangle(middle, self.at(previous.0, previous.1), self.at(point.0, point.1), color);
            previous = point;
        }
    }

    pub fn line(&self, from: (f32, f32), to: (f32, f32), thickness: f32, color: Color) {
        let (a, b) = (self.at(from.0, from.1), self.at(to.0, to.1));
        draw_line(a.x, a.y, b.x, b.y, thickness * self.scale, color);
    }

    pub fn limb(&self, from: (f32, f32), to: (f32, f32), thickness: f32, color: Color) {
        self.line(from, to, thickness, color);
        self.circle(from.0, from.1, thickness / 2.0, color);
        self.circle(to.0, to.1, thickness / 2.0, color);
    }

    pub fn inked_limb(&self, from: (f32, f32), to: (f32, f32), thickness: f32, color: Color) {
        self.limb(from, to, thickness + 2.0 * OUTLINE, fade(INK, color.a));
        self.limb(from, to, thickness, color);
    }

    pub fn triangle(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
        draw_triangle(self.at(a.0, a.1), self.at(b.0, b.1), self.at(c.0, c.1), color);
    }

    pub fn inked_triangle(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
        self.triangle(a, b, c, color);
        for (from, to) in [(a, b), (b, c), (c, a)] {
            self.limb(from, to, OUTLINE, fade(INK, color.a));
        }
    }

    pub fn text(&self, text: &str, center: f32, baseline: f32, size: f32, color: Color) {
        let width = self.width(text, size);
        self.text_from(text, center - width / 2.0, baseline, size, color);
    }

    pub fn text_from(&self, text: &str, left: f32, baseline: f32, size: f32, color: Color) {
        let pixels = self.pixels(size);
        let p = self.at(left, baseline);
        let params = TextParams { font: Some(self.font), font_size: pixels, color, ..Default::default() };
        draw_text_ex(text, p.x.round(), p.y.round(), params);
    }

    fn pixels(&self, size: f32) -> u16 {
        (size * self.scale).round().max(SMALLEST_LETTERS) as u16
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        let pixels = self.pixels(size);
        measure_text(text, Some(self.font), pixels, 1.0).width / self.scale
    }

    pub fn shorten(&self, text: &str, size: f32, widest: f32) -> String {
        let fits = |text: &str| self.width(text, size) <= widest;
        if fits(text) {
            return text.to_string();
        }
        let mut letters: Vec<char> = text.chars().collect();
        while letters.pop().is_some() {
            let short = format!("{}...", letters.iter().collect::<String>().trim_end());
            if fits(&short) {
                return short;
            }
        }
        String::new()
    }
}

pub fn draw_speaker(canvas: &Canvas, x: f32, y: f32, size: f32, on: bool, color: Color) {
    let at = |dx: f32, dy: f32| (x + dx * size, y + dy * size);
    let (left, top) = at(-13.0, -5.0);
    canvas.block(left, top, 8.0 * size, 10.0 * size, color);
    canvas.triangle(at(-9.0, 0.0), at(1.0, -11.0), at(1.0, 11.0), color);
    if on {
        canvas.limb(at(6.0, -4.0), at(6.0, 4.0), 3.0 * size, color);
        canvas.limb(at(12.0, -8.0), at(12.0, 8.0), 3.0 * size, color);
    } else {
        canvas.limb(at(5.0, -5.0), at(14.0, 5.0), 3.0 * size, color);
        canvas.limb(at(14.0, -5.0), at(5.0, 5.0), 3.0 * size, color);
    }
}
