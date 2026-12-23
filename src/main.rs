#![cfg_attr(windows, windows_subsystem = "windows")]

use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;
use pc_orchestra::band::Band;
use pc_orchestra::controls::{Action, Controls, Status};
use pc_orchestra::paint::Canvas;
use pc_orchestra::recorder::Recording;
use pc_orchestra::settings::SettingsFile;
use pc_orchestra::speaker::{SharedBand, Speaker};
use pc_orchestra::stage::{Snapshot, Stage};
use pc_orchestra::{meter, platform};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const SECONDS_BETWEEN_TRIES: f64 = 1.0;
const SECONDS_BETWEEN_SAVES: f64 = 1.0;
const FIRST_GUESS_AT_RATE: f32 = 48_000.0;
const QUICKEST_FRAME: Duration = Duration::from_millis(6);
const MINIMISED_FRAME: Duration = Duration::from_millis(100);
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

fn report_crashes() {
    let main = std::thread::current().id();
    std::panic::set_hook(Box::new(move |crash| {
        let log = platform::crash_path();
        if let Some(log) = &log {
            _ = std::fs::create_dir_all(log.parent().unwrap_or(log));
            _ = std::fs::write(log, format!("PC Orchestra {}\n{crash}\n", env!("CARGO_PKG_VERSION")));
        }
        if std::thread::current().id() == main {
            let place = log.map_or(String::new(), |log| format!("\n\nThe details are in {}", log.display()));
            platform::show_crash(&format!("PC Orchestra crashed, sorry.{place}"));
        }
    }));
}

struct Studio {
    recording: Option<(Recording, Instant)>,
}

impl Studio {
    fn seconds(&self) -> Option<f32> {
        self.recording.as_ref().map(|(_, start)| start.elapsed().as_secs_f32())
    }

    fn start(&mut self, band: &SharedBand) -> Option<String> {
        let Some(folder) = platform::music_folder() else {
            return Some("Couldn't find your Music folder".to_string());
        };
        let mut band = lock(band);
        match Recording::start(&folder, band.rate() as u32) {
            Ok((recording, tape)) => {
                band.tape = Some(tape);
                self.recording = Some((recording, Instant::now()));
                None
            }
            Err(error) => Some(format!("Couldn't record: {error}")),
        }
    }

    fn stop(&mut self, band: &SharedBand) -> Option<String> {
        let (recording, _) = self.recording.take()?;
        lock(band).tape = None;
        Some(match recording.finish() {
            Ok(path) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                format!("Saved {name} in your Music folder")
            }
            Err(error) => format!("The recording failed: {error}"),
        })
    }
}

fn play_without_sound(band: &SharedBand, seconds: f32) {
    let mut band = lock(band);
    for _ in 0..(band.rate() * seconds) as usize {
        band.next_sample();
    }
}

#[macroquad::main(window)]
async fn main() {
    report_crashes();
    platform::prepare_window();
    let font = load_ttf_font_from_bytes(FONT).expect("the built-in font loads");
    let mut file = SettingsFile::open(platform::settings_path());
    let band: SharedBand = Arc::new(Mutex::new(Band::new(FIRST_GUESS_AT_RATE, file.settings())));
    meter::listen(band.clone());
    let mut stage = Stage::new();
    let mut controls = Controls::default();
    let mut studio = Studio { recording: None };
    let mut speaker = None;
    let mut last_try = f64::NEG_INFINITY;
    let mut last_save = 0.0;
    let mut full_screen = false;
    prevent_quit();
    loop {
        let frame = Instant::now();
        let seconds = get_frame_time().min(0.1);
        if speaker.as_ref().is_some_and(Speaker::is_lost) {
            speaker = None;
        }
        if speaker.is_none() {
            play_without_sound(&band, seconds);
            if get_time() - last_try > SECONDS_BETWEEN_TRIES {
                let first = last_try == f64::NEG_INFINITY;
                last_try = get_time();
                speaker = Speaker::open(band.clone()).ok();
                if first && speaker.is_none() {
                    controls.say("Can't reach your speakers. I'll keep trying".to_string());
                }
            }
        }
        if studio.recording.as_ref().is_some_and(|(recording, _)| recording.has_stopped()) {
            controls.say(studio.stop(&band).unwrap_or_default());
        }

        let canvas = Canvas::fit(&font);
        let status = Status::of(&lock(&band), studio.seconds());
        for action in controls.read(&canvas, &stage, &status, seconds) {
            match action {
                Action::ToggleHush => {
                    let mut band = lock(&band);
                    band.hushed = !band.hushed;
                }
                Action::SetVolume(volume) => lock(&band).settings.volume = volume,
                Action::ChangeStyle(style) => lock(&band).change_style(style),
                Action::ToggleMute(player) => lock(&band).toggle_mute(player),
                Action::NextInstrument(player) => lock(&band).next_instrument(player),
                Action::ToggleRecording => {
                    let news = if studio.recording.is_some() { studio.stop(&band) } else { studio.start(&band) };
                    if let Some(news) = news {
                        controls.say(news);
                    }
                }
                Action::ToggleFullScreen => {
                    full_screen = !full_screen;
                    set_fullscreen(full_screen);
                }
                Action::LeaveFullScreen if full_screen => {
                    full_screen = false;
                    set_fullscreen(false);
                }
                Action::LeaveFullScreen => {}
            }
        }

        let snapshot = Snapshot::of(&mut lock(&band));
        stage.update(snapshot, seconds);
        let quitting = is_quit_requested();
        if quitting || get_time() - last_save > SECONDS_BETWEEN_SAVES {
            last_save = get_time();
            let settings = lock(&band).settings.clone();
            file.save(&settings);
        }
        if quitting {
            studio.stop(&band);
            break;
        }

        let minimised = platform::is_minimised();
        if !minimised {
            stage.draw(&canvas);
            let status = Status::of(&lock(&band), studio.seconds());
            controls.draw(&canvas, &stage, &status);
        }
        next_frame().await;
        let shortest = if minimised { MINIMISED_FRAME } else { QUICKEST_FRAME };
        std::thread::sleep(shortest.saturating_sub(frame.elapsed()));
    }
}
