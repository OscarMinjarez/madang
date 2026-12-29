//! Turns the device off, or restarts it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Power {
    Off,
    Restart,
}

/// Returns whether the system has accepted it.
#[cfg(target_os = "linux")]
pub fn ask(power: Power) -> bool {
    use std::process::{Command, Stdio};
    let order = match power {
        Power::Off => "poweroff",
        Power::Restart => "reboot",
    };
    let mut command = Command::new("systemctl");
    command
        .args(["--no-ask-password", order])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.status().is_ok_and(|status| status.success())
}

/// Only where the screen is ours.
#[cfg(not(target_os = "linux"))]
pub fn ask(_: Power) -> bool {
    false
}
