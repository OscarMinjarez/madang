//! What the screen and its viewers say to each other. Only the same person can open the way: what is on a
//! screen is private, and so is touching it.
use super::shared::Update;
use crate::bare::Area;
use crate::config;
use crate::pictures::{Pixel, Size};
use ratatui::crossterm::event::{MouseButton, MouseEventKind};
use std::fs::{self, DirBuilder, Permissions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::PathBuf;

const FOLDER: &str = "mirror";
const FILE: &str = "screen";
const ONLY_THE_OWNER: u32 = 0o700;

const NEXT: u8 = 0;
const TOUCH: u8 = 1;
const TOUCH_KINDS: [MouseEventKind; 5] = [
    MouseEventKind::Down(MouseButton::Left),
    MouseEventKind::Drag(MouseButton::Left),
    MouseEventKind::Up(MouseButton::Left),
    MouseEventKind::ScrollUp,
    MouseEventKind::ScrollDown,
];

/// From a viewer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Request {
    /// Whatever is new.
    Next,
    /// In this pixel of the screen.
    Touch(MouseEventKind, (u16, u16)),
}

pub fn path() -> io::Result<PathBuf> {
    Ok(config::folder().ok_or(ErrorKind::NotFound)?.join(FOLDER).join(FILE))
}

/// The same, once its folder is closed to the others and nothing is left of the last time.
pub fn prepare() -> io::Result<PathBuf> {
    let path = path()?;
    if let Some(folder) = path.parent() {
        DirBuilder::new().recursive(true).mode(ONLY_THE_OWNER).create(folder)?;
        fs::set_permissions(folder, Permissions::from_mode(ONLY_THE_OWNER))?;
    }
    match fs::remove_file(&path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(path),
    }
}

/// None for what is not a touch of one finger or the wheel.
pub fn touch(kind: MouseEventKind, place: (u16, u16)) -> Option<Request> {
    TOUCH_KINDS.contains(&kind).then_some(Request::Touch(kind, place))
}

impl Request {
    pub fn write(self, output: &mut impl Write) -> io::Result<()> {
        let mut message = vec![];
        match self {
            Request::Next => message.push(NEXT),
            Request::Touch(kind, (x, y)) => {
                let kind =
                    TOUCH_KINDS.iter().position(|&known| known == kind).ok_or(ErrorKind::InvalidInput)?;
                message.extend([TOUCH, kind as u8]);
                message.extend([x, y].map(u16::to_le_bytes).concat());
            }
        }
        output.write_all(&message)
    }

    pub fn read(input: &mut impl Read) -> io::Result<Request> {
        match read_array::<1>(input)? {
            [NEXT] => Ok(Request::Next),
            [TOUCH] => {
                let [kind, a, b, c, d] = read_array(input)?;
                let kind = TOUCH_KINDS.get(usize::from(kind)).ok_or(ErrorKind::InvalidData)?;
                Ok(Request::Touch(*kind, (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]))))
            }
            _ => Err(ErrorKind::InvalidData.into()),
        }
    }
}

pub fn write_size(size: Size, output: &mut impl Write) -> io::Result<()> {
    write_numbers(&[size.width, size.height], output)
}

pub fn read_size(input: &mut impl Read) -> io::Result<Size> {
    let [width, height] = read_numbers(input)?;
    Ok(Size { width, height })
}

/// Without anything new, the area is empty.
pub fn write_update(update: &Update, output: &mut impl Write) -> io::Result<()> {
    output.write_all(&[u8::from(update.is_dark)])?;
    let Some((area, pixels)) = &update.change else { return write_numbers(&[0; 4], output) };
    write_numbers(&[area.x, area.y, area.width, area.height], output)?;
    output.write_all(&pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect::<Vec<u8>>())
}

/// size: that of the screen, where the area has to be.
pub fn read_update(size: Size, input: &mut impl Read) -> io::Result<Update> {
    let [is_dark] = read_array(input)?;
    let [x, y, width, height] = read_numbers(input)?;
    if x + width > size.width || y + height > size.height {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut bytes = vec![0; width * height * size_of::<Pixel>()];
    input.read_exact(&mut bytes)?;
    let pixels: Vec<Pixel> = bytes.as_chunks().0.iter().map(|&pixel| Pixel::from_le_bytes(pixel)).collect();
    let change = (!pixels.is_empty()).then_some((Area { x, y, width, height }, pixels));
    Ok(Update { is_dark: is_dark != 0, change })
}

fn write_numbers(numbers: &[usize], output: &mut impl Write) -> io::Result<()> {
    output.write_all(&numbers.iter().flat_map(|&number| (number as u16).to_le_bytes()).collect::<Vec<u8>>())
}

fn read_numbers<const COUNT: usize>(input: &mut impl Read) -> io::Result<[usize; COUNT]> {
    let mut numbers = [0; COUNT];
    for number in &mut numbers {
        *number = usize::from(u16::from_le_bytes(read_array(input)?));
    }
    Ok(numbers)
}

fn read_array<const COUNT: usize>(input: &mut impl Read) -> io::Result<[u8; COUNT]> {
    let mut bytes = [0; COUNT];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

#[test]
fn what_is_said_is_what_is_heard() {
    let mut bytes = vec![];
    let requests = [Request::Next, touch(MouseEventKind::ScrollDown, (1279, 3)).unwrap(), Request::Next];
    requests.iter().for_each(|request| request.write(&mut bytes).unwrap());
    let mut input = bytes.as_slice();
    assert_eq!([(); 3].map(|()| Request::read(&mut input).unwrap()), requests);
    assert!(touch(MouseEventKind::Moved, (0, 0)).is_none());
    assert!(Request::read(&mut [9u8].as_slice()).is_err());

    let size = Size { width: 4, height: 4 };
    let area = Area { x: 1, y: 2, width: 2, height: 1 };
    for change in [Some((area, vec![1, 0xabcdef])), None] {
        let (update, mut bytes) = (Update { is_dark: true, change }, vec![]);
        write_update(&update, &mut bytes).unwrap();
        assert_eq!(read_update(size, &mut bytes.as_slice()).unwrap(), update);
    }
    let mut outside = vec![];
    write_update(&Update { is_dark: false, change: Some((Area { x: 3, ..area }, vec![0; 2])) }, &mut outside)
        .unwrap();
    assert!(read_update(size, &mut outside.as_slice()).is_err());
}
