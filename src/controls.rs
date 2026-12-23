use crate::band::{Band, Player};
use crate::paint::*;
use crate::stage::Stage;
use crate::styles::STYLES;
use macroquad::prelude::*;

const HIDE_AFTER: f32 = 2.5;
const MIDDLE: f32 = 720.0;
const LEFT: f32 = 262.0;
const RIGHT: f32 = 938.0;
const HUSH: f32 = 294.0;
const VOLUME: (f32, f32) = (330.0, 450.0);
const PREVIOUS: f32 = 496.0;
const STYLE: f32 = 592.0;
const NEXT: f32 = 688.0;
const RECORD: f32 = 756.0;
const FULL_SCREEN: f32 = 850.0;
const HELP: f32 = 904.0;
const VOLUME_STEP: f32 = 0.05;
const MESSAGE_SECONDS: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    ToggleHush,
    SetVolume(f32),
    ChangeStyle(usize),
    ToggleRecording,
    ToggleFullScreen,
    LeaveFullScreen,
    ToggleMute(Player),
    NextInstrument(Player),
}

#[derive(Clone, Default)]
pub struct Controls {
    pub shown: f32,
    pub under_mouse: Option<Player>,
    pub helping: bool,
    message: String,
    message_left: f32,
    still_for: f32,
    last_mouse: (f32, f32),
    dragging_volume: bool,
}

pub struct Status {
    pub volume: f32,
    pub style: usize,
    pub hushed: bool,
    pub recorded_seconds: Option<f32>,
}

impl Status {
    pub fn of(band: &Band, recorded_seconds: Option<f32>) -> Self {
        Status { volume: band.settings.volume, style: band.settings.style, hushed: band.hushed, recorded_seconds }
    }
}

fn volume_at(x: f32) -> f32 {
    ((x - VOLUME.0) / (VOLUME.1 - VOLUME.0)).clamp(0.0, 1.0)
}

impl Controls {
    pub fn say(&mut self, message: String) {
        self.message = message;
        self.message_left = MESSAGE_SECONDS;
    }

    pub fn read(&mut self, canvas: &Canvas, stage: &Stage, status: &Status, seconds: f32) -> Vec<Action> {
        let mut actions = Vec::new();
        self.message_left -= seconds;
        let mouse = mouse_position();
        self.still_for = if mouse != self.last_mouse { 0.0 } else { self.still_for + seconds };
        self.last_mouse = mouse;
        let (x, y) = canvas.back(mouse.into());
        let on_bar = (LEFT..RIGHT).contains(&x) && (y - MIDDLE).abs() < 24.0;
        let awake = self.still_for < HIDE_AFTER || self.dragging_volume;
        let target = if awake || on_bar { 1.0 } else { 0.0 };
        self.shown += (target - self.shown) * (seconds * 9.0).min(1.0);
        self.under_mouse =
            if awake && !on_bar && !self.helping { stage.player_under(canvas, mouse.into()) } else { None };

        if is_mouse_button_pressed(MouseButton::Left) {
            if self.helping {
                self.helping = false;
            } else if on_bar {
                actions.extend(self.press(x, status));
            } else if let Some(player) = self.under_mouse {
                actions.push(Action::ToggleMute(player));
            }
        }
        if is_mouse_button_pressed(MouseButton::Right) {
            actions.extend(self.under_mouse.map(Action::NextInstrument));
        }
        self.dragging_volume &= is_mouse_button_down(MouseButton::Left);
        if self.dragging_volume {
            actions.push(Action::SetVolume(volume_at(x)));
        }
        self.read_keys(status, &mut actions);
        actions
    }

    fn press(&mut self, x: f32, status: &Status) -> Option<Action> {
        let near = |middle: f32, reach: f32| (x - middle).abs() <= reach;
        let styles = STYLES.len();
        if near(HUSH, 22.0) {
            return Some(Action::ToggleHush);
        }
        if (VOLUME.0 - 12.0..VOLUME.1 + 12.0).contains(&x) {
            self.dragging_volume = true;
        }
        if near(PREVIOUS, 18.0) {
            return Some(Action::ChangeStyle((status.style + styles - 1) % styles));
        }
        if x > PREVIOUS && x < NEXT + 18.0 {
            return Some(Action::ChangeStyle((status.style + 1) % styles));
        }
        if near(RECORD + 18.0, 48.0) {
            return Some(Action::ToggleRecording);
        }
        if near(FULL_SCREEN, 24.0) {
            return Some(Action::ToggleFullScreen);
        }
        if near(HELP, 26.0) {
            self.helping = true;
        }
        None
    }

    fn read_keys(&mut self, status: &Status, actions: &mut Vec<Action>) {
        let styles = STYLES.len();
        for key in get_keys_pressed() {
            match key {
                KeyCode::Space => actions.push(Action::ToggleHush),
                KeyCode::Up => actions.push(Action::SetVolume((status.volume + VOLUME_STEP).min(1.0))),
                KeyCode::Down => actions.push(Action::SetVolume((status.volume - VOLUME_STEP).max(0.0))),
                KeyCode::Right => actions.push(Action::ChangeStyle((status.style + 1) % styles)),
                KeyCode::Left => actions.push(Action::ChangeStyle((status.style + styles - 1) % styles)),
                KeyCode::R => actions.push(Action::ToggleRecording),
                KeyCode::F11 | KeyCode::F => actions.push(Action::ToggleFullScreen),
                KeyCode::F1 | KeyCode::H => self.helping = !self.helping,
                KeyCode::Escape if self.helping => self.helping = false,
                KeyCode::Escape => actions.push(Action::LeaveFullScreen),
                _ => {}
            }
        }
    }

