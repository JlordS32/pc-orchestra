use macroquad::prelude::*;

pub const WIDTH: f32 = 1200.0;
pub const HEIGHT: f32 = 750.0;

pub const NIGHT: Color = color(0x1D1535);
pub const WALL: Color = color(0x2A1F4A);
pub const FLOOR: Color = color(0x443066);
pub const RISER: Color = color(0x57407F);
pub const RISER_EDGE: Color = color(0x35254F);
pub const CURTAIN: Color = color(0xB3344F);
pub const CURTAIN_FOLD: Color = color(0x8E2440);
pub const INK: Color = color(0x20172F);
pub const PAPER: Color = color(0xFFF6E9);
pub const SOFT: Color = color(0xC5B5E3);
pub const METAL: Color = color(0xFFD166);
pub const WOOD: Color = color(0xA5633A);
pub const SILVER: Color = color(0xDCE3F0);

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
    Color { r: color.r * 0.72, g: color.g * 0.72, b: color.b * 0.78, a: color.a }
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

pub struct Canvas<'a> {
    pub font: &'a Font,
    pub scale: f32,
    pub left: f32,
    pub top: f32,
}

impl<'a> Canvas<'a> {
    pub fn fit(font: &'a Font) -> Self {
        let scale = (screen_width() / WIDTH).min(screen_height() / HEIGHT);
        Canvas {
            font,
            scale,
            left: (screen_width() - WIDTH * scale) / 2.0,
            top: (screen_height() - HEIGHT * scale) / 2.0,
        }
    }

    pub fn at(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.left + x * self.scale, self.top + y * self.scale)
    }

    pub fn back(&self, point: Vec2) -> (f32, f32) {
        ((point.x - self.left) / self.scale, (point.y - self.top) / self.scale)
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

    pub fn block(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let p = self.at(x, y);
        draw_rectangle(p.x, p.y, w * self.scale, h * self.scale, color);
    }

    pub fn soft_block(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
        let r = radius.min(w / 2.0).min(h / 2.0);
        self.block(x + r, y, w - 2.0 * r, h, color);
        self.block(x, y + r, r, h - 2.0 * r, color);
        self.block(x + w - r, y + r, r, h - 2.0 * r, color);
        for (cx, cy) in [(x + r, y + r), (x + w - r, y + r), (x + r, y + h - r), (x + w - r, y + h - r)] {
            self.circle(cx, cy, r, color);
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

    pub fn triangle(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
        draw_triangle(self.at(a.0, a.1), self.at(b.0, b.1), self.at(c.0, c.1), color);
    }

    pub fn text(&self, text: &str, center: f32, baseline: f32, size: f32, color: Color) {
        let pixels = (size * self.scale).round().max(1.0) as u16;
        let width = measure_text(text, Some(self.font), pixels, 1.0).width;
        let p = self.at(center, baseline);
        let params = TextParams { font: Some(self.font), font_size: pixels, color, ..Default::default() };
        draw_text_ex(text, (p.x - width / 2.0).round(), p.y.round(), params);
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        let pixels = (size * self.scale).round().max(1.0) as u16;
        measure_text(text, Some(self.font), pixels, 1.0).width / self.scale
    }

    pub fn pair(&self, first: &str, second: &str, baseline: f32) {
        let middle = 560.0;
        self.text(first, middle - 12.0 - self.width(first, 18.0) / 2.0, baseline, 18.0, METAL);
        self.text(second, middle + 12.0 + self.width(second, 18.0) / 2.0, baseline, 18.0, PAPER);
    }

    pub fn shorten(&self, text: &str, size: f32, widest: f32) -> String {
        let pixels = (size * self.scale).round().max(1.0) as u16;
        let fits = |text: &str| measure_text(text, Some(self.font), pixels, 1.0).width <= widest * self.scale;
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

pub fn draw_speaker(canvas: &Canvas, x: f32, y: f32, size: f32, on: bool) {
    let at = |dx: f32, dy: f32| (x + dx * size, y + dy * size);
    let (left, top) = at(-13.0, -5.0);
    canvas.block(left, top, 8.0 * size, 10.0 * size, PAPER);
    canvas.triangle(at(-9.0, 0.0), at(1.0, -11.0), at(1.0, 11.0), PAPER);
    if on {
        canvas.line(at(6.0, -5.0), at(6.0, 5.0), 3.0 * size, PAPER);
        canvas.line(at(12.0, -9.0), at(12.0, 9.0), 3.0 * size, PAPER);
    } else {
        canvas.line(at(5.0, -5.0), at(14.0, 5.0), 3.0 * size, PAPER);
        canvas.line(at(14.0, -5.0), at(5.0, 5.0), 3.0 * size, PAPER);
    }
}
