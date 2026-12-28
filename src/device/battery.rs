//! How much battery is left.
use super::Battery;

#[cfg(target_os = "linux")]
pub fn get() -> Option<Battery> {
    use std::fs;
    let read = |folder: &std::path::Path, name: &str| {
        fs::read_to_string(folder.join(name)).map(|text| text.trim().to_string()).unwrap_or_default()
    };
    let folders = fs::read_dir("/sys/class/power_supply").ok()?.flatten().map(|entry| entry.path());
    // a mouse also has one: that is of a device, not of the system
    let mut batteries =
        folders.filter(|folder| read(folder, "type") == "Battery" && read(folder, "scope") != "Device");
    batteries.find_map(|folder| {
        let percent = read(&folder, "capacity").parse().ok()?;
        Some(Battery { percent, is_charging: read(&folder, "status") == "Charging" })
    })
}

#[cfg(windows)]
pub fn get() -> Option<Battery> {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    const CHARGING: u8 = 8;
    // SAFETY: the structure is only numbers, and Windows fills it
    let status = unsafe {
        let mut status: SYSTEM_POWER_STATUS = std::mem::zeroed();
        (GetSystemPowerStatus(&mut status) != 0).then_some(status)
    }?;
    // without a battery it says 255
    let percent = Some(status.BatteryLifePercent).filter(|&percent| percent <= 100)?;
    let is_charging = status.BatteryFlag != u8::MAX && status.BatteryFlag & CHARGING != 0;
    Some(Battery { percent, is_charging })
}

#[cfg(not(any(target_os = "linux", windows)))]
pub fn get() -> Option<Battery> {
    None
}
