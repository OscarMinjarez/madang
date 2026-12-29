//! The volume of the device, from 0 to 100.
pub use system::{get, set};

#[cfg(target_os = "linux")]
mod system {
    use std::process::{Command, Stdio};

    const PROGRAM: &str = "wpctl";
    const OUTPUT: &str = "@DEFAULT_AUDIO_SINK@";

    pub fn get() -> Option<u8> {
        let output =
            Command::new(PROGRAM).args(["get-volume", OUTPUT]).stderr(Stdio::null()).output().ok()?;
        super::parse(&String::from_utf8_lossy(&output.stdout))
    }

    /// Whoever moves it wants to hear it.
    pub fn set(percent: u8) {
        run(&["set-volume", OUTPUT, &format!("{percent}%")]);
        run(&["set-mute", OUTPUT, "0"]);
    }

    fn run(args: &[&str]) {
        let _ = Command::new(PROGRAM).args(args).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

/// The others already have keys for it.
#[cfg(not(target_os = "linux"))]
mod system {
    pub fn get() -> Option<u8> {
        None
    }

    pub fn set(_: u8) {}
}

/// "Volume: 0.40", and maybe "[MUTED]".
#[cfg(any(target_os = "linux", test))]
fn parse(text: &str) -> Option<u8> {
    let (_, rest) = text.split_once("Volume: ")?;
    let level: f32 = rest.split_whitespace().next()?.parse().ok()?;
    Some(if rest.contains("MUTED") { 0 } else { (level * 100.0).round().clamp(0.0, 100.0) as u8 })
}

#[test]
fn volumes() {
    assert_eq!(parse("a warning\nVolume: 0.40\n"), Some(40));
    assert_eq!(
        [parse("Volume: 0.40 [MUTED]"), parse("Volume: 1.30"), parse("nothing")],
        [Some(0), Some(100), None]
    );
}
