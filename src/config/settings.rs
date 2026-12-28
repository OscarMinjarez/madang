//! settings.conf: name = value.
use super::folder;
use crate::lang::Language;
use std::{fs, io};

const FILE: &str = "settings.conf";

/// When the keyboard comes out by touching a program.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum KeyboardMode {
    /// Until a real key is pressed.
    #[default]
    Automatic,
    Always,
    Never,
}

/// Only where the letters are drawn here.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum TextSize {
    Small,
    #[default]
    Normal,
    Large,
}

/// In minutes. The last one is followed by never.
const SLEEP_TIMES: [u16; 4] = [1, 2, 5, 10];
const USUAL_SLEEP: u16 = 2;

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    /// None: that of the system.
    pub language: Option<Language>,
    pub keyboard: KeyboardMode,
    /// The notifications are only kept, without showing them.
    pub is_quiet: bool,
    pub text: TextSize,
    /// Minutes until the screen is turned off. None: never.
    pub sleep_after: Option<u16>,
    /// Quarters of a turn. None: as the console.
    pub rotation: Option<usize>,
    /// The last one chosen, for a screen that starts with another. None: it is not changed.
    pub brightness: Option<u8>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            language: None,
            keyboard: KeyboardMode::default(),
            is_quiet: false,
            text: TextSize::default(),
            sleep_after: Some(USUAL_SLEEP),
            rotation: None,
            brightness: None,
        }
    }
}

impl TextSize {
    const ALL: [(TextSize, &str); 3] =
        [(TextSize::Small, "small"), (TextSize::Normal, "normal"), (TextSize::Large, "large")];

    pub fn next(self) -> TextSize {
        match self {
            TextSize::Small => TextSize::Normal,
            TextSize::Normal => TextSize::Large,
            TextSize::Large => TextSize::Small,
        }
    }

    /// Height of a row.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn millimeters(self) -> f64 {
        match self {
            TextSize::Small => 2.6,
            TextSize::Normal => 3.3,
            TextSize::Large => 4.3,
        }
    }

    fn name(self) -> &'static str {
        TextSize::ALL.iter().find(|(size, _)| *size == self).map_or("normal", |(_, name)| name)
    }

    fn from_name(name: &str) -> TextSize {
        TextSize::ALL
            .iter()
            .find(|(_, other)| *other == name)
            .map_or_else(Default::default, |(size, _)| *size)
    }
}

impl KeyboardMode {
    const ALL: [(KeyboardMode, &str); 3] =
        [(KeyboardMode::Automatic, "auto"), (KeyboardMode::Always, "always"), (KeyboardMode::Never, "never")];

    pub fn next(self) -> KeyboardMode {
        match self {
            KeyboardMode::Automatic => KeyboardMode::Always,
            KeyboardMode::Always => KeyboardMode::Never,
            KeyboardMode::Never => KeyboardMode::Automatic,
        }
    }

    fn name(self) -> &'static str {
        KeyboardMode::ALL.iter().find(|(mode, _)| *mode == self).map_or("auto", |(_, name)| name)
    }

    fn from_name(name: &str) -> KeyboardMode {
        KeyboardMode::ALL
            .iter()
            .find(|(_, other)| *other == name)
            .map_or_else(Default::default, |(mode, _)| *mode)
    }
}

impl Settings {
    pub fn next_sleep(&self) -> Option<u16> {
        match self.sleep_after {
            None => SLEEP_TIMES.first().copied(),
            Some(minutes) => SLEEP_TIMES.into_iter().find(|&time| time > minutes),
        }
    }

    pub fn load() -> Settings {
        let text = folder().and_then(|folder| fs::read_to_string(folder.join(FILE)).ok());
        Settings::parse(&text.unwrap_or_default())
    }

    pub fn save(&self) -> io::Result<()> {
        let folder = folder().ok_or(io::ErrorKind::NotFound)?;
        fs::create_dir_all(&folder)?;
        fs::write(folder.join(FILE), self.to_text())
    }

    fn parse(text: &str) -> Settings {
        let mut settings = Settings::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let value = value.trim();
            match name.trim() {
                "language" => settings.language = Language::from_code(value),
                "keyboard" => settings.keyboard = KeyboardMode::from_name(value),
                "quiet" => settings.is_quiet = value == "yes",
                "text" => settings.text = TextSize::from_name(value),
                "sleep" if value == "never" => settings.sleep_after = None,
                "sleep" => {
                    let minutes = value.parse().ok().filter(|&minutes| minutes > 0);
                    settings.sleep_after = minutes.or(Some(USUAL_SLEEP));
                }
                "brightness" => {
                    settings.brightness = value.parse().ok().filter(|percent| (1..=100).contains(percent));
                }
                "rotation" => settings.rotation = value.parse().ok().filter(|&turns| turns < 4),
                _ => {}
            }
        }
        settings
    }

    fn to_text(&self) -> String {
        format!(
            "language = {}\nkeyboard = {}\nquiet = {}\ntext = {}\nsleep = {}\nrotation = {}\nbrightness = {}\n",
            self.language.map_or("auto", Language::code),
            self.keyboard.name(),
            if self.is_quiet { "yes" } else { "no" },
            self.text.name(),
            self.sleep_after.map_or("never".into(), |minutes| minutes.to_string()),
            self.rotation.map_or("auto".into(), |turns| turns.to_string()),
            self.brightness.map_or("auto".into(), |percent| percent.to_string()),
        )
    }
}

#[test]
fn what_is_saved_is_read() {
    let settings = Settings {
        language: Some(Language::Korean),
        keyboard: KeyboardMode::Never,
        is_quiet: true,
        text: TextSize::Large,
        sleep_after: None,
        rotation: Some(3),
        brightness: Some(40),
    };
    assert_eq!(Settings::parse(&settings.to_text()), settings);
    assert_eq!(Settings::parse("nonsense\nlanguage = xx\nkeyboard=?"), Settings::default());
}
