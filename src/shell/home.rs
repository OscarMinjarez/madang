//! The cards at home: what can be opened, and what is always there. And those of the button for turning off.
use super::{Shell, View};
use crate::device::Power;
use crate::ui::Target;

impl Shell {
    /// Of the views that only have cards with a name.
    pub fn card_targets(&self) -> Vec<Target> {
        match self.view() {
            View::Home => {
                let apps = (0..self.apps.len()).map(Target::Launch);
                apps.chain([Target::Settings, Target::Exit]).collect()
            }
            View::Power => vec![Target::Turn(Power::Off), Target::Turn(Power::Restart)],
            _ => vec![],
        }
    }
}
