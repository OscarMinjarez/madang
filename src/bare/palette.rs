//! The colors of a terminal, in pixels.
use super::framebuffer::Pixel;
use ratatui::style::Color;

pub const BACKGROUND: Pixel = 0x0c0c0c;
const TEXT: Pixel = 0xd0d0d0;

const BASIC: [Pixel; 16] = [
    0x0c0c0c, 0xd0453f, 0x3fa34d, 0xc7a12f, 0x3b78d8, 0xa347ba, 0x2a9fb0, 0xcccccc, 0x767676, 0xf0635c,
    0x5fd068, 0xf0d060, 0x6ba4ff, 0xd070e0, 0x61d6d6, 0xf2f2f2,
];

pub fn text(color: Color) -> Pixel {
    pixel(color).unwrap_or(TEXT)
}

pub fn background(color: Color) -> Pixel {
    pixel(color).unwrap_or(BACKGROUND)
}

/// None: the usual one.
fn pixel(color: Color) -> Option<Pixel> {
    let index = match color {
        Color::Reset => return None,
        Color::Rgb(red, green, blue) => return Some(u32::from_be_bytes([0, red, green, blue])),
        Color::Indexed(index) => index,
        Color::Black => 0,
        Color::Red => 1,
        Color::Green => 2,
        Color::Yellow => 3,
        Color::Blue => 4,
        Color::Magenta => 5,
        Color::Cyan => 6,
        Color::Gray => 7,
        Color::DarkGray => 8,
        Color::LightRed => 9,
        Color::LightGreen => 10,
        Color::LightYellow => 11,
        Color::LightBlue => 12,
        Color::LightMagenta => 13,
        Color::LightCyan => 14,
        Color::White => 15,
    };
    Some(indexed(index))
}

/// 16 basic ones, a cube of 6x6x6 and 24 grays.
fn indexed(index: u8) -> Pixel {
    match index {
        0..16 => BASIC[usize::from(index)],
        16..232 => {
            let level = |step: u8| if step == 0 { 0 } else { u32::from(step) * 40 + 55 };
            let index = index - 16;
            level(index / 36) << 16 | level(index / 6 % 6) << 8 | level(index % 6)
        }
        232.. => (u32::from(index - 232) * 10 + 8) * 0x010101,
    }
}

/// How much of the text covers the background, from 0 to 255.
pub fn blend(background: Pixel, text: Pixel, coverage: u8) -> Pixel {
    let coverage = u32::from(coverage);
    let channel = |shift: u32| {
        let (below, above) = ((background >> shift) & 255, (text >> shift) & 255);
        ((below * (255 - coverage) + above * coverage + 127) / 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

#[test]
fn colors() {
    assert_eq!([indexed(16), indexed(231), indexed(196), indexed(255)], [0, 0xffffff, 0xff0000, 0xeeeeee]);
    assert_eq!([blend(0, 0xffffff, 0), blend(0x102030, 0xffffff, 255)], [0, 0xffffff]);
}
