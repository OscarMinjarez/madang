//! Takes the images out of what a program writes: the terminal of a program only knows about letters.

const ESC: u8 = 0x1b;
/// Longer ones are dropped.
const MAX_LENGTH: usize = 16 << 20;

#[derive(PartialEq, Debug)]
pub enum Part {
    Text(Vec<u8>),
    Image(Vec<u8>),
}

/// What is being read. The output comes cut anywhere.
#[derive(Default)]
enum State {
    #[default]
    Text,
    Escape,
    /// What comes before the letter that says what it is.
    Start(Vec<u8>),
    Image(Vec<u8>),
    /// An ESC inside of an image: its end, if a \ comes.
    End(Vec<u8>),
}

#[derive(Default)]
pub struct Splitter {
    state: State,
}

impl Splitter {
    pub fn split(&mut self, output: &[u8]) -> Vec<Part> {
        let mut parts = vec![];
        let mut text = vec![];
        for &byte in output {
            self.state = match (std::mem::take(&mut self.state), byte) {
                (State::Text, ESC) => State::Escape,
                (State::Text, _) => {
                    text.push(byte);
                    State::Text
                }
                (State::Escape, b'P') => State::Start(vec![]),
                (State::Escape, ESC) => {
                    text.push(ESC);
                    State::Escape
                }
                (State::Escape, _) => {
                    text.extend([ESC, byte]);
                    State::Text
                }
                (State::Start(_), b'q') => State::Image(vec![]),
                (State::Start(mut start), b'0'..=b'9' | b';') if start.len() < 32 => {
                    start.push(byte);
                    State::Start(start)
                }
                // something else, that is not for here
                (State::Start(start), _) => {
                    text.extend([ESC, b'P']);
                    text.extend(start);
                    if byte == ESC {
                        State::Escape
                    } else {
                        text.push(byte);
                        State::Text
                    }
                }
                (State::Image(image), ESC) => State::End(image),
                (State::Image(mut image), _) => {
                    if image.len() < MAX_LENGTH {
                        image.push(byte);
                    }
                    State::Image(image)
                }
                (State::End(image), b'\\') => {
                    if !text.is_empty() {
                        parts.push(Part::Text(std::mem::take(&mut text)));
                    }
                    if image.len() < MAX_LENGTH {
                        parts.push(Part::Image(image));
                    }
                    State::Text
                }
                // it was cut short, and this is already something else
                (State::End(_), _) => {
                    text.extend([ESC, byte]);
                    State::Text
                }
            };
        }
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
        parts
    }
}

#[test]
fn cut_anywhere() {
    let output = b"ab\x1b[1mc\x1bP0;1;0q#1~~\x1b\\d\x1bP$qm\x1b\\e";
    for size in 1..output.len() {
        let mut splitter = Splitter::default();
        let (mut before, mut after, mut images) = (vec![], vec![], vec![]);
        for part in output.chunks(size).flat_map(|chunk| splitter.split(chunk)) {
            match part {
                Part::Image(image) => images.push(image),
                Part::Text(text) if images.is_empty() => before.extend(text),
                Part::Text(text) => after.extend(text),
            }
        }
        assert_eq!(images, [b"#1~~"]);
        assert_eq!((&before[..], &after[..]), (&b"ab\x1b[1mc"[..], &b"d\x1bP$qm\x1b\\e"[..]));
    }
}
