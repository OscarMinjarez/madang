//! The cards at home: what can be opened, and what is always there.
use super::Shell;
use crate::ui::Target;

impl Shell {
    pub fn home_targets(&self) -> Vec<Target> {
        let apps = (0..self.apps.len()).map(Target::Launch);
        apps.chain([Target::Settings, Target::Exit]).collect()
    }
}
