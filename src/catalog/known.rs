//! Programs that are looked for.
use super::search::find;
use super::App;
use crate::lang::tr;
use ratatui::style::Color;

struct Known {
    /// Or the key of its text.
    name: &'static str,
    icon: &'static str,
    color: Color,
    /// The first one that there is. With their arguments.
    commands: &'static [&'static [&'static str]],
    is_full_screen: bool,
    is_always_seen: bool,
}

const fn known(
    name: &'static str,
    icon: &'static str,
    color: Color,
    commands: &'static [&'static [&'static str]],
) -> Known {
    Known { name, icon, color, commands, is_full_screen: false, is_always_seen: false }
}

/// To have it on a desk, and look at it now and then.
const fn dock(known: Known) -> Known {
    Known { is_full_screen: true, is_always_seen: true, ..known }
}

#[cfg(windows)]
const SHELLS: &[Known] = &[
    known("PowerShell", ">_", Color::Blue, &[&["pwsh", "-NoLogo"], &["powershell", "-NoLogo"]]),
    known("CMD", "C:\\", Color::Gray, &[&["cmd"]]),
    known("Git Bash", "$", Color::Red, &[&["C:\\Program Files\\Git\\bin\\bash.exe", "--login", "-i"]]),
    known("Linux", "~$", Color::Yellow, &[&["wsl", "~"]]),
];

#[cfg(not(windows))]
const SHELLS: &[Known] = &[];

const PROGRAMS: &[Known] = &[
    dock(known("Jogakbo", "▚▞", Color::Magenta, &[&["jogakbo"]])),
    known("Claude", "✻", Color::LightRed, &[&["claude"]]),
    known("system", "▂▅▇", Color::Green, &[&["btop"], &["htop"], &["btm"], &["top"]]),
    known("files", "▤", Color::Cyan, &[&["yazi"], &["mc"], &["ranger"], &["lf"]]),
    known("Edit", "ab|", Color::LightBlue, &[&["edit"]]),
    known("Nano", "ab|", Color::LightMagenta, &[&["nano"]]),
    known("Vim", "V", Color::LightGreen, &[&["nvim"], &["vim"]]),
    known("Lazygit", "±", Color::LightYellow, &[&["lazygit"]]),
    known("Python", ">>>", Color::Yellow, &[&["python3"], &["python"]]),
];

pub fn installed() -> Vec<App> {
    let known = SHELLS.iter().chain(PROGRAMS).filter_map(Known::find);
    login_shell().into_iter().chain(known).collect()
}

impl Known {
    fn find(&self) -> Option<App> {
        self.commands.iter().find_map(|command| {
            let (name, args) = command.split_first()?;
            Some(App {
                name: tr(self.name).into(),
                icon: self.icon,
                color: self.color,
                program: find(name).filter(|path| !is_store_notice(path))?,
                args: args.iter().map(ToString::to_string).collect(),
                is_full_screen: self.is_full_screen,
                is_always_seen: self.is_always_seen,
            })
        })
    }
}

/// Without Python, Windows has one that only opens its store.
fn is_store_notice(path: &std::path::Path) -> bool {
    let is_python = path.file_stem().is_some_and(|name| name.to_string_lossy().starts_with("python"));
    is_python && path.to_string_lossy().contains("WindowsApps")
}

/// The one that this person uses. Windows has none.
fn login_shell() -> Option<App> {
    if cfg!(windows) {
        return None;
    }
    let chosen = std::env::var("SHELL").ok().and_then(|shell| find(&shell));
    Some(App {
        name: tr("terminal").into(),
        icon: ">_",
        color: Color::Blue,
        program: chosen.or_else(|| find("/bin/sh"))?,
        args: vec![],
        is_full_screen: false,
        is_always_seen: false,
    })
}

#[test]
fn there_is_always_a_terminal() {
    assert!(installed().iter().any(|app| app.color == Color::Blue && app.program.is_absolute()));
}
