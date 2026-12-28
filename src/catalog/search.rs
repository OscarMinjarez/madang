//! Where a program is.
use std::env;
use std::path::{Path, PathBuf};

/// Its full path, or None if this device does not have it.
pub fn find(name: &str) -> Option<PathBuf> {
    let path = Path::new(name);
    if path.components().count() > 1 {
        return with_extension(path);
    }
    let folders = env::var_os("PATH")?;
    env::split_paths(&folders).find_map(|folder| with_extension(&folder.join(name)))
}

#[cfg(windows)]
fn with_extension(path: &Path) -> Option<PathBuf> {
    if path.extension().is_some() && path.is_file() {
        return Some(path.into());
    }
    let with = |extension: &str| {
        let mut name = path.as_os_str().to_owned();
        name.push(extension);
        PathBuf::from(name)
    };
    // those of the Store are links that is_file cannot follow
    [".exe", ".cmd", ".bat"].map(with).into_iter().find(|file| file.symlink_metadata().is_ok())
}

#[cfg(not(windows))]
fn with_extension(path: &Path) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let details = path.metadata().ok()?;
    (details.is_file() && details.permissions().mode() & 0o111 != 0).then(|| path.into())
}
