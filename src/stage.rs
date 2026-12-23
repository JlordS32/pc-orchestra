use crate::activity::speed_label;
use crate::band::{Band, Hit, Player};
use crate::instruments::Instrument;
use crate::musicians::{self, Pose};
use crate::paint::*;
use crate::seats::SEATS;
use macroquad::prelude::*;

const PLAYERS: usize = SEATS + 2;
const DRUMS: usize = SEATS;
const BASS: usize = SEATS + 1;
const MOST_FLOATING: usize = 90;
const FLOAT_SECONDS: f32 = 1.2;
const FRONT_SIZE: f32 = 1.25;
const PLACES: [(f32, f32); PLAYERS] = [
    (170.0, 585.0),
    (342.0, 625.0),
    (514.0, 645.0),
    (686.0, 645.0),
    (858.0, 625.0),
    (1030.0, 585.0),
    (725.0, 385.0),
    (395.0, 385.0),
];

#[derive(Clone, Default)]
struct Label {
    name: String,
    detail: String,
}

#[derive(Clone, Default)]
struct Place {
    instrument: Option<Instrument>,
    label: Label,
    loudness: f32,
    pose: Pose,
}

struct Floating {
    x: f32,
    y: f32,
    drift: f32,
    size: f32,
    age: f32,
    color: Color,
}

pub struct Stage {
    font: Font,
    places: [Place; PLAYERS],
    floating: Vec<Floating>,
    clock: f32,
    hushed: bool,
}

pub struct Snapshot {
    places: [Place; PLAYERS],
    hits: Vec<Hit>,
    hushed: bool,
}

impl Snapshot {
    pub fn of(band: &mut Band) -> Self {
        let mut places: [Place; PLAYERS] = Default::default();
        for (place, seat) in places.iter_mut().zip(&band.seats.musicians) {
            if let Some(musician) = seat {
                place.instrument = Some(musician.instrument);
                place.loudness = musician.loudness;
                place.label.name = musician.name.clone();
                place.label.detail = speed_label(musician.bytes_per_second);
            }
        }
        places[DRUMS] = Place {
            instrument: Some(Instrument::Kick),
            loudness: band.processor.max(0.05),
            label: Label { name: "Processor".to_string(), detail: format!("{:.0}%", band.activity.processor * 100.0) },
            ..Default::default()
        };
        places[BASS] = Place {
            instrument: Some(Instrument::Bass),
            loudness: band.disk,
            label: Label { name: "Disk".to_string(), detail: speed_label(band.activity.disk_bytes_per_second) },
            ..Default::default()
        };
        Snapshot { places, hits: band.take_hits(), hushed: band.hushed }
    }
}

impl Stage {
    pub fn new(font: Font) -> Self {
        Stage { font, places: Default::default(), floating: Vec::new(), clock: 0.0, hushed: false }
    }

    pub fn update(&mut self, snapshot: Snapshot, seconds: f32) {
        self.clock += seconds;
        self.hushed = snapshot.hushed;
        for (index, (place, new)) in self.places.iter_mut().zip(snapshot.places).enumerate() {
            let mut pose = place.pose;
            pose.energy *= (-seconds * 7.0).exp();
            pose.awake = new.loudness > 0.02 && !snapshot.hushed;
            pose.blink = (self.clock + index as f32 * 1.37) % 3.7 < 0.12;
            *place = Place { pose, ..new };
        }
        for hit in snapshot.hits {
            self.show(hit);
        }
        for note in &mut self.floating {
            note.age += seconds;
            note.y -= 46.0 * seconds;
            note.x += note.drift * seconds;
        }
        self.floating.retain(|note| note.age < FLOAT_SECONDS);
    }

    fn show(&mut self, hit: Hit) {
        if self.hushed {
            return;
        }
        let index = match hit.player {
            Player::Seat(seat) => seat,
            Player::Drums => DRUMS,
            Player::Bass => BASS,
        };
        let pose = &mut self.places[index].pose;
        pose.beat += 1;
        pose.energy = pose.energy.max(0.35 + 0.65 * hit.note.strength);
        if hit.note.instrument.is_drum() || self.floating.len() >= MOST_FLOATING {
            return;
        }
        let (x, y) = PLACES[index];
        let lean = (pose.beat as f32 * 0.618).fract() - 0.5;
        self.floating.push(Floating {
            x: x + lean * 110.0,
            y: y - 150.0,
            drift: lean * 60.0,
            size: 6.0 + 5.0 * hit.note.strength,
            age: 0.0,
            color: musicians::color_of(hit.note.instrument),
        });
    }

    pub fn draw(&self, message: Option<&str>) {
        clear_background(NIGHT);
        let canvas = Canvas::fit(&self.font);
        self.draw_room(&canvas);
        for index in [BASS, DRUMS, 0, 5, 1, 4, 2, 3] {
            self.draw_place(&canvas, index);
        }
        for note in &self.floating {
            draw_note(&canvas, note);
        }
        for index in 0..PLAYERS {
            self.draw_label(&canvas, index);
        }
        let hint = if self.hushed { "Hushed. Press Space to play" } else { "Space to hush" };
        canvas.text(message.unwrap_or(hint), WIDTH / 2.0, 736.0, 17.0, SOFT);
    }

