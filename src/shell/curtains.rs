//! What comes from an edge of the screen and goes back to it, sliding: the bars in full screen, the panel
//! and the arrow for going back.
use super::edges::Edge;
use super::Shell;
use std::time::{Duration, Instant};

/// The bars go away by themselves.
const BARS_TIME: Duration = Duration::from_secs(3);
/// In this time it goes most of what is left.
const SOFTNESS: f32 = 0.055;
/// It would jump if it had to make up for the time that it was still, or for a slow device.
const LONGEST_STEP: Duration = Duration::from_millis(40);
/// Closer than this it has arrived.
const NEAR: f32 = 0.01;

/// From 0, hidden, to 1.
#[derive(Default)]
pub struct Slide {
    shown: f32,
    wanted: f32,
}

pub struct Curtains {
    pub top: Slide,
    pub buttons: Slide,
    pub panel: Slide,
    pub back: Slide,
    /// The side and the row of the arrow.
    pub back_place: (Edge, u16),
    /// Where the finger has the panel now.
    pub(super) panel_pull: Option<f32>,
    top_until: Option<Instant>,
    buttons_until: Option<Instant>,
    stepped_at: Instant,
}

impl Slide {
    pub fn shown(&self) -> f32 {
        self.shown
    }

    /// Whether it stays, and is not only on its way out.
    pub fn is_wanted(&self) -> bool {
        self.wanted > 0.0
    }

    fn is_moving(&self) -> bool {
        self.shown != self.wanted
    }

    /// Fast first, and softly in the end. True if it has moved.
    fn step(&mut self, seconds: f32) -> bool {
        let was_moving = self.is_moving();
        self.shown += (self.wanted - self.shown) * (1.0 - (-seconds / SOFTNESS).exp());
        if (self.wanted - self.shown).abs() < NEAR {
            self.shown = self.wanted;
        }
        was_moving
    }
}

impl Curtains {
    pub fn new() -> Curtains {
        Curtains {
            top: Slide::default(),
            buttons: Slide::default(),
            panel: Slide::default(),
            back: Slide::default(),
            back_place: (Edge::Left, 0),
            panel_pull: None,
            top_until: None,
            buttons_until: None,
            stepped_at: Instant::now(),
        }
    }

    fn all(&mut self) -> [&mut Slide; 4] {
        [&mut self.top, &mut self.buttons, &mut self.panel, &mut self.back]
    }

    pub(super) fn is_moving(&self) -> bool {
        [&self.top, &self.buttons, &self.panel, &self.back].into_iter().any(Slide::is_moving)
    }

    pub(super) fn keep_top(&mut self) {
        self.top_until = Some(Instant::now() + BARS_TIME);
    }

    pub(super) fn keep_buttons(&mut self) {
        self.buttons_until = Some(Instant::now() + BARS_TIME);
    }

    pub(super) fn hide_bars(&mut self) {
        self.top_until = None;
        self.buttons_until = None;
    }
}

impl Shell {
    /// True if something has moved.
    pub(super) fn move_curtains(&mut self) -> bool {
        self.choose_curtains();
        let elapsed = self.curtains.stepped_at.elapsed().min(LONGEST_STEP);
        self.curtains.stepped_at = Instant::now();
        // all of them, not only until the first that moves
        self.curtains.all().map(|slide| slide.step(elapsed.as_secs_f32())).contains(&true)
    }

    /// Where each one has to be: where the finger has it, or where it stays by itself.
    fn choose_curtains(&mut self) {
        let is_full = self.is_full_screen();
        let is_on_time = |until: Option<Instant>| until.is_some_and(|until| Instant::now() < until);
        let stays = |is_shown: bool| if is_shown { 1.0 } else { 0.0 };
        let pulled = |edges: &[Edge]| {
            self.pull.as_ref().filter(|pull| edges.contains(&pull.edge)).map_or(0.0, |pull| pull.part())
        };
        let top = pulled(&[Edge::Top])
            .max(stays(self.is_panel_open || self.notice.is_some() || is_on_time(self.curtains.top_until)));
        let buttons = pulled(&[Edge::Bottom]).max(stays(is_on_time(self.curtains.buttons_until)));
        let back = pulled(&[Edge::Left, Edge::Right]);
        let panel = self.curtains.panel_pull.unwrap_or(stays(self.is_panel_open));

        let curtains = &mut self.curtains;
        curtains.panel.wanted = panel;
        curtains.back.wanted = back;
        if is_full {
            curtains.top.wanted = top;
            curtains.buttons.wanted = buttons;
        } else {
            // they are always there
            curtains.top = Slide::default();
            curtains.buttons = Slide::default();
        }
    }

    /// Without waiting for them.
    #[cfg(test)]
    pub fn settle(&mut self) {
        self.settle_scroll();
        self.choose_curtains();
        self.curtains.all().into_iter().for_each(|slide| slide.shown = slide.wanted);
    }
}

#[test]
fn it_arrives_softly() {
    let mut slide = Slide { shown: 0.0, wanted: 1.0 };
    let steps: Vec<f32> = std::iter::from_fn(|| slide.step(0.016).then_some(slide.shown)).take(100).collect();
    assert!((10..30).contains(&steps.len()) && steps.last() == Some(&1.0));
    assert!(steps.is_sorted() && steps[0] < 0.4);
}