    pub fn draw(&self, canvas: &Canvas, stage: &Stage, status: &Status) {
        if let Some(player) = self.under_mouse {
            stage.draw_card(canvas, player);
        }
        if self.shown > 0.01 {
            self.draw_bar(canvas, status);
        } else if status.hushed {
            canvas.text("Hushed. Press Space to play", WIDTH / 2.0, 724.0, 17.0, SOFT);
        }
        if let Some(seconds) = status.recorded_seconds {
            let time = format!("{}:{:02}", seconds as u32 / 60, seconds as u32 % 60);
            canvas.soft_block(1020.0, 66.0, 96.0, 32.0, 16.0, INK);
            canvas.circle(1040.0, 82.0, 7.0, CURTAIN);
            canvas.text(&time, 1080.0, 88.0, 17.0, PAPER);
        }
        if self.message_left > 0.0 {
            let width = canvas.width(&self.message, 17.0) + 44.0;
            canvas.soft_block(600.0 - width / 2.0, 66.0, width, 36.0, 18.0, INK);
            canvas.text(&self.message, 600.0, 90.0, 17.0, PAPER);
        }
        if self.helping {
            draw_help(canvas);
        }
    }

    fn draw_bar(&self, canvas: &Canvas, status: &Status) {
        let bar = canvas.zoom(0.0, (1.0 - self.shown) * 70.0, 1.0);
        bar.soft_block(LEFT, MIDDLE - 24.0, RIGHT - LEFT, 48.0, 24.0, INK);
        draw_speaker(&bar, HUSH, MIDDLE, 1.0, !status.hushed);
        let level = VOLUME.0 + (VOLUME.1 - VOLUME.0) * status.volume;
        bar.soft_block(VOLUME.0, MIDDLE - 3.0, VOLUME.1 - VOLUME.0, 6.0, 3.0, RISER);
        bar.soft_block(VOLUME.0, MIDDLE - 3.0, (level - VOLUME.0).max(6.0), 6.0, 3.0, METAL);
        bar.circle(level, MIDDLE, 9.0, PAPER);
        for (x, side) in [(PREVIOUS, -1.0), (NEXT, 1.0)] {
            bar.triangle(
                (x + 7.0 * side, MIDDLE),
                (x - 5.0 * side, MIDDLE - 8.0),
                (x - 5.0 * side, MIDDLE + 8.0),
                PAPER,
            );
        }
        bar.text(STYLES[status.style].name, STYLE, MIDDLE + 7.0, 20.0, PAPER);
        let recording = status.recorded_seconds.is_some();
        if recording {
            bar.block(RECORD - 8.0, MIDDLE - 8.0, 16.0, 16.0, CURTAIN);
        } else {
            bar.circle(RECORD, MIDDLE, 9.0, CURTAIN);
        }
        bar.text(if recording { "Stop" } else { "Record" }, RECORD + 42.0, MIDDLE + 6.0, 17.0, PAPER);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = (FULL_SCREEN + 10.0 * x, MIDDLE + 8.0 * y);
            bar.line(corner, (corner.0 - 7.0 * x, corner.1), 3.0, PAPER);
            bar.line(corner, (corner.0, corner.1 - 6.0 * y), 3.0, PAPER);
        }
        bar.circle(HELP, MIDDLE, 13.0, RISER);
        bar.text("?", HELP, MIDDLE + 7.0, 20.0, PAPER);
    }
}

fn draw_help(canvas: &Canvas) {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), fade(INK, 0.6));
    canvas.soft_block(290.0, 110.0, 620.0, 520.0, 24.0, INK);
    canvas.text("Your PC is playing", 600.0, 162.0, 30.0, PAPER);
    let players = [
        ("Drums", "how busy the processor is"),
        ("Bass", "how much the disk reads and writes"),
        ("Voice", "how full the memory is"),
        ("Everyone else", "an app using the internet"),
    ];
    for (row, (who, what)) in players.iter().enumerate() {
        canvas.pair(who, what, 210.0 + row as f32 * 30.0);
    }
    canvas.text("Faster and fuller means busier.", 600.0, 340.0, 17.0, SOFT);
    let keys = [
        ("Space", "hush or play"),
        ("Up, Down", "volume"),
        ("Left, Right", "style"),
        ("R", "record to your Music folder"),
        ("F11", "full screen"),
        ("Click a player", "mute it"),
        ("Right-click an app", "change its instrument"),
    ];
    for (row, (key, what)) in keys.iter().enumerate() {
        canvas.pair(key, what, 386.0 + row as f32 * 30.0);
    }
    canvas.text("Click anywhere to close", 600.0, 610.0, 15.0, SOFT);
}
