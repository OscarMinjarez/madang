//! What can be chosen, and what happens then.
use super::{Level, Shell, View};
use crate::catalog;
use crate::config::KeyboardMode;
use crate::lang::{self, fill, Language};
use crate::pictures::Gallery;
use crate::radio::Kind;

/// The rows of the settings that can be touched, in order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Setting {
    Level(Level),
    /// It has a place of its own.
    Radio(Kind),
    Keyboard,
    Quiet,
    Language,
    TextSize,
    /// When the screen goes off.
    Sleep,
}

impl Shell {
    /// Only what this device has.
    pub fn setting_rows(&self) -> Vec<Setting> {
        let mut rows = vec![Setting::Level(Level::Brightness)];
        rows.extend(self.status.volume.map(|_| Setting::Level(Level::Volume)));
        rows.extend(self.radio_rows());
        rows.extend([Setting::Keyboard, Setting::Quiet, Setting::Language]);
        // in a terminal, these are of whoever draws it
        if self.has_own_screen {
            rows.extend([Setting::TextSize, Setting::Sleep]);
        }
        rows
    }

    pub fn radio_rows(&self) -> impl Iterator<Item = Setting> + '_ {
        Kind::ALL.into_iter().filter(|&kind| self.radios.state(kind).is_some()).map(Setting::Radio)
    }

    /// The next value of those that have a few.
    pub fn change(&mut self, setting: Setting) {
        match setting {
            Setting::Level(_) => return,
            Setting::Radio(kind) => return self.go(View::Radio(kind)),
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

    pub(super) fn save_settings(&mut self) {
        if let Err(error) = self.settings.save() {
            self.say(fill("could not save", &[&error]));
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
