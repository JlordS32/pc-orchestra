use crate::activity::speed_label;
use crate::band::{Band, Hit, Player};
use crate::instruments::Instrument;
use crate::musicians::{self, Pose};
use crate::paint::*;
use crate::seats::SEATS;
use macroquad::prelude::*;
use std::collections::VecDeque;

pub const PLAYERS: usize = SEATS + 3;
const DRUMS: usize = SEATS;
const BASS: usize = SEATS + 1;
const SINGER: usize = SEATS + 2;
const BACK_TO_FRONT: [usize; PLAYERS] = [BASS, SINGER, DRUMS, 0, 5, 1, 4, 2, 3];
const MOST_FLOATING: usize = 90;
const FLOAT_SECONDS: f32 = 1.2;
const PLAYER_SIZE: f32 = 1.25;
const ENTRANCE_SECONDS: f32 = 0.45;
const PLACES: [(f32, f32); PLAYERS] = [
    (170.0, 578.0),
    (342.0, 606.0),
    (514.0, 620.0),
    (686.0, 620.0),
    (858.0, 606.0),
    (1030.0, 578.0),
    (600.0, 385.0),
    (285.0, 385.0),
    (915.0, 385.0),
];
const RISERS: [(f32, f32); 3] = [(285.0, 110.0), (600.0, 160.0), (915.0, 110.0)];
const HISTORY_SECONDS: f32 = 0.5;
const HISTORY_LENGTH: usize = 120;

#[derive(Clone, Default)]
struct Place {
    instrument: Option<Instrument>,
    name: String,
    detail: String,
    loudness: f32,
    muted: bool,
    pose: Pose,
    entrance: f32,
    history: VecDeque<f32>,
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
    places: [Place; PLAYERS],
    floating: Vec<Floating>,
    clock: f32,
    until_history: f32,
    hushed: bool,
}

pub struct Snapshot {
    places: [Place; PLAYERS],
    hits: Vec<Hit>,
    hushed: bool,
}

fn player_at(index: usize) -> Player {
    match index {
        DRUMS => Player::Drums,
        BASS => Player::Bass,
        SINGER => Player::Singer,
        seat => Player::Seat(seat),
    }
}

fn index_of(player: Player) -> usize {
    match player {
        Player::Drums => DRUMS,
        Player::Bass => BASS,
        Player::Singer => SINGER,
        Player::Seat(seat) => seat,
    }
}

impl Snapshot {
    pub fn of(band: &mut Band) -> Self {
        let mut places: [Place; PLAYERS] = Default::default();
        for (index, place) in places.iter_mut().enumerate() {
            let player = player_at(index);
            place.name = band.name_of(player).unwrap_or_default();
            place.muted = band.is_muted(player);
            let now = &band.activity;
            (place.instrument, place.loudness, place.detail) = match player {
                Player::Drums => {
                    let percent = format!("{:.0}%", now.processor * 100.0);
                    (Some(Instrument::Kick), band.loudness.processor.max(0.05), percent)
                }
                Player::Bass => (Some(Instrument::Bass), band.loudness.disk, speed_label(now.disk_bytes_per_second)),
                Player::Singer => {
                    (Some(Instrument::Choir), band.loudness.memory, format!("{:.0}%", now.memory * 100.0))
                }
                Player::Seat(seat) => match &band.seats.musicians[seat] {
                    Some(musician) => {
                        (Some(musician.instrument), musician.loudness, speed_label(musician.bytes_per_second))
                    }
                    None => (None, 0.0, String::new()),
                },
            };
        }
        Snapshot { places, hits: band.take_hits(), hushed: band.hushed }
    }
}

impl Default for Stage {
    fn default() -> Self {
        Stage::new()
    }
}

impl Stage {
    pub fn new() -> Self {
        Stage { places: Default::default(), floating: Vec::new(), clock: 0.0, until_history: 0.0, hushed: false }
    }

