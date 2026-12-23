use crate::activity::speed_label;
use crate::band::{Band, Hit, Player};
use crate::instruments::Instrument;
use crate::musicians::{self, Pose};
use crate::paint::*;
use crate::seats::SEATS;
use crate::sets::{self, Mood};
use crate::theme;
use macroquad::prelude::*;
use std::collections::VecDeque;

pub const PLAYERS: usize = SEATS + 3;
const DRUMS: usize = SEATS;
const BASS: usize = SEATS + 1;
const SINGER: usize = SEATS + 2;
const BACK_TO_FRONT: [usize; PLAYERS] = [BASS, SINGER, DRUMS, 0, 5, 1, 4, 2, 3];
const MOST_FLOATING: usize = 90;
const NOTE_GAP_SECONDS: f32 = 0.24;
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
const TAG_WIDEST: f32 = 188.0;
const CHANGE_SECONDS: f32 = 0.5;
const CARD_WIDTH: f32 = 284.0;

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
    last_note: f32,
}

struct Floating {
    x: f32,
    y: f32,
    drift: f32,
    size: f32,
    age: f32,
    color: Color,
    pair: bool,
}

pub struct Stage {
    places: [Place; PLAYERS],
    floating: Vec<Floating>,
    clock: f32,
    until_history: f32,
    hushed: bool,
    style: usize,
    changing: f32,
    mood: Mood,
}

pub struct Snapshot {
    style: usize,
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
        Snapshot { style: band.settings.style, places, hits: band.take_hits(), hushed: band.hushed }
    }
}

impl Default for Stage {
    fn default() -> Self {
        Stage::new()
    }
}

impl Stage {
    pub fn new() -> Self {
        Stage {
            places: Default::default(),
            floating: Vec::new(),
            clock: 0.0,
            until_history: 0.0,
            hushed: false,
            style: 0,
            changing: 0.0,
            mood: Mood::default(),
        }
    }

    pub fn update(&mut self, snapshot: Snapshot, seconds: f32) {
        self.clock += seconds;
        self.hushed = snapshot.hushed;
        self.changing = (self.changing - seconds / CHANGE_SECONDS).max(0.0);
        if snapshot.style != self.style {
            self.style = snapshot.style;
            self.changing = 1.0;
        }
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
                new.last_note = place.last_note;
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
        self.feel(seconds);
        for note in &mut self.floating {
            note.age += seconds;
            note.y -= 46.0 * seconds;
            note.x += note.drift * seconds;
        }
        self.floating.retain(|note| note.age < FLOAT_SECONDS);
    }

    fn feel(&mut self, seconds: f32) {
        let processor = self.places[DRUMS].loudness;
        let mood = &mut self.mood;
        mood.clock = self.clock;
        mood.road += seconds * (0.25 + 1.6 * processor);
        mood.kick = if self.hushed { 0.0 } else { self.places[DRUMS].pose.energy };
        mood.processor = processor;
        mood.disk = self.places[BASS].loudness;
        mood.memory = self.places[SINGER].loudness;
    }

    fn show(&mut self, hit: Hit) {
        if self.hushed {
            return;
        }
        let index = index_of(hit.player);
        let place = &mut self.places[index];
        let pose = &mut place.pose;
        pose.beat += 1;
        pose.energy = pose.energy.max(0.35 + 0.65 * hit.note.strength);
        let crowded = self.clock - place.last_note < NOTE_GAP_SECONDS || self.floating.len() >= MOST_FLOATING;
        if hit.note.instrument.is_drum() || crowded {
            return;
        }
        place.last_note = self.clock;
        let (x, y) = PLACES[index];
        let lean = (pose.beat as f32 * 0.618).fract() - 0.5;
        let side = if lean < 0.0 { -1.0 } else { 1.0 };
        self.floating.push(Floating {
            x: x + side * (34.0 + lean.abs() * 56.0),
            y: y - 138.0 - lean.abs() * 30.0,
            drift: side * (6.0 + lean.abs() * 30.0),
            size: 5.0 + 4.0 * hit.note.strength,
            age: 0.0,
            color: musicians::color_of(hit.note.instrument),
            pair: pose.beat.is_multiple_of(3),
        });
    }

