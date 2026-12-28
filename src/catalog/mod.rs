//! The programs that can be opened on this device.
mod known;
mod own;
mod search;

use ratatui::style::Color;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct App {
    pub name: String,
    pub icon: &'static str,
    pub color: Color,
    pub program: PathBuf,
    pub args: Vec<String>,
    /// It is made for having the whole screen.
    pub is_full_screen: bool,
}

impl App {
    /// Although it is called otherwise in another language.
    pub fn is_same(&self, other: &App) -> bool {
        (&self.program, &self.args) == (&other.program, &other.args)
    }
}

/// Those of the person first.
pub fn installed() -> Vec<App> {
    let mut apps = own::load();
    apps.extend(known::installed());
    apps
}