    pub fn update(&mut self, snapshot: Snapshot, seconds: f32) {
        self.clock += seconds;
        self.hushed = snapshot.hushed;
        self.until_history -= seconds;
        let remember = self.until_history <= 0.0;
        if remember {
            self.until_history = HISTORY_SECONDS;
        }
        for (index, (place, mut new)) in self.places.iter_mut().zip(snapshot.places).enumerate() {
            if new.name == place.name {
                new.pose = place.pose;
                new.history = std::mem::take(&mut place.history);
                new.entrance = place.entrance;
            }
            new.entrance = (new.entrance + seconds / ENTRANCE_SECONDS).min(1.0);
            new.pose.energy *= (-seconds * 7.0).exp();
            new.pose.awake = new.loudness > 0.02 && !snapshot.hushed && !new.muted;
            new.pose.blink = (self.clock + index as f32 * 1.37) % 3.7 < 0.12;
            if remember {
                new.history.push_back(new.loudness);
                if new.history.len() > HISTORY_LENGTH {
                    new.history.pop_front();
                }
            }
            *place = new;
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
        let index = index_of(hit.player);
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

    pub fn player_under(&self, canvas: &Canvas, point: Vec2) -> Option<Player> {
        let (x, y) = canvas.back(point);
        let touches = |index: &&usize| {
            let (feet_x, feet_y) = PLACES[**index];
            self.places[**index].instrument.is_some()
                && (x - feet_x).abs() < 68.0
                && (-140.0..55.0).contains(&(y - feet_y))
        };
        BACK_TO_FRONT.iter().rev().find(touches).map(|index| player_at(*index))
    }

    pub fn draw(&self, canvas: &Canvas) {
        self.draw_room(canvas);
        for index in BACK_TO_FRONT {
            self.draw_place(canvas, index);
        }
        for note in &self.floating {
            draw_note(canvas, note);
        }
        for index in 0..PLAYERS {
            self.draw_label(canvas, index);
        }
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
                let color = fade(PAPER, light * place.entrance);
                let lamp = 600.0 + (x - 600.0) * 0.9;
                let top = canvas.top.max(0.0) / canvas.scale;
                canvas.triangle((lamp, -top), (x - 78.0, *y), (x + 78.0, *y), color);
                canvas.oval(*x, *y, 78.0, 18.0, color);
            }
        }
        for (x, wide) in RISERS {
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
        let deep = (34.0 * canvas.scale).max(canvas.top * 0.5);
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
        let bounce = 1.0 + 0.25 * (place.entrance * std::f32::consts::PI).sin();
        let player = canvas.zoom(x, y, PLAYER_SIZE * place.entrance * bounce);
        musicians::draw(&player, instrument, place.pose);
        if !place.pose.awake && !place.muted {
            let float = (self.clock * 1.6 + index as f32).sin() * 4.0;
            player.text("z", -34.0, -104.0 + float, 22.0, SOFT);
            player.text("z", -48.0, -122.0 - float, 16.0, SOFT);
        }
        if place.muted {
            let (x, y) = (-38.0, -104.0);
            player.circle(x, y, 14.0, INK);
            draw_speaker(&player, x, y, 0.62, false);
        }
    }

    fn draw_label(&self, canvas: &Canvas, index: usize) {
        let place = &self.places[index];
        let (x, y) = PLACES[index];
        let Some(instrument) = place.instrument else { return };
        let lower = if index >= SEATS { 6.0 } else { 0.0 };
        let name = canvas.shorten(&place.name, 21.0, 164.0);
        let part = if place.muted { "muted" } else { instrument.title() };
        let detail = format!("{part}  {}", place.detail);
        if index >= SEATS {
            let wide = canvas.width(&name, 21.0).max(canvas.width(&detail, 16.0)) + 12.0;
            canvas.soft_block(x - wide / 2.0, y + 19.0, wide, 43.0, 8.0, RISER_EDGE);
        }
        canvas.text(&name, x, y + 32.0 + lower, 21.0, PAPER);
        canvas.text(&detail, x, y + 52.0 + lower, 16.0, SOFT);
    }

    pub fn draw_card(&self, canvas: &Canvas, player: Player) {
        let index = index_of(player);
        let place = &self.places[index];
        let Some(instrument) = place.instrument else { return };
        let (w, h) = (270.0, if index < SEATS { 176.0 } else { 154.0 });
        let left = (PLACES[index].0 - w / 2.0).clamp(80.0, WIDTH - 80.0 - w);
        let top = PLACES[index].1 - 150.0 - h;
        let top = if top < 50.0 { PLACES[index].1 + 72.0 } else { top };
        let middle = left + w / 2.0;
        canvas.soft_block(left, top, w, h, 14.0, INK);
        canvas.text(&canvas.shorten(&place.name, 20.0, w - 30.0), middle, top + 30.0, 20.0, PAPER);
        canvas.text(&format!("{}  {}", instrument.title(), place.detail), middle, top + 51.0, 15.0, SOFT);
        let bar = (w - 30.0) / HISTORY_LENGTH as f32;
        let start = left + 15.0 + (HISTORY_LENGTH - place.history.len()) as f32 * bar;
        for (column, loudness) in place.history.iter().enumerate() {
            let tall = (loudness * 44.0).max(1.5);
            let x = start + column as f32 * bar;
            canvas.block(x, top + 108.0 - tall, bar + 0.3, tall, musicians::color_of(instrument));
        }
        canvas.text("the last minute", middle, top + 124.0, 13.0, SOFT);
        let click = if place.muted { "Click to unmute" } else { "Click to mute" };
        canvas.text(click, middle, top + 145.0, 15.0, PAPER);
        if index < SEATS {
            canvas.text("Right-click for another instrument", middle, top + 166.0, 15.0, PAPER);
        }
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
