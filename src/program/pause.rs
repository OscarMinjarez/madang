//! Stops everything that runs in the terminal of a program, and lets it go on later.
use std::fs;

type Pid = libc::pid_t;

/// The first process of the terminal has all the others in its session.
pub fn pause(leader: u32) {
    let leader = leader as Pid;
    // it goes first: a command line that sees its command stopped would take the terminal back
    send(leader, libc::SIGSTOP);
    others(leader).into_iter().for_each(|pid| send(pid, libc::SIGSTOP));
}

pub fn resume(leader: u32) {
    let leader = leader as Pid;
    others(leader).into_iter().for_each(|pid| send(pid, libc::SIGCONT));
    send(leader, libc::SIGCONT);
}

fn send(pid: Pid, signal: libc::c_int) {
    // SAFETY: it only takes numbers, and one that has ended is an error that does not matter
    unsafe { libc::kill(pid, signal) };
}

fn others(leader: Pid) -> Vec<Pid> {
    let entries = fs::read_dir("/proc").into_iter().flatten().flatten();
    let pids = entries.filter_map(|entry| entry.file_name().to_str()?.parse().ok());
    pids.filter(|&pid| pid != leader && session(pid) == Some(leader)).collect()
}

fn session(pid: Pid) -> Option<Pid> {
    parse_session(&fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
}

/// Number (name) state parent group session...
fn parse_session(stat: &str) -> Option<Pid> {
    // the name can have anything inside
    let (_, fields) = stat.rsplit_once(") ")?;
    fields.split(' ').nth(3)?.parse().ok()
}

#[test]
fn sessions() {
    assert_eq!(parse_session("12 (a) b) S 1 11 10 0 -1"), Some(10));
    assert_eq!(parse_session("nonsense"), None);
}
