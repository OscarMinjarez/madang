//! What goes from 0 to 100: the light and the volume.
use super::Shell;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    Brightness,
    Volume,
}

/// With each press of an arrow, or of a button.
const STEP: i16 = 5;

impl Shell {
    /// None if it cannot be changed here.
    pub fn level(&self, level: Level) -> Option<u8> {
        match level {
            Level::Brightness => self.status.brightness,
            Level::Volume => self.status.volume,
        }
    }

    pub fn step_level(&mut self, level: Level, steps: i16) {
        if let Some(percent) = self.level(level) {
            self.set_level(level, (i16::from(percent) + steps * STEP).clamp(0, 100) as u8);
            self.keep_level(level);
        }
    }

    pub fn set_level(&mut self, level: Level, percent: u8) {
        if self.level(level).is_none() {
            return;
        }
        match level {
            Level::Brightness => self.status.brightness = Some(self.device.set_brightness(percent)),
            Level::Volume => {
                self.status.volume = Some(percent);
                self.device.set_volume(percent);
            }
        }
    }

    /// A monitor remembers its light by itself, but not the screen of a device. The system remembers the volume.
    pub(super) fn keep_level(&mut self, level: Level) {
        let is_ours = level == Level::Brightness && self.has_own_screen;
        if is_ours && self.settings.brightness != self.status.brightness {
            self.settings.brightness = self.status.brightness;
            self.save_settings();
        }
    }
}
