//! How it looks, whatever the size.
mod bars;
mod cards;
mod colors;
mod edges;
mod home;
mod keyboard;
mod layers;
mod layout;
mod list;
mod panel;
mod password;
mod radio;
mod recents;
mod screen;
mod settings;
mod slider;
mod swipe;
mod targets;
mod volume;

pub use cards::Cards;
#[cfg(all(test, target_os = "linux"))]
pub use home::ICONS;
pub use layers::Layer;
pub use layout::Layout;
pub use radio::name as radio_name;
pub use targets::{Target, Targets};

use crate::shell::{Shell, View};
use ratatui::layout::Rect;
use ratatui::Frame;

/// Returns what goes over it, that may be on its way in or out.
pub fn draw(frame: &mut Frame, shell: &mut Shell) -> Vec<Layer> {
    if frame.area() != shell.layout().whole {
        shell.resize(frame.area());
    }
    let layout = shell.layout();
    let mut targets = Targets::default();
    let buffer = frame.buffer_mut();
    bars::draw_top(buffer, shell, layout.top, &mut targets);
    let mut layers = vec![];
    let mut list = |draw_cards| list::draw(buffer, shell, layout.main, &mut targets, draw_cards);
    match shell.view() {
        View::Home | View::Power => layers.extend(list(home::draw)),
        View::Recents => layers.extend(list(recents::draw)),
        View::Settings => layers.extend(list(settings::draw)),
        View::Radio(_) => layers.extend(list(radio::draw)),
        View::Password => password::draw(buffer, shell, layout.main, &mut targets),
        View::Program(_) => {
            if let Some(program) = shell.current() {
                screen::draw(buffer, layout.main, program.screen(), 0);
            }
        }
    }
    keyboard::draw(buffer, shell, layout.keyboard, &mut targets);
    bars::draw_buttons(buffer, shell, layout.buttons, &mut targets);
    if !shell.is_panel_open {
        let cursor = shell.current().and_then(|program| screen::cursor(layout.main, program.screen()));
        cursor.into_iter().for_each(|cursor| frame.set_cursor_position(cursor));
    }
    layers.extend(panel_layer(shell, layout.whole, &mut targets));
    layers.extend(top_layer(shell, layout.whole, &mut targets));
    layers.extend(buttons_layer(shell, layout.whole, &mut targets));
    layers.extend(edges::layer(shell, layout.whole));
    layers.extend(volume::layer(shell, layout.whole, &mut targets));
    shell.targets = targets;
    layers
}

/// Between the bars, although they are hidden.
pub fn panel_place(shell: &Shell, whole: Rect) -> Rect {
    panel::place(shell, Layout::new(whole, false, true).above_buttons())
}

fn panel_layer(shell: &Shell, whole: Rect, targets: &mut Targets) -> Option<Layer> {
    let shown = shell.curtains.panel.shown();
    let area = Layout::new(whole, false, true).above_buttons();
    if shell.is_panel_open {
        targets.add(if shell.is_full_screen() { whole } else { area }, Target::Outside);
    }
    let place = panel::place(shell, area);
    let shift = (0.0, (shown - 1.0) * f32::from(place.height));
    let targets = shell.is_panel_open.then_some(targets);
    let layer =
        || Layer::new(place, shift, area, targets, |buffer, own| panel::draw(buffer, shell, area, own));
    (shown > 0.0 || shell.is_panel_open).then(layer)
}

/// In full screen.
fn top_layer(shell: &Shell, whole: Rect, targets: &mut Targets) -> Option<Layer> {
    let slide = &shell.curtains.top;
    let place = Layout::new(whole, false, true).top;
    let shift = (0.0, (slide.shown() - 1.0) * f32::from(place.height));
    let targets = slide.is_wanted().then_some(targets);
    let layer =
        || Layer::new(place, shift, whole, targets, |buffer, own| bars::draw_top(buffer, shell, place, own));
    (slide.shown() > 0.0 || slide.is_wanted()).then(layer)
}

/// In full screen.
fn buttons_layer(shell: &Shell, whole: Rect, targets: &mut Targets) -> Option<Layer> {
    let slide = &shell.curtains.buttons;
    let place = Layout::new(whole, false, true).buttons;
    let shift = (0.0, (1.0 - slide.shown()) * f32::from(place.height));
    let targets = slide.is_wanted().then_some(targets);
    let layer = || {
        Layer::new(place, shift, whole, targets, |buffer, own| bars::draw_buttons(buffer, shell, place, own))
    };
    (slide.shown() > 0.0 || slide.is_wanted()).then(layer)
}

#[cfg(test)]
mod tests;
