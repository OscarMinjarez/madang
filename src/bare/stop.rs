//! When the system asks this to end, so that the console is left as it was.
use std::sync::atomic::{AtomicBool, Ordering};

static IS_ASKED: AtomicBool = AtomicBool::new(false);

extern "C" fn ask(_: libc::c_int) {
    IS_ASKED.store(true, Ordering::Relaxed);
}

pub fn listen() {
    let handler = ask as extern "C" fn(libc::c_int);
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        // SAFETY: the handler only writes an atomic, which is allowed inside a signal
        unsafe { libc::signal(signal, handler as libc::sighandler_t) };
    }
}

pub fn is_asked() -> bool {
    IS_ASKED.load(Ordering::Relaxed)
}