    pub fn player_under(&self, canvas: &Canvas, point: Vec2) -> Option<Player> {
        let (x, y) = canvas.back(point);
        let touches = |index: &&usize| {
            let (feet_x, feet_y) = PLACES[**index];
            self.places[**index].instrument.is_some()
                && (x - feet_x).abs() < 68.0
                && (-150.0..64.0).contains(&(y - feet_y))
        };
        BACK_TO_FRONT.iter().rev().find(touches).map(|index| player_at(*index))
    }

    pub fn draw(&self, canvas: &Canvas) {
        sets::draw(canvas, self.style, self.mood);
        self.draw_lights(canvas);
        for (x, wide) in RISERS {
            sets::riser(canvas, self.style, x, wide);
        }
        for index in BACK_TO_FRONT {
            self.draw_place(canvas, index);
        }
        for note in &self.floating {
            draw_note(canvas, note);
        }
        for index in 0..PLAYERS {
            self.draw_label(canvas, index);
        }
        if self.places[..SEATS].iter().all(|place| place.instrument.is_none()) {
            let waiting = "Apps join the band when they use the internet";
            let wide = canvas.width(waiting, 18.0) + 40.0;
            canvas.soft_block(600.0 - wide / 2.0, 644.0, wide, 36.0, 18.0, fade(INK, 0.85));
            canvas.text(waiting, 600.0, 668.0, 18.0, PAPER);
        }
        if self.changing > 0.0 {
            let view = canvas.view();
            canvas.block(view.x, view.y, view.w, view.h, fade(INK, self.changing * self.changing));
        }
    }

    fn draw_lights(&self, canvas: &Canvas) {
        let theme = theme::of(self.style);
        let spotlight = theme.spotlight;
        let top = canvas.view().y.max(-110.0);
        for (place, (x, y)) in self.places.iter().zip(PLACES) {
            if place.pose.awake {
                let light = 0.04 + 0.07 * place.loudness + 0.05 * place.pose.energy;
                let lamp = 600.0 + (x - 600.0) * 0.9;
                canvas.beam((lamp, top), (x, y), 76.0, fade(spotlight, theme.beam * light * place.entrance));
                canvas.oval(x, y, 76.0, 17.0, fade(spotlight, (light * 2.2) * place.entrance));
            }
        }
    }

    fn draw_place(&self, canvas: &Canvas, index: usize) {
        let place = &self.places[index];
        let (x, y) = PLACES[index];
        let Some(instrument) = place.instrument else {
            sets::empty_seat(canvas, self.style, x, y);
            return;
        };
        let bounce = 1.0 + 0.25 * (place.entrance * std::f32::consts::PI).sin();
        let player = canvas.zoom(x, y, PLAYER_SIZE * place.entrance * bounce);
        musicians::draw(&player, instrument, place.pose);
        if !place.pose.awake && !place.muted {
            let float = (self.clock * 1.6 + index as f32).sin() * 4.0;
            for (dx, dy, size) in [(-36.0, -106.0 + float, 24.0), (-52.0, -126.0 - float, 17.0)] {
                player.text("z", dx + 1.5, dy + 2.0, size, INK);
                player.text("z", dx, dy, size, PAPER);
            }
        }
        if place.muted {
            let (x, y) = (-40.0, -106.0);
            player.inked_circle(x, y, 14.0, PAPER);
            draw_speaker(&player, x, y, 0.62, false, INK);
        }
    }

