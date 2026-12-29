//! What a finger does: touch, drag, slide, or throw a card away.
use super::{Level, Shell};
use crate::config::KeyboardMode;
use crate::ui::Target;
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Position;
use std::time::{Duration, Instant};

/// Lines for each step of the wheel.
const WHEEL: i32 = 3;
/// Rows that the panel has to be dragged to open it or close it.
const PANEL_ROWS: i32 = 2;
/// Less than this may be a finger that is not still: columns, and rows.
const SWIPE_START: i32 = 3;
const SCROLL_START: f32 = 0.6;
/// If it could also be going to a side, it is better to wait.
const SCROLL_START_ON_CARD: f32 = 1.2;
const HOLD_TO_REPEAT: Duration = Duration::from_millis(450);
const REPEAT_EVERY: Duration = Duration::from_millis(70);

/// Since the finger touches until it is lifted.
pub struct Gesture {
    /// What it touched first. None if that was a program.
    pub target: Option<Target>,
    start: Position,
    /// The same row, more exactly.
    start_row: f32,
    last_row: u16,
    /// It is no longer a touch.
    has_moved: bool,
    /// Columns that the card has been taken to a side.
    swipe: Option<i32>,
    repeats_at: Option<Instant>,
}

impl Shell {
    /// Whether it is shown as touched.
    pub fn is_pressed(&self, target: Target) -> bool {
        self.gesture.as_ref().is_some_and(|gesture| gesture.target == Some(target) && !gesture.has_moved)
    }

    /// How far from its place this is, if it is being thrown away.
    pub fn swipe_of(&self, target: Target) -> Option<i32> {
        self.gesture.as_ref().filter(|gesture| gesture.target == Some(target))?.swipe
    }

    pub(super) fn touch(&mut self, mouse: MouseEvent) {
        if !self.touch_edge(&mouse) {
            self.touch_inside(mouse);
        }
    }