    fn draw_room(&self, canvas: &Canvas) {
        let (w, h) = (screen_width(), screen_height());
        let back = canvas.at(0.0, 312.0).y;
        draw_rectangle(0.0, 0.0, w, back, WALL);
        draw_rectangle(0.0, back, w, h - back, FLOOR);
        for (index, (x, y)) in PLACES.iter().enumerate() {
            let place = &self.places[index];
            if place.pose.awake {
                let light = 0.05 + 0.10 * place.loudness + 0.06 * place.pose.energy;
                let color = fade(PAPER, light);
                let lamp = 600.0 + (x - 600.0) * 0.9;
                canvas.triangle((lamp, 0.0), (x - 78.0, *y), (x + 78.0, *y), color);
                canvas.oval(*x, *y, 78.0, 18.0, color);
            }
        }
        for (x, wide) in [(395.0, 115.0), (725.0, 160.0)] {
            canvas.soft_block(x - wide, 380.0, wide * 2.0, 68.0, 12.0, RISER_EDGE);
            canvas.soft_block(x - wide, 372.0, wide * 2.0, 26.0, 12.0, RISER);
        }
        self.draw_curtains(canvas);
    }

    fn draw_curtains(&self, canvas: &Canvas) {
        let (w, h) = (screen_width(), screen_height());
        let fold = 26.0 * canvas.scale;
        let side = canvas.left + 62.0 * canvas.scale;
        let folds = (side / fold).ceil() as i32;
        for index in 0..folds {
            let color = if index % 2 == 0 { CURTAIN } else { CURTAIN_FOLD };
            let x = side - (index + 1) as f32 * fold;
            draw_rectangle(x, 0.0, fold + 1.0, h, color);
            draw_rectangle(w - x - fold, 0.0, fold + 1.0, h, color);
        }
        let swag = 60.0 * canvas.scale;
        let deep = canvas.at(0.0, 34.0).y;
        draw_rectangle(0.0, 0.0, w, deep, CURTAIN);
        for index in 0..=(w / swag) as i32 {
            let x = (index as f32 + 0.5) * swag;
            let color = if index % 2 == 0 { CURTAIN } else { CURTAIN_FOLD };
            draw_rectangle(x - swag / 2.0, 0.0, swag, deep, color);
            fill_oval(vec2(x, deep), swag / 2.0, swag * 0.36, color);
        }
    }

    fn draw_place(&self, canvas: &Canvas, index: usize) {
        let place = &self.places[index];
        let (x, y) = PLACES[index];
        let Some(instrument) = place.instrument else {
            draw_stool(canvas, x, y);
            return;
        };
        let player = canvas.zoom(x, y, FRONT_SIZE);
        musicians::draw(&player, instrument, place.pose);
        if !place.pose.awake {
            let float = (self.clock * 1.6 + index as f32).sin() * 4.0;
            player.text("z", -34.0, -104.0 + float, 22.0, SOFT);
            player.text("z", -48.0, -122.0 - float, 16.0, SOFT);
        }
    }

    fn draw_label(&self, canvas: &Canvas, index: usize) {
        let place = &self.places[index];
        let (x, y) = PLACES[index];
        let Some(instrument) = place.instrument else { return };
        let lower = if index >= SEATS { 6.0 } else { 0.0 };
        let name = canvas.shorten(&place.label.name, 21.0, 164.0);
        canvas.text(&name, x, y + 32.0 + lower, 21.0, PAPER);
        let detail = format!("{}  {}", instrument.title(), place.label.detail);
        canvas.text(&detail, x, y + 52.0 + lower, 16.0, SOFT);
    }
}

fn draw_stool(canvas: &Canvas, x: f32, y: f32) {
    for (foot, seat) in [(-20.0, -12.0), (20.0, 12.0), (0.0, 0.0)] {
        canvas.line((x + foot, y), (x + seat, y - 36.0), 5.0, RISER_EDGE);
    }
    canvas.oval(x, y - 38.0, 26.0, 8.0, RISER);
}

fn draw_note(canvas: &Canvas, note: &Floating) {
    let left = 1.0 - note.age / FLOAT_SECONDS;
    let color = fade(note.color, left.min(0.5) * 2.0);
    let r = note.size;
    canvas.oval(note.x, note.y, r * 1.2, r * 0.9, color);
    canvas.line((note.x + r, note.y), (note.x + r, note.y - r * 4.0), r * 0.4, color);
    canvas.triangle(
        (note.x + r, note.y - r * 4.0),
        (note.x + r * 2.6, note.y - r * 2.4),
        (note.x + r, note.y - r * 2.6),
        color,
    );
}
