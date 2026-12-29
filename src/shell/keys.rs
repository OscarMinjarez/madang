//! What each key does, real or on the screen.
use super::{Level, Setting, Shell, View};
use crate::config::KeyboardMode;
use crate::keyboard::Key;
use crate::ui::Target;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl Shell {
    pub(super) fn press_key(&mut self, key: &KeyEvent) {
        self.has_real_keys = true;
        if self.settings.keyboard == KeyboardMode::Automatic {
            self.keyboard.close();
        }
        if let Some(target) = shortcut(key) {
            self.activate(target);
        } else if self.is_panel_open {
            self.press_in_panel(key.code);
        } else if self.view() == View::Password {
            self.press_in_password(key.code);
        } else if let Some(program) = self.current_mut() {
            program.press(key);
        } else {
            self.press_in_cards(key.code);
        }
    }

    pub(super) fn touch_key(&mut self, key: Key) {
        if let Some(event) = self.keyboard.touch(key) {
            if self.view() == View::Password {
                self.press_in_password(event.code);
            } else if let Some(program) = self.current_mut() {
                program.press(&event);
            }
        }
    }

    fn press_in_panel(&mut self, code: KeyCode) {
        match code {
            KeyCode::Left => self.step_level(Level::Brightness, -1),
            KeyCode::Right => self.step_level(Level::Brightness, 1),
            KeyCode::Delete => self.activate(Target::ClearNotifications),
            KeyCode::Esc => self.activate(Target::Outside),
            _ => {}
        }
    }

    fn press_in_cards(&mut self, code: KeyCode) {
        let columns = self.cards().columns as isize;
        match (code, self.selected_level()) {
            (KeyCode::Left, Some(level)) => self.step_level(level, -1),
            (KeyCode::Right, Some(level)) => self.step_level(level, 1),
            (code, _) => self.press_card_key(code, columns),
        }
    }

    fn press_card_key(&mut self, code: KeyCode, columns: isize) {
        match code {
            KeyCode::Left => self.select(-1),
            KeyCode::Right => self.select(1),
            KeyCode::Up => self.select(-columns),
            KeyCode::Down => self.select(columns),
            KeyCode::Enter => self.activate_selected(),
            KeyCode::Esc => self.activate(Target::Back),
            KeyCode::Char('n') if self.view() == View::Home => self.launch_another(self.selected),
            KeyCode::Delete | KeyCode::Char('x') => self.close_selected(),
            KeyCode::Char('q') => self.activate(Target::Exit),
            _ => {}
        }
    }

    fn selected_level(&self) -> Option<Level> {
        match self.selected_target()? {
            Target::Change(Setting::Level(level)) => Some(level),
            _ => None,
        }
    }

    /// Moves the choice, and shows it.
    fn select(&mut self, step: isize) {
        let wanted = self.selected.checked_add_signed(step).filter(|&i| i < self.card_count());
        if let Some(i) = wanted {
            self.selected = i;
            self.scroll.go_to(self.cards().offset_to_see(i, self.scroll.end()));
        }
    }

    fn selected_target(&self) -> Option<Target> {
        match self.view() {
            View::Home | View::Power => self.card_targets().get(self.selected).copied(),
            View::Recents => self.recent().nth(self.selected).map(|program| Target::Show(program.id)),
            View::Settings => self.setting_rows().get(self.selected).map(|&setting| Target::Change(setting)),
            View::Radio(kind) => match self.selected.checked_sub(1) {
                None => Some(Target::Switch(kind)),
                Some(i) => Some(Target::Entry(kind, self.radios.entries(kind).get(i)?.key())),
            },
            View::Program(_) | View::Password => None,
        }
    }

    fn activate_selected(&mut self) {
        if let Some(target) = self.selected_target() {
            self.activate(target);
        }
    }

    fn close_selected(&mut self) {
        match self.selected_target() {
            Some(Target::Show(id)) => self.activate(Target::Close(id)),
            Some(Target::Entry(kind, key)) => self.activate(Target::Forget(kind, key)),
            _ => {}
        }
    }
}

/// The buttons, from the keyboard: they are together, in the same order.
fn shortcut(key: &KeyEvent) -> Option<Target> {
    if key.modifiers != KeyModifiers::ALT {
        return None;
    }
    match key.code {
        KeyCode::Char('q') => Some(Target::Back),
        KeyCode::Char('w') => Some(Target::Home),
        KeyCode::Char('e') => Some(Target::Recents),
        KeyCode::Char('r') => Some(Target::Panel),
        _ => None,
    }
}
