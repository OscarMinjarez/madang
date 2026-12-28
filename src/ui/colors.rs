//! The same colors in every terminal, light or dark.
use ratatui::style::{Color, Modifier, Style};

pub const TEXT: Color = Color::Indexed(252);
pub const FAINT: Color = Color::Indexed(245);
pub const BAR: Color = Color::Indexed(235);
pub const BACKGROUND: Color = Color::Indexed(233);
pub const CARD: Color = Color::Indexed(236);
pub const PRESSED: Color = Color::Indexed(240);
pub const ACCENT: Color = Color::Indexed(75);
pub const WARNING: Color = Color::Indexed(221);

pub fn bar() -> Style {
    Style::new().fg(TEXT).bg(BAR)
}

pub fn strong() -> Style {
    Style::new().fg(TEXT).add_modifier(Modifier::BOLD)
}