    pub(super) fn touch_inside(&mut self, mouse: MouseEvent) {
        let place = Position::new(mouse.column, mouse.row);
        self.touch_program(&mouse, place);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => self.begin(place),
            MouseEventKind::Drag(MouseButton::Left) => self.follow(place),
            MouseEventKind::Up(MouseButton::Left) => self.release(place),
            MouseEventKind::Up(MouseButton::Right) => {
                if let Some(Target::Launch(i)) = self.targets.at(place) {
                    self.launch_another(i);
                }
            }
            MouseEventKind::ScrollUp => self.scroll(WHEEL),
            MouseEventKind::ScrollDown => self.scroll(-WHEEL),
            _ => {}
        }
    }

    /// Only what begins on a program that wants it.
    fn touch_program(&mut self, mouse: &MouseEvent, place: Position) {
        let area = self.layout().main;
        let is_from_elsewhere = self.gesture.as_ref().is_some_and(|gesture| gesture.target.is_some());
        if is_from_elsewhere || self.targets.at(place).is_some() || !area.contains(place) {
            return;
        }
        if let Some(program) = self.current_mut().filter(|program| program.has_mouse()) {
            program.touch(&MouseEvent { column: place.x - area.x, row: place.y - area.y, ..*mouse });
        }
    }

    fn begin(&mut self, place: Position) {
        let target = self.targets.at(place);
        match target {
            Some(Target::Back | Target::Home | Target::Recents) => self.curtains.keep_buttons(),
            Some(Target::Panel) => self.curtains.keep_top(),
            _ => self.curtains.hide_bars(),
        }
        let repeats = matches!(target, Some(Target::Key(key)) if key.repeats());
        self.gesture = Some(Gesture {
            target,
            start: place,
            start_row: self.finger_row(place.y),
            last_row: place.y,
            // the touch that stops a list is only for that
            has_moved: self.scroll.is_going() && self.layout().main.contains(place),
            swipe: None,
            repeats_at: repeats.then(|| Instant::now() + HOLD_TO_REPEAT),
        });
        self.scroll.stop();
        match target {
            Some(Target::Key(key)) => self.touch_key(key),
            Some(Target::Slider(level)) => self.slide(level, place),
            _ => {}
        }
    }

    pub(super) fn is_touched(&self) -> bool {
        self.gesture.is_some()
    }

    /// In the middle of its cell, if nobody knows it better.
    fn finger_row(&self, row: u16) -> f32 {
        self.finger.unwrap_or(f32::from(row) + 0.5)
    }

    /// Between one cell and another, a list also goes with it.
    pub(super) fn move_finger(&mut self, row: Option<f32>) {
        self.finger = row;
        let is_sliding = self.gesture.is_some() && self.scroll.is_held();
        row.filter(|_| is_sliding).into_iter().for_each(|row| self.scroll.follow(row));
    }

    fn follow(&mut self, place: Position) {
        if self.scroll.is_held() {
            return self.scroll.follow(self.finger_row(place.y));
        }
        let is_program = self.current().is_some();
        let Some(gesture) = &mut self.gesture else { return };
        let columns = i32::from(place.x) - i32::from(gesture.start.x);
        let rows = i32::from(place.y) - i32::from(gesture.start.y);
        match gesture.target {
            Some(Target::Slider(level)) => self.slide(level, place),
            Some(Target::Key(_)) => {}
            Some(Target::Panel) if !self.is_panel_open => {
                gesture.has_moved |= rows >= PANEL_ROWS;
                self.curtains.panel_pull = Some(self.pulled_panel(0.0, rows));
            }
            Some(target) if gesture.swipe.is_some() || is_swipe(target, columns, rows) => {
                gesture.has_moved = true;
                gesture.swipe = Some(columns);
            }
            _ if self.is_panel_open => {
                gesture.has_moved |= rows <= -PANEL_ROWS;
                self.curtains.panel_pull = Some(self.pulled_panel(1.0, rows));
            }
            _ if is_program => self.drag_program(place.y),
            _ => self.drag_list(place.y),
        }
    }

    /// The text under the finger follows it, by whole rows.
    fn drag_program(&mut self, row: u16) {
        let Some(gesture) = &mut self.gesture else { return };
        let rows = i32::from(row) - i32::from(gesture.last_row);
        if rows != 0 {
            gesture.has_moved = true;
            gesture.last_row = row;
            self.scroll(rows);
        }
    }

    /// From here on it does not go anywhere else until it is lifted.
    fn drag_list(&mut self, row: u16) {
        let row = self.finger_row(row);
        let Some(gesture) = &mut self.gesture else { return };
        let enough = match gesture.target {
            Some(target) if can_be_thrown(target) => SCROLL_START_ON_CARD,
            _ => SCROLL_START,
        };
        let rows = row - gesture.start_row;
        if rows.abs() >= enough {
            gesture.has_moved = true;
            // from where it began to count, so that it does not jump
            self.scroll.hold(gesture.start_row + enough.copysign(rows));
            self.scroll.follow(row);
        }
    }

    fn release(&mut self, place: Position) {
        self.scroll.let_go();
        let Some(gesture) = self.gesture.take() else { return };
        if let Some(Target::Slider(level)) = gesture.target {
            return self.keep_level(level);
        }
        if self.curtains.panel_pull.take().is_some() && gesture.has_moved {
            return self.leave_panel(i32::from(place.y) - i32::from(gesture.start.y));
        }
        let is_same = self.targets.at(place) == gesture.target;
        match (gesture.target, gesture.swipe) {
            (Some(target), Some(columns)) => self.throw(target, columns),
            (Some(target), None) if is_same && !gesture.has_moved => self.activate(target),
            (None, None) if is_same && !gesture.has_moved => self.program_touched(),
            _ => {}
        }
    }

    /// How much of it is seen, when it is taken these rows from where it was.
    fn pulled_panel(&self, before: f32, rows: i32) -> f32 {
        (before + rows as f32 / f32::from(self.panel_height())).clamp(0.0, 1.0)
    }

    /// Open or closed, by where it was being taken.
    fn leave_panel(&mut self, rows: i32) {
        if self.is_panel_open && rows <= -PANEL_ROWS || !self.is_panel_open && rows >= PANEL_ROWS {
            self.toggle_panel();
        }
    }

    /// A third of its width is enough.
    fn throw(&mut self, target: Target, columns: i32) {
        let width = self.targets.place_of(target).map_or(0, |place| i32::from(place.width));
        if columns.abs() * 3 < width {
            return;
        }
        match target {
            Target::Show(id) => self.close(id),
            Target::Notification(id) => drop(self.notifications.remove(id)),
            _ => {}
        }
    }

    /// As in a phone, touching where something can be written brings the keyboard.
    fn program_touched(&mut self) {
        let is_wanted = match self.settings.keyboard {
            KeyboardMode::Always => true,
            KeyboardMode::Never => false,
            KeyboardMode::Automatic => !self.has_real_keys,
        };
        // what has buttons of its own is not for writing, unless the person says so
        let is_always = self.settings.keyboard == KeyboardMode::Always && !self.is_full_screen();
        if is_wanted && self.current().is_some_and(|program| is_always || !program.has_mouse()) {
            self.keyboard.is_open = true;
        }
    }

    fn slide(&mut self, level: Level, place: Position) {
        let Some(slider) = self.targets.place_of(Target::Slider(level)) else { return };
        let column = place.x.clamp(slider.x, slider.right().saturating_sub(1)) - slider.x + 1;
        self.set_level(level, (u32::from(column) * 100 / u32::from(slider.width)) as u8);
    }

    /// Up is positive.
    fn scroll(&mut self, rows: i32) {
        if self.is_panel_open {
            return;
        }
        if let Some(program) = self.current_mut() {
            // the others have already been told
            if !program.has_mouse() {
                program.scroll(rows);
            }
            return;
        }
        let wanted = self.scroll.end() - rows as f32;
        self.scroll.go_to(wanted.clamp(0.0, self.cards().last_offset()));
    }

    /// A key that is still held writes again. True if it has.
    pub(super) fn repeat_key(&mut self) -> bool {
        let Some(gesture) = &mut self.gesture else { return false };
        let is_time = gesture.repeats_at.is_some_and(|at| Instant::now() >= at);
        let Some(Target::Key(key)) = gesture.target.filter(|_| is_time) else { return false };
        gesture.repeats_at = Some(Instant::now() + REPEAT_EVERY);
        self.touch_key(key);
        true
    }

    pub(super) fn repeats_at(&self) -> Option<Instant> {
        self.gesture.as_ref()?.repeats_at
    }
}

fn can_be_thrown(target: Target) -> bool {
    matches!(target, Target::Show(_) | Target::Notification(_))
}

/// A cell is twice as high as it is wide.
fn is_swipe(target: Target, columns: i32, rows: i32) -> bool {
    can_be_thrown(target) && columns.abs() >= SWIPE_START && columns.abs() > rows.abs() * 2
}
