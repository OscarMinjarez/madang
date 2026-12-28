//! The whole environment inside a terminal, touched as a person would.
mod session;

use session::Session;

fn is_program(screen: &str) -> bool {
    screen.contains("READY>") && !screen.contains("╭") && !screen.contains("Clear all")
}

fn is_card(screen: &str) -> bool {
    screen.contains("one") && screen.contains("╭") && !screen.contains("Exit")
}

#[test]
fn a_program_is_opened_used_and_closed() {
    let mut session = Session::open("programs");
    session.touch("Sample");
    session.wait("the program", is_program);
    session.write("echo one\r");
    session.wait("the echo", |screen| screen.matches("one").count() >= 2);

    // it stays open while the person is somewhere else
    session.touch("○");
    session.wait_for("● Sample");
    session.touch("□");
    session.wait("its card", is_card);
    session.touch("READY>");
    session.wait("the program", is_program);
    session.touch("◁");
    session.wait_for("Exit");

    // thrown away to a side
    session.touch("□");
    session.wait("its card", is_card);
    session.drag_right("READY>", 40);
    session.wait_for("Nothing is open");

    session.touch("○");
    session.touch("Exit");
    session.wait_for_end();
}

#[test]
fn writing_with_the_keyboard_of_the_screen() {
    let mut session = Session::open("keyboard");
    session.touch("Sample");
    session.wait("the program", is_program);
    session.touch("READY>");
    session.wait_for("Ctrl");
    session.touch("123");
    session.wait_for("#+=");
    for key in ["7", "3", "5", "⌫"] {
        session.touch(key);
    }
    let is_written = |screen: &str| screen.contains("READY>73") && !screen.contains("READY>735");
    session.wait("the digits", is_written);
    session.touch("▽");
    session.wait("no keyboard", |screen| is_written(screen) && !screen.contains("Ctrl"));
}

#[test]
fn a_notification_leads_to_its_program() {
    let mut session = Session::open("notifications");
    session.touch("Sample");
    session.wait("the program", is_program);
    let wait = if cfg!(windows) { "ping -n 3 127.0.0.1 >nul &" } else { "sleep 2;" };
    let notify = env!("CARGO_BIN_EXE_touch-shell");
    session.write(&format!("{wait} \"{notify}\" notify Build it is ready\r"));
    session.touch("○");
    session.wait_for("Sample · Build: it is ready");
    session.wait_for("● 1");
    session.touch("▾");
    // on the bar, and in the list
    session.wait("the list", |screen| screen.matches("Build: it is ready").count() == 2);
    session.wait_until_still();
    session.touch("Build: it is ready");
    session.wait("the program", is_program);
    session.touch("▾");
    session.wait_for("There are no notifications");
}
