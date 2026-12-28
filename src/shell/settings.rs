//! What can be chosen, and what happens then.
use super::Shell;
use crate::catalog;
use crate::config::KeyboardMode;
use crate::lang::{self, fill, Language};
use crate::pictures::Gallery;

/// The rows of the settings that can be touched, in order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Setting {
    Brightness,
    Keyboard,
    Quiet,
    Language,
    TextSize,
    /// When the screen goes off.
    Sleep,
}

/// With each press of an arrow.
const BRIGHTNESS_STEP: i16 = 5;

/// In a terminal, the last ones are of whoever draws it.
const ROWS: [Setting; 6] = [
    Setting::Brightness,
    Setting::Keyboard,
    Setting::Quiet,
    Setting::Language,
    Setting::TextSize,
    Setting::Sleep,
];
const TERMINAL_ROWS: usize = 4;

impl Shell {
    pub fn setting_rows(&self) -> &'static [Setting] {
        &ROWS[..if self.has_own_screen { ROWS.len() } else { TERMINAL_ROWS }]
    }

    /// The next value of those that have a few.
    pub fn change(&mut self, setting: Setting) {
        match setting {
            Setting::Brightness => return,
            Setting::Keyboard => {
                self.settings.keyboard = self.settings.keyboard.next();
                self.has_real_keys = false;
                if self.settings.keyboard == KeyboardMode::Never {
                    self.keyboard.close();
                }
            }
            Setting::TextSize => self.settings.text = self.settings.text.next(),
            Setting::Sleep => self.settings.sleep_after = self.settings.next_sleep(),
            Setting::Quiet => self.settings.is_quiet = !self.settings.is_quiet,
            Setting::Language => {
                self.settings.language = next_language(self.settings.language);
                lang::choose(self.settings.language);
                self.translate_apps();
            }
        }
        self.save_settings();
    }

    fn save_settings(&mut self) {
        if let Err(error) = self.settings.save() {
            self.say(fill("could not save", &[&error]));
        }
    }

    /// A monitor remembers it by itself, but not the screen of a device.
    pub(super) fn keep_brightness(&mut self) {
        if self.has_own_screen && self.settings.brightness != self.status.brightness {
            self.settings.brightness = self.status.brightness;
            self.save_settings();
        }
    }

    /// The light and the letters are ours from now on.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(super) fn take_screen(&mut self, gallery: Gallery) {
        self.gallery = Some(gallery);
        self.has_own_screen = true;
        if let Some(percent) = self.settings.brightness {
            self.device.set_brightness(percent);
        }
    }

    pub fn step_brightness(&mut self, step: i16) {
        if let Some(percent) = self.status.brightness {
            let wanted = i16::from(percent) + step * BRIGHTNESS_STEP;
            self.set_brightness(wanted.clamp(1, 100) as u8);
            self.keep_brightness();
        }
    }

    pub fn set_brightness(&mut self, percent: u8) {
        if self.status.brightness.is_some() {
            self.status.brightness = Some(self.device.set_brightness(percent));
        }
    }

    /// Some have a name in each language. Those that are open keep being the same.
    fn translate_apps(&mut self) {
        let apps = catalog::installed();
        for program in &mut self.programs {
            let is_same = |app: &&catalog::App| app.is_same(&program.app);
            if let Some(app) = apps.iter().find(is_same) {
                program.app = app.clone();
            }
        }
        self.apps = apps;
    }
}

/// That of the system, and then each one.
fn next_language(current: Option<Language>) -> Option<Language> {
    match current {
        None => Language::ALL.first().copied(),
        Some(current) => {
            let position = Language::ALL.iter().position(|&language| language == current)?;
            Language::ALL.get(position + 1).copied()
        }
    }
}

#[test]
fn all_the_languages() {
    let mut language = None;
    let mut seen = vec![];
    for _ in 0..4 {
        language = next_language(language);
        seen.push(language.map_or("system", Language::code));
    }
    assert_eq!(seen, ["en", "es", "ko", "system"]);
}