    fn draw_label(&self, canvas: &Canvas, index: usize) {
        let place = &self.places[index];
        let (x, y) = PLACES[index];
        let Some(instrument) = place.instrument else { return };
        let skin = musicians::color_of(instrument);
        let name = canvas.shorten(&place.name, 19.0, TAG_WIDEST - 14.0);
        let part = if place.muted { "muted" } else { instrument.title() };
        let detail = format!("{part}  {}", place.detail);
        let wide = canvas.width(&name, 19.0).max(canvas.width(&detail, 15.0)).max(86.0) + 14.0;
        let top = y + 12.0;
        canvas.soft_block(x - wide / 2.0, top, wide, 50.0, 12.0, fade(INK, 0.92));
        canvas.text(&name, x, top + 20.0, 19.0, PAPER);
        canvas.text(&detail, x, top + 37.0, 15.0, if place.muted { MIST } else { skin });
        let meter = wide - 28.0;
        let level = if place.muted { 0.0 } else { place.loudness.clamp(0.0, 1.0) };
        canvas.soft_block(x - meter / 2.0, top + 42.0, meter, 4.0, 2.0, fade(PAPER, 0.18));
        if level > 0.01 {
            canvas.soft_block(x - meter / 2.0, top + 42.0, (meter * level).max(4.0), 4.0, 2.0, skin);
        }
    }

    pub fn draw_card(&self, canvas: &Canvas, player: Player) {
        let index = index_of(player);
        let place = &self.places[index];
        let Some(instrument) = place.instrument else { return };
        let skin = musicians::color_of(instrument);
        let seated = index < SEATS;
        let (w, h) = (CARD_WIDTH, if seated { 196.0 } else { 166.0 });
        let left = (PLACES[index].0 - w / 2.0).clamp(84.0, WIDTH - 84.0 - w);
        let top = PLACES[index].1 - 152.0 - h;
        let top = if top < 44.0 { PLACES[index].1 + 74.0 } else { top };
        let middle = left + w / 2.0;
        canvas.soft_block(left + 7.0, top + 9.0, w, h, 18.0, fade(INK, 0.35));
        canvas.inked_block(left, top, w, h, 18.0, PAPER);
        canvas.soft_block(left, top, w, 56.0, 18.0, skin);
        canvas.block(left, top + 38.0, w, 18.0, skin);
        canvas.block(left, top + 56.0, w, OUTLINE, INK);
        canvas.text(&canvas.shorten(&place.name, 22.0, w - 30.0), middle, top + 29.0, 22.0, INK);
        canvas.text(&format!("{}  {}", instrument.title(), place.detail), middle, top + 48.0, 15.0, INK);
        canvas.soft_block(left + 12.0, top + 68.0, w - 24.0, 52.0, 8.0, INK);
        for level in [83.0, 97.0, 111.0] {
            canvas.block(left + 18.0, top + level, w - 36.0, 1.0, fade(PAPER, 0.12));
        }
        let bar = (w - 36.0) / HISTORY_LENGTH as f32;
        let start = left + 18.0 + (HISTORY_LENGTH - place.history.len()) as f32 * bar;
        for (column, loudness) in place.history.iter().enumerate() {
            let tall = (loudness * 42.0).max(1.5);
            canvas.block(start + column as f32 * bar, top + 115.0 - tall, bar + 0.3, tall, skin);
        }
        let quiet = mix(INK, PAPER, 0.3);
        canvas.text("the last minute", middle, top + 136.0, 13.0, quiet);
        let click = if place.muted { "Click to unmute" } else { "Click to mute" };
        canvas.text(click, middle, top + 156.0, 16.0, INK);
        if seated {
            canvas.text("Right-click for another instrument", middle, top + 178.0, 16.0, INK);
        }
    }
}

fn draw_note(canvas: &Canvas, note: &Floating) {
    let left = 1.0 - note.age / FLOAT_SECONDS;
    let alpha = left.min(0.5) * 2.0;
    let r = note.size;
    let (x, y) = (note.x, note.y);
    for (grow, color) in [(2.5, INK), (0.0, note.color)] {
        let color = fade(color, alpha);
        let stem = r * 0.38 + grow * 2.0;
        let heads: &[f32] = if note.pair { &[0.0, 2.8] } else { &[0.0] };
        for head in heads {
            let across = x + head * r;
            canvas.oval(across, y, r * 1.15 + grow, r * 0.85 + grow, color);
            canvas.limb((across + r * 0.9, y), (across + r * 0.9, y - r * 3.6), stem, color);
        }
        let flag = if note.pair { (x + r * 3.7, y - r * 3.6) } else { (x + r * 2.3, y - r * 2.2) };
        canvas.limb((x + r * 0.9, y - r * 3.6), flag, r * 0.7 + grow * 2.0, color);
    }
}
