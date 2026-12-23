use crate::instruments::{Instrument, PLAYERS};
use crate::styles::STYLES;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub volume: f32,
    pub style: usize,
    pub muted: BTreeSet<String>,
    pub instruments: BTreeMap<String, Instrument>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { volume: 0.8, style: 0, muted: BTreeSet::new(), instruments: BTreeMap::new() }
    }
}

impl Settings {
    pub fn read(text: &str) -> Self {
        let mut settings = Settings::default();
        for line in text.lines() {
            let Some((what, value)) = line.split_once(' ') else { continue };
            match what {
                "volume" => {
                    if let Some(volume) = value.parse::<f32>().ok().filter(|volume| volume.is_finite()) {
                        settings.volume = volume.clamp(0.0, 1.0);
                    }
                }
                "style" => settings.style = STYLES.iter().position(|style| style.name == value).unwrap_or(0),
                "muted" => {
                    settings.muted.insert(value.to_string());
                }
                "instrument" => {
                    let Some((title, app)) = value.split_once(' ') else { continue };
                    if let Some(instrument) = PLAYERS.into_iter().find(|player| player.title() == title) {
                        settings.instruments.insert(app.to_string(), instrument);
                    }
                }
                _ => {}
            }
        }
        settings
    }

    pub fn write(&self) -> String {
        let mut text = format!("volume {:.2}\nstyle {}\n", self.volume, STYLES[self.style].name);
        for name in &self.muted {
            text += &format!("muted {name}\n");
        }
        for (name, instrument) in &self.instruments {
            text += &format!("instrument {} {name}\n", instrument.title());
        }
        text
    }
}

pub struct SettingsFile {
    path: Option<PathBuf>,
    saved: Settings,
}

impl SettingsFile {
    pub fn open(path: Option<PathBuf>) -> Self {
        let text = path.as_ref().and_then(|path| std::fs::read_to_string(path).ok()).unwrap_or_default();
        SettingsFile { path, saved: Settings::read(&text) }
    }

    pub fn settings(&self) -> Settings {
        self.saved.clone()
    }

    pub fn save(&mut self, settings: &Settings) {
        if *settings == self.saved {
            return;
        }
        self.saved = settings.clone();
        let Some(path) = &self.path else { return };
        if let Some(folder) = path.parent() {
            _ = std::fs::create_dir_all(folder);
        }
        let draft = path.with_extension("new");
        if std::fs::write(&draft, settings.write()).is_ok() {
            _ = std::fs::rename(draft, path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip() {
        let mut settings = Settings { volume: 0.35, style: 2, ..Default::default() };
        settings.muted.insert("Google Chrome".to_string());
        settings.instruments.insert("Visual Studio Code".to_string(), Instrument::Trumpet);
        assert_eq!(Settings::read(&settings.write()), settings);
    }

    #[test]
    fn nonsense_is_ignored() {
        let text =
            "volume loud\nvolume NaN\nstyle Polka\ninstrument kazoo Steam\ninstrument\n\nmuted Steam\nhello there";
        let settings = Settings::read(text);
        assert_eq!(settings.volume, 0.8);
        assert_eq!(settings.style, 0);
        assert!(settings.instruments.is_empty());
        assert!(settings.muted.contains("Steam"));
    }

    #[test]
    fn a_file_is_written_and_read_back() {
        let folder = std::env::temp_dir().join(format!("pc-orchestra-test-{}", std::process::id()));
        let path = folder.join("settings.txt");
        let mut file = SettingsFile::open(Some(path.clone()));
        let settings = Settings { volume: 0.25, ..Default::default() };
        file.save(&settings);
        assert_eq!(SettingsFile::open(Some(path)).settings(), settings);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
