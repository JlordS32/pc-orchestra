use macroquad::prelude::*;
use pc_orchestra::band::Band;
use pc_orchestra::rehearsal;
use pc_orchestra::stage::{Snapshot, Stage};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::{Child, Command, Stdio};

const RATE: usize = 48_000;
const FRAMES_PER_SECOND: usize = 30;
const WIDTH: i32 = 1200;
const HEIGHT: i32 = 750;
const USAGE: &str = "usage: film <video.mp4 or picture.png> <from second> <to second>";

fn window() -> Conf {
    Conf {
        window_title: "PC Orchestra film".to_string(),
        window_width: WIDTH,
        window_height: HEIGHT,
        ..Default::default()
    }
}

struct Film {
    output: String,
    sound: BufWriter<File>,
    encoder: Child,
}

impl Film {
    fn start(output: String) -> Self {
        let encoder = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba"])
            .args(["-s", &format!("{WIDTH}x{HEIGHT}"), "-r", &FRAMES_PER_SECOND.to_string(), "-i", "-"])
            .args(["-vf", "vflip", "-c:v", "libx264", "-preset", "veryfast", "-crf", "18", "-pix_fmt", "yuv420p"])
            .arg(format!("{output}.silent.mp4"))
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg starts");
        let sound = BufWriter::new(File::create(format!("{output}.f32")).expect("the sound file opens"));
        Film { output, sound, encoder }
    }

    fn add(&mut self, picture: &[u8], sound: &[f32]) {
        self.encoder.stdin.as_mut().expect("ffmpeg listens").write_all(picture).expect("the frame is written");
        for sample in sound {
            self.sound.write_all(&sample.to_le_bytes()).expect("the sound is written");
        }
    }

    fn finish(mut self) {
        drop(self.encoder.stdin.take());
        self.encoder.wait().expect("ffmpeg finishes");
        self.sound.flush().expect("the sound is written");
        let (silent, sound) = (format!("{}.silent.mp4", self.output), format!("{}.f32", self.output));
        let joined = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-i", &silent])
            .args(["-f", "f32le", "-ar", &RATE.to_string(), "-ac", "2", "-i", &sound])
            .args(["-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", &self.output])
            .status()
            .expect("ffmpeg starts");
        assert!(joined.success(), "the film could not be joined");
        std::fs::remove_file(silent).expect("the spare film is removed");
        std::fs::remove_file(sound).expect("the spare sound is removed");
    }
}

#[macroquad::main(window)]
async fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [output, from, to] = arguments.as_slice() else { panic!("{USAGE}") };
    let frame_of = |text: &String| (text.parse::<f64>().expect(USAGE) * FRAMES_PER_SECOND as f64) as usize;
    let (from, to) = (frame_of(from), frame_of(to));
    let picture_only = output.ends_with(".png");
    let mut film = (!picture_only).then(|| Film::start(output.clone()));

    let mut band = Band::new(RATE as f32);
    let mut stage = Stage::new(load_ttf_font_from_bytes(include_bytes!("../assets/font.ttf")).expect("the font loads"));
    let settings = RenderTargetParams { sample_count: 4, depth: false };
    let target = render_target_ex(WIDTH as u32, HEIGHT as u32, settings);
    let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32));
    camera.render_target = Some(target.clone());

    for frame in 0..=to {
        band.activity = rehearsal::activity_at(frame as f64 / FRAMES_PER_SECOND as f64);
        let sound: Vec<f32> =
            (0..RATE / FRAMES_PER_SECOND).flat_map(|_| <[f32; 2]>::from(band.next_sample())).collect();
        stage.update(Snapshot::of(&mut band), 1.0 / FRAMES_PER_SECOND as f32);
        if frame < from || (picture_only && frame < to) {
            continue;
        }
        set_camera(&camera);
        stage.draw(None);
        next_frame().await;
        let picture = target.texture.get_texture_data();
        match &mut film {
            Some(film) => film.add(&picture.bytes, &sound),
            None => picture.export_png(output),
        }
    }
    if let Some(film) = film {
        film.finish();
    }
    std::process::exit(0);
}
