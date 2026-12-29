//! Where the services of this person are, like that of the sound. A program that the system starts is not told.
use std::env;
use std::path::PathBuf;

const VARIABLE: &str = "XDG_RUNTIME_DIR";

/// For the programs that are opened from here, too.
pub fn find() {
    // SAFETY: it only asks for a number
    let user = unsafe { libc::getuid() };
    let folder = PathBuf::from(format!("/run/user/{user}"));
    if env::var_os(VARIABLE).is_none() && folder.is_dir() {
        env::set_var(VARIABLE, folder);
    }
}
