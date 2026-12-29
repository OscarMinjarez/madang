//! The programs of the system that manage the radios.
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// What it writes. None if it fails, or if it is not there.
pub fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = plain(program, args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The input is never seen in the list of processes, as an argument would. Returns whether it went well.
pub fn run_with_input(program: &str, args: &[&str], input: &str) -> bool {
    let command =
        plain(program, args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    let Ok(mut child) = command else { return false };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    child.wait().is_ok_and(|status| status.success())
}

/// Tells each line as soon as it is written.
pub fn follow(program: &str, args: &[&str], mut read: impl FnMut(&str)) {
    let command =
        plain(program, args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let Ok(mut child) = command else { return };
    if let Some(stdout) = child.stdout.take() {
        BufReader::new(stdout).split(b'\n').map_while(Result::ok).for_each(|line| {
            read(&String::from_utf8_lossy(&line));
        });
    }
    let _ = child.wait();
}

/// Always in English, to be read here.
pub fn plain(program: &str, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command.args(args).env("LC_ALL", "C.UTF-8");
    command
}
