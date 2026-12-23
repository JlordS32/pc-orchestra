use crate::band::{Band, Player};
use crate::paint::*;
use crate::stage::Stage;
use crate::styles::STYLES;
use crate::theme;
use macroquad::prelude::*;

const HIDE_AFTER: f32 = 2.5;
const MIDDLE: f32 = 720.0;
const LEFT: f32 = 246.0;
const RIGHT: f32 = 954.0;
const HUSH: f32 = 278.0;
const VOLUME: (f32, f32) = (318.0, 438.0);
const PREVIOUS: f32 = 492.0;
const STYLE: f32 = 592.0;
const NEXT: f32 = 692.0;
const RECORD: f32 = 756.0;
const FULL_SCREEN: f32 = 866.0;
const HELP: f32 = 918.0;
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
        let (x, y) = Canvas::along_bottom(canvas.font).back(mouse.into());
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
        let below = Canvas::along_bottom(canvas.font);
        if self.shown > 0.01 {
            self.draw_bar(&below, status);
        } else if status.hushed {
            below.soft_block(WIDTH / 2.0 - 130.0, 704.0, 260.0, 32.0, 16.0, fade(INK, 0.9));
            below.text("Hushed. Press Space to play", WIDTH / 2.0, 725.0, 17.0, PAPER);
        }
        if let Some(seconds) = status.recorded_seconds {
            draw_recording(&Canvas::top_right(canvas.font), seconds);
        }
        if self.message_left > 0.0 {
            self.draw_message(&Canvas::along_top(canvas.font));
        }
        if self.helping {
            draw_help(&Canvas::panel(canvas.font));
        }
    }

    fn draw_message(&self, canvas: &Canvas) {
        let message = canvas.shorten(&self.message, 17.0, canvas.view().w - 80.0);
        let width = canvas.width(&message, 17.0) + 44.0;
        canvas.inked_block(600.0 - width / 2.0, 12.0, width, 36.0, 18.0, INK);
        canvas.text(&message, 600.0, 36.0, 17.0, PAPER);
    }

    fn draw_bar(&self, canvas: &Canvas, status: &Status) {
        let accent = theme::of(status.style).accent;
        let bar = canvas.zoom(0.0, (1.0 - self.shown) * 70.0, 1.0);
        bar.soft_block(LEFT, MIDDLE - 19.0, RIGHT - LEFT, 50.0, 25.0, fade(INK, 0.3));
        bar.inked_block(LEFT, MIDDLE - 25.0, RIGHT - LEFT, 50.0, 25.0, INK);
        bar.circle(HUSH, MIDDLE, 20.0, accent);
        draw_speaker(&bar, HUSH, MIDDLE, 0.85, !status.hushed, INK);
        let level = VOLUME.0 + (VOLUME.1 - VOLUME.0) * status.volume;
        bar.soft_block(VOLUME.0, MIDDLE - 3.0, VOLUME.1 - VOLUME.0, 6.0, 3.0, fade(PAPER, 0.2));
        bar.soft_block(VOLUME.0, MIDDLE - 3.0, (level - VOLUME.0).max(6.0), 6.0, 3.0, accent);
        bar.circle(level, MIDDLE, 9.0, PAPER);
        for divider in [462.0, 722.0] {
            bar.block(divider, MIDDLE - 14.0, 2.0, 28.0, fade(PAPER, 0.15));
        }
        for (x, side) in [(PREVIOUS, -1.0), (NEXT, 1.0)] {
            let (tip, back) = ((x + 5.0 * side, MIDDLE), x - 3.0 * side);
            bar.limb((back, MIDDLE - 8.0), tip, 4.0, PAPER);
            bar.limb(tip, (back, MIDDLE + 8.0), 4.0, PAPER);
        }
        bar.text(STYLES[status.style].name, STYLE, MIDDLE + 3.0, 21.0, PAPER);
        for style in 0..STYLES.len() {
            let x = STYLE + (style as f32 - (STYLES.len() - 1) as f32 / 2.0) * 13.0;
            let (size, color) = if style == status.style { (3.8, accent) } else { (2.6, fade(PAPER, 0.35)) };
            bar.circle(x, MIDDLE + 15.0, size, color);
        }
        let recording = status.recorded_seconds.is_some();
        if recording {
            bar.soft_block(RECORD - 8.0, MIDDLE - 8.0, 16.0, 16.0, 4.0, CORAL);
        } else {
            bar.circle(RECORD, MIDDLE, 9.0, CORAL);
        }
        bar.text_from(if recording { "Stop" } else { "Record" }, RECORD + 17.0, MIDDLE + 6.0, 17.0, PAPER);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = (FULL_SCREEN + 10.0 * x, MIDDLE + 9.0 * y);
            bar.limb(corner, (corner.0 - 6.0 * x, corner.1), 3.0, PAPER);
            bar.limb(corner, (corner.0, corner.1 - 5.0 * y), 3.0, PAPER);
        }
        bar.circle(HELP, MIDDLE, 14.0, fade(PAPER, 0.18));
        bar.text("?", HELP, MIDDLE + 7.0, 20.0, PAPER);
    }
}

fn draw_recording(canvas: &Canvas, seconds: f32) {
    let time = format!("{}:{:02}", seconds as u32 / 60, seconds as u32 % 60);
    canvas.inked_block(1090.0, 14.0, 96.0, 32.0, 16.0, INK);
    canvas.circle(1110.0, 30.0, 7.0, CORAL);
    canvas.text(&time, 1150.0, 36.0, 17.0, PAPER);
}

fn draw_help(canvas: &Canvas) {
    let view = canvas.view();
    canvas.block(view.x, view.y, view.w, view.h, fade(INK, 0.65));
    canvas.soft_block(286.0, 100.0, 640.0, 570.0, 28.0, fade(INK, 0.4));
    canvas.inked_block(280.0, 88.0, 640.0, 570.0, 28.0, PAPER);
    canvas.text("Your PC is playing", 600.0, 142.0, 34.0, INK);
    let players = [
        (CORAL, "Drums", "how busy the processor is"),
        (color(0x5B8DFF), "Bass", "how much the disk reads and writes"),
        (MINT, "Voice", "how full the memory is"),
        (SUN, "Everyone else", "an app using the internet"),
    ];
    for (row, (colour, who, what)) in players.iter().enumerate() {
        let y = 186.0 + row as f32 * 34.0;
        canvas.inked_circle(346.0, y - 6.0, 9.0, *colour);
        canvas.text_from(who, 370.0, y, 19.0, INK);
        canvas.text_from(what, 540.0, y, 19.0, mix(INK, PAPER, 0.25));
    }
    canvas.text("Faster and fuller means busier.", 600.0, 334.0, 17.0, mix(INK, PAPER, 0.35));
    canvas.block(330.0, 350.0, 540.0, 2.0, fade(INK, 0.15));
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
        let y = 386.0 + row as f32 * 34.0;
        let wide = canvas.width(key, 16.0) + 22.0;
        canvas.soft_block(520.0 - wide, y - 19.0, wide, 29.0, 8.0, fade(INK, 0.3));
        canvas.soft_block(520.0 - wide, y - 19.0, wide, 26.0, 8.0, INK);
        canvas.text(key, 520.0 - wide / 2.0, y - 1.0, 16.0, PAPER);
        canvas.text_from(what, 540.0, y, 19.0, INK);
    }
    canvas.text("Click anywhere to close", 600.0, 638.0, 15.0, mix(INK, PAPER, 0.4));
}
