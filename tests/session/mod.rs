//! The environment, running in a terminal that only exists for the test.
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
use std::{env, fs, process, thread};
use vt100::Parser;

const PATIENCE: Duration = Duration::from_secs(30);
const ROWS: u16 = 30;
const COLUMNS: u16 = 100;

pub struct Session {
    parser: Parser,
    output: Receiver<Vec<u8>>,
    keyboard: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    config: PathBuf,
    _terminal: Box<dyn MasterPty + Send>,
}

impl Session {
    pub fn open(name: &str) -> Session {
        let config = write_config(name);
        let size = PtySize { rows: ROWS, cols: COLUMNS, pixel_width: 0, pixel_height: 0 };
        let pair = native_pty_system().openpty(size).unwrap();
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_touch-shell"));
        command.env("TOUCH_SHELL_CONFIG", &config);
        command.env("TOUCH_SHELL_LANG", "en");
        command.env("TERM", "xterm-256color");
        let child = pair.slave.spawn_command(command).unwrap();
        let output = read(pair.master.try_clone_reader().unwrap());
        let mut keyboard = pair.master.take_writer().unwrap();
        // Windows asks where the cursor is before it starts
        if cfg!(windows) {
            keyboard.write_all(b"\x1b[1;1R").unwrap();
        }
        let non_zero = |value| NonZeroU16::new(value).unwrap();
        let parser = Parser::new(non_zero(ROWS), non_zero(COLUMNS), 0);
        Session { parser, output, keyboard, child, config, _terminal: pair.master }
    }

    pub fn wait(&mut self, what: &str, is_there: impl Fn(&str) -> bool) {
        let until = Instant::now() + PATIENCE;
        while !is_there(&self.screen()) {
            assert!(Instant::now() < until, "waiting for {what}:\n{}", self.screen());
            match self.output.recv_timeout(Duration::from_millis(100)) {
                Ok(bytes) => self.parser.process(&bytes),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => panic!("waiting for {what}: it has ended"),
            }
        }
    }

    pub fn wait_for(&mut self, text: &str) {
        self.wait(text, |screen| screen.contains(text));
    }

    /// Until nothing slides any more.
    pub fn wait_until_still(&mut self) {
        while let Ok(bytes) = self.output.recv_timeout(Duration::from_millis(250)) {
            self.parser.process(&bytes);
        }
    }

    pub fn wait_for_end(&mut self) {
        let until = Instant::now() + PATIENCE;
        while self.child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < until, "it does not end");
            thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn write(&mut self, text: &str) {
        self.keyboard.write_all(text.as_bytes()).unwrap();
        self.keyboard.flush().unwrap();
    }

    pub fn touch(&mut self, text: &str) {
        self.wait_for(text);
        let (row, column) = self.find(text);
        self.write(&format!("\x1b[<0;{column};{row}M"));
        self.write(&format!("\x1b[<0;{column};{row}m"));
    }

    pub fn drag_right(&mut self, text: &str, columns: usize) {
        let (row, column) = self.find(text);
        let end = column + columns;
        self.write(&format!("\x1b[<0;{column};{row}M"));
        self.write(&format!("\x1b[<32;{end};{row}M"));
        self.write(&format!("\x1b[<0;{end};{row}m"));
    }

    /// One line for each row, whatever the terminal does with its ends.
    fn screen(&self) -> String {
        self.rows().join("\n")
    }

    fn rows(&self) -> Vec<String> {
        self.parser.screen().rows(0, COLUMNS).collect()
    }

    /// The lowest one, from 1: what is touched is usually below.
    fn find(&self, text: &str) -> (usize, usize) {
        let find =
            |(row, line): (usize, &String)| Some((row + 1, line[..line.find(text)?].chars().count() + 1));
        self.rows().iter().enumerate().rev().find_map(find).unwrap()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = fs::remove_dir_all(&self.config);
    }
}

fn write_config(name: &str) -> PathBuf {
    let folder = env::temp_dir().join(format!("touch-shell-test-{name}-{}", process::id()));
    let shell = if cfg!(windows) { "cmd /q /k prompt READY$G" } else { "sh -c \"PS1='READY>' exec sh -i\"" };
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("apps.conf"), format!("Sample = {shell}\n")).unwrap();
    fs::write(folder.join("settings.conf"), "keyboard = always\n").unwrap();
    folder
}

fn read(mut reader: Box<dyn Read + Send>) -> Receiver<Vec<u8>> {
    let (sender, output) = channel();
    thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(count @ 1..) = reader.read(&mut buffer) {
            if sender.send(buffer[..count].to_vec()).is_err() {
                break;
            }
        }
    });
    output
}
