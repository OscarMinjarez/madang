//! What the person has chosen, and the folder where it is kept.
mod settings;

pub use settings::{KeyboardMode, Settings, TextSize};

use std::env;
use std::path::PathBuf;

/// Another folder than the usual one.
const VARIABLE: &str = "TOUCH_SHELL_CONFIG";

pub fn folder() -> Option<PathBuf> {
    if let Some(folder) = env::var_os(VARIABLE) {
        return Some(folder.into());
    }
    let usual = if cfg!(windows) { "APPDATA" } else { "XDG_CONFIG_HOME" };
    let base = env::var_os(usual).filter(|base| !base.is_empty()).map(PathBuf::from);
    Some(base.or_else(|| Some(env::home_dir()?.join(".config")))?.join("touch-shell"))
}
