use std::fs::File;
use std::io::{self, BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;

const BLOCK: usize = 4_096;
const HEADER_BYTES: u32 = 44;
const BYTES_PER_FRAME: u32 = 4;
const LONGEST_SECONDS: u32 = 3 * 60 * 60;
const MOST_FRAMES: u32 = (u32::MAX - HEADER_BYTES) / BYTES_PER_FRAME - BLOCK as u32;

pub struct Tape {
    sender: Sender<Vec<f32>>,
    block: Vec<f32>,
}

impl Tape {
    pub fn add(&mut self, left: f32, right: f32) {
        self.block.push(left);
        self.block.push(right);
        if self.block.len() == BLOCK {
            self.flush();
        }
    }

    fn flush(&mut self) {
        let full = std::mem::replace(&mut self.block, Vec::with_capacity(BLOCK));
        _ = self.sender.send(full);
    }
}

impl Drop for Tape {
    fn drop(&mut self) {
        self.flush();
    }
}

pub struct Recording {
    pub path: PathBuf,
    writer: JoinHandle<io::Result<()>>,
}

impl Recording {
    pub fn start(folder: &Path, rate: u32) -> io::Result<(Recording, Tape)> {
        std::fs::create_dir_all(folder)?;
        let (path, file) = new_file(folder)?;
        let (sender, blocks) = channel();
        let writer = std::thread::spawn(move || write_sound(file, rate, blocks));
        let tape = Tape { sender, block: Vec::with_capacity(BLOCK) };
        Ok((Recording { path, writer }, tape))
    }

    pub fn has_stopped(&self) -> bool {
        self.writer.is_finished()
    }

    pub fn finish(self) -> io::Result<PathBuf> {
        self.writer.join().map_err(|_| io::Error::other("the recording stopped early"))??;
        Ok(self.path)
    }
}

fn new_file(folder: &Path) -> io::Result<(PathBuf, File)> {
    let mut number = 1;
    loop {
        let path = folder.join(format!("PC Orchestra {number}.wav"));
        match File::create_new(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    }
}

fn header(rate: u32, frames: u32) -> Vec<u8> {
    let data = frames * BYTES_PER_FRAME;
    let mut bytes = Vec::with_capacity(HEADER_BYTES as usize);
    bytes.extend(b"RIFF");
    bytes.extend((HEADER_BYTES - 8 + data).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(rate.to_le_bytes());
    bytes.extend((rate * BYTES_PER_FRAME).to_le_bytes());
    bytes.extend((BYTES_PER_FRAME as u16).to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data.to_le_bytes());
    bytes
}

fn write_sound(file: File, rate: u32, blocks: Receiver<Vec<f32>>) -> io::Result<()> {
    let mut file = BufWriter::new(file);
    file.write_all(&header(rate, 0))?;
    let mut frames = 0;
    let mut frames_in_header = 0;
    for block in blocks {
        for sample in &block {
            file.write_all(&((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes())?;
        }
        frames += block.len() as u32 / 2;
        if frames - frames_in_header > rate * 2 {
            rewrite_header(&mut file, rate, frames)?;
            frames_in_header = frames;
        }
        if frames > (rate * LONGEST_SECONDS).min(MOST_FRAMES) {
            break;
        }
    }
    rewrite_header(&mut file, rate, frames)?;
    file.flush()
}

fn rewrite_header(file: &mut BufWriter<File>, rate: u32, frames: u32) -> io::Result<()> {
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&header(rate, frames))?;
    file.seek(SeekFrom::End(0))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_recording_fits_its_header() {
        let most = MOST_FRAMES + BLOCK as u32;
        assert!(most.checked_mul(BYTES_PER_FRAME).and_then(|bytes| bytes.checked_add(HEADER_BYTES)).is_some());
    }

    #[test]
    fn a_recording_is_a_valid_wav_file() {
        let folder = std::env::temp_dir().join(format!("pc-orchestra-tape-{}", std::process::id()));
        let (first, mut tape) = Recording::start(&folder, 48_000).unwrap();
        for _ in 0..100_000 {
            tape.add(0.5, -0.5);
        }
        drop(tape);
        let path = first.finish().unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes.len(), 44 + 400_000);
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 400_000);
        assert_eq!(i16::from_le_bytes([bytes[44], bytes[45]]), 16_383);

        let (second, tape) = Recording::start(&folder, 48_000).unwrap();
        drop(tape);
        assert_ne!(second.finish().unwrap(), path);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
