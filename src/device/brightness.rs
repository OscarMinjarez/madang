//! The light of the screen, from 1 to 100. 0 turns it off, where that is possible.
pub use system::{get, set};

#[cfg(target_os = "linux")]
mod system {
    use std::fs;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    struct Light {
        folder: PathBuf,
        max: u64,
    }

    fn light() -> Option<Light> {
        let folder = fs::read_dir("/sys/class/backlight").ok()?.flatten().next()?.path();
        let max = read(&folder.join("max_brightness")).filter(|&max| max > 0)?;
        Some(Light { folder, max })
    }

    fn read(file: &std::path::Path) -> Option<u64> {
        fs::read_to_string(file).ok()?.trim().parse().ok()
    }

    pub fn get() -> Option<u8> {
        let light = light()?;
        // one that somebody left off would never be seen again
        let level = read(&light.folder.join("brightness"))?.max(1);
        Some((level * 100).div_ceil(light.max).clamp(1, 100) as u8)
    }

    pub fn set(percent: u8) {
        let Some(light) = light() else { return };
        let level = (light.max * u64::from(percent) / 100).max(u64::from(percent > 0)).to_string();
        if fs::write(light.folder.join("brightness"), &level).is_err() {
            ask_session(&light, &level);
        }
    }

    /// Who is not root can only change it through systemd.
    fn ask_session(light: &Light, level: &str) {
        const SESSION: [&str; 4] = [
            "org.freedesktop.login1",
            "/org/freedesktop/login1/session/auto",
            "org.freedesktop.login1.Session",
            "SetBrightness",
        ];
        let Some(name) = light.folder.file_name() else { return };
        let _ = Command::new("busctl")
            .arg("call")
            .args(SESSION)
            .args(["ssu", "backlight"])
            .arg(name)
            .arg(level)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

#[cfg(windows)]
mod system {
    use brightness::blocking::{brightness_devices, Brightness};

    /// That of the first screen that says it.
    pub fn get() -> Option<u8> {
        let percent = brightness_devices().flatten().find_map(|screen| screen.get().ok())?;
        Some(percent.clamp(1, 100) as u8)
    }

    /// All of them.
    pub fn set(percent: u8) {
        for screen in brightness_devices().flatten() {
            let _ = screen.set(percent.into());
        }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod system {
    pub fn get() -> Option<u8> {
        None
    }

    pub fn set(_: u8) {}
}
