//! In full screen the bars are hidden: a finger that comes from an edge brings them, as in a phone, and from
//! a side it goes back.
use super::Shell;
use crate::ui::{self, Target};
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Position;

/// How wide the edges are. A cell is twice as high as it is wide.
const SIDE_COLUMNS: u16 = 2;
const END_ROWS: u16 = 1;
/// How far the finger has to go, in rows.
const FAR_ENOUGH: i32 = 3;
/// From here on, the panel comes behind the upper bar.
const PANEL_FROM: i32 = 2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

/// A finger that began on an edge.
pub struct Pull {
    pub(super) edge: Edge,
    /// The touch, that belongs to what is there if this ends up being nothing.
    first: MouseEvent,
    place: Position,
}

impl Pull {
    /// How far it has gone from the edge, and along it, in rows.
    fn distance(&self) -> (i32, i32) {
        let columns = (i32::from(self.place.x) - i32::from(self.first.column)) / 2;
        let rows = i32::from(self.place.y) - i32::from(self.first.row);
        match self.edge {
            Edge::Top => (rows, columns.abs()),
            Edge::Bottom => (-rows, columns.abs()),
            Edge::Left => (columns, rows.abs()),
            Edge::Right => (-columns, rows.abs()),
        }
    }

    /// Of what it brings, how much has come out: from 0 to 1.
    pub(super) fn part(&self) -> f32 {
        let enough = if self.edge == Edge::Top { 1 } else { FAR_ENOUGH };
        (self.distance().0 as f32 / enough as f32).clamp(0.0, 1.0)
    }
}

impl Shell {
    /// Whether it has been attended to here.
    pub(super) fn touch_edge(&mut self, mouse: &MouseEvent) -> bool {
        let place = Position::new(mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) if self.is_full_screen() => {
                self.pull = self.edge_at(place).map(|edge| Pull { edge, first: *mouse, place });
                self.pull.is_some()
            }
            MouseEventKind::Drag(MouseButton::Left) => self.follow_pull(place),
            MouseEventKind::Up(MouseButton::Left) => self.release_pull(),
            _ => false,
        }
    }

    /// Not where a bar has already come out: that is touched as always.
    fn edge_at(&self, place: Position) -> Option<Edge> {
        let whole = self.area;
        if place.y + END_ROWS >= whole.bottom() {
            (!self.curtains.buttons.is_wanted()).then_some(Edge::Bottom)
        } else if place.y < whole.y + END_ROWS {
            (!self.curtains.top.is_wanted()).then_some(Edge::Top)
        } else if place.x < whole.x + SIDE_COLUMNS {
            Some(Edge::Left)
        } else {
            (place.x + SIDE_COLUMNS >= whole.right()).then_some(Edge::Right)
        }
    }

    fn follow_pull(&mut self, place: Position) -> bool {
        let Some(pull) = &mut self.pull else { return false };
        pull.place = place;
        let (inwards, along) = pull.distance();
        match pull.edge {
            _ if along >= FAR_ENOUGH && inwards < 1 => return self.give_back(), // it is for what is there
            Edge::Top if !self.is_panel_open => {
                let part = (inwards - PANEL_FROM) as f32 / f32::from(self.panel_height());
                self.curtains.panel_pull = Some(part.clamp(0.0, 1.0));
            }
            edge @ (Edge::Left | Edge::Right) => self.curtains.back_place = (edge, place.y),
            _ => {}
        }
        true
    }

    fn release_pull(&mut self) -> bool {
        let Some(pull) = &self.pull else { return false };
        let (edge, inwards) = (pull.edge, pull.distance().0);
        self.curtains.panel_pull = None;
        match edge {
            Edge::Top if inwards > PANEL_FROM + 1 && !self.is_panel_open => self.toggle_panel(),
            Edge::Top if inwards > 0 => self.curtains.keep_top(),
            Edge::Bottom if inwards > 0 => self.curtains.keep_buttons(),
            Edge::Left | Edge::Right if inwards >= FAR_ENOUGH => self.activate(Target::Back),
            _ => return self.give_back(),
        }
        self.pull = None;
        true
    }

    /// The touch was not from an edge. False, so that what comes now is also for what is there.
    fn give_back(&mut self) -> bool {
        if let Some(pull) = self.pull.take() {
            self.touch_inside(pull.first);
        }
        false
    }

    pub(super) fn panel_height(&self) -> u16 {
        ui::panel_place(self, self.area).height.max(1)
    }
}
