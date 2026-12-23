#![cfg_attr(windows, windows_subsystem = "windows")]

use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;
use pc_orchestra::band::Band;
use pc_orchestra::meter;
use pc_orchestra::speaker::{SharedBand, Speaker};
use pc_orchestra::stage::{Snapshot, Stage};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const SECONDS_BETWEEN_TRIES: f64 = 1.0;
const FIRST_GUESS_AT_RATE: f32 = 48_000.0;
const FONT: &[u8] = include_bytes!("../assets/font.ttf");

fn window() -> Conf {
    Conf {
        window_title: "PC Orchestra".to_string(),
        window_width: 1200,
        window_height: 750,
        high_dpi: true,
        sample_count: 4,
        icon: Some(Icon {
            small: *include_bytes!("../assets/icon16.rgba"),
            medium: *include_bytes!("../assets/icon32.rgba"),
            big: *include_bytes!("../assets/icon64.rgba"),
        }),
        ..Default::default()
    }
}

fn lock(band: &SharedBand) -> MutexGuard<'_, Band> {
    band.lock().unwrap_or_else(PoisonError::into_inner)
}

#[macroquad::main(window)]
async fn main() {
    let font = load_ttf_font_from_bytes(FONT).expect("the built-in font loads");
    let band: SharedBand = Arc::new(Mutex::new(Band::new(FIRST_GUESS_AT_RATE)));
    meter::listen(band.clone());
    let mut stage = Stage::new(font);
    let mut speaker = None;
    let mut last_try = f64::NEG_INFINITY;
    loop {
        if speaker.as_ref().is_some_and(Speaker::is_lost) {
            speaker = None;
        }
        if speaker.is_none() && get_time() - last_try > SECONDS_BETWEEN_TRIES {
            last_try = get_time();
            speaker = Speaker::open(band.clone()).ok();
        }
        if is_key_pressed(KeyCode::Space) {
            let mut band = lock(&band);
            band.hushed = !band.hushed;
        }
        let snapshot = Snapshot::of(&mut lock(&band));
        stage.update(snapshot, get_frame_time().min(0.1));
        let message =
            speaker.is_none().then_some("No speakers or headphones found. Plug some in and the band will start");
        stage.draw(message);
        next_frame().await;
    }
}
