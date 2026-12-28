//! The screen, through its file: which pixels it has, and how it is turned.
pub use crate::pictures::Pixel;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::{fd::AsRawFd, unix::fs::FileExt};
use std::path::Path;

const PATH: &str = "/dev/fb0";
const FBIOGET_VSCREENINFO: u32 = 0x4600;
/// Touches come as fractions of the glass: from 0 to this.
pub const GLASS_SIZE: i64 = 65536;

/// How the glass is, and how it is seen.
#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    glass_width: usize,
    glass_height: usize,
    /// As in the console of Linux: 0 normal, 1 right, 2 upside down, 3 left.
    rotation: usize,
}

pub struct Framebuffer {
    file: File,
    pub geometry: Geometry,
    /// None: many screens do not know their size.
    pub pixels_per_millimeter: Option<f64>,
    /// Bytes from one row to the next.
    row_bytes: usize,
    pixel_bytes: usize,
    /// Position and bits of each color in a pixel.
    channels: [(u32, u32); 3],
    /// Bytes before the visible part.
    start: usize,
}

/// Part of what is seen, in pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Area {
    pub fn union(self, other: Area) -> Area {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        Area { x, y, width: right - x, height: bottom - y }
    }
}

impl Geometry {
    fn is_turned(&self) -> bool {
        self.rotation % 2 == 1
    }

    /// As it is seen.
    pub fn size(&self) -> (usize, usize) {
        if self.is_turned() {
            (self.glass_height, self.glass_width)
        } else {
            (self.glass_width, self.glass_height)
        }
    }

    /// The pixel that is seen at a point of the glass.
    pub fn point(&self, x: i64, y: i64) -> (usize, usize) {
        let pixel =
            |part: i64, size: usize| (part * size as i64 / GLASS_SIZE).clamp(0, size as i64 - 1) as usize;
        let (across, down) = (pixel(x, self.glass_width), pixel(y, self.glass_height));
        let (last_x, last_y) = (self.size().0 - 1, self.size().1 - 1);
        match self.rotation {
            0 => (across, down),
            1 => (down, last_y - across),
            2 => (last_x - across, last_y - down),
            _ => (last_x - down, across),
        }
    }

    /// Where an area falls on the glass.
    fn on_glass(&self, Area { x, y, width, height }: Area) -> Area {
        let (seen_width, seen_height) = self.size();
        match self.rotation {
            0 => Area { x, y, width, height },
            1 => Area { x: seen_height - y - height, y: x, width: height, height: width },
            2 => Area { x: seen_width - x - width, y: seen_height - y - height, width, height },
            _ => Area { x: y, y: seen_width - x - width, width: height, height: width },
        }
    }

    /// For a row of the glass: its first pixel in the image, and how far the next one is.
    fn walk(&self, Area { x, y, width, height }: Area, row: usize) -> (usize, isize) {
        let line = self.size().0;
        match self.rotation {
            0 => ((y + row) * line + x, 1),
            1 => ((y + height - 1) * line + x + row, -(line as isize)),
            2 => ((y + height - 1 - row) * line + x + width - 1, -1),
            _ => (y * line + x + width - 1 - row, line as isize),
        }
    }
}

impl Framebuffer {
    /// Unless chosen, turned as the console is.
    pub fn open(rotation: Option<usize>) -> io::Result<Framebuffer> {
        let named = |error: io::Error| io::Error::new(error.kind(), format!("{PATH}: {error}"));
        let file = OpenOptions::new().read(true).write(true).open(PATH).map_err(named)?;
        let info = read_info(&file).map_err(named)?;
        let row_bytes = read_number("/sys/class/graphics/fb0/stride").ok_or(ErrorKind::Unsupported)?;
        let rotation = rotation.or_else(|| read_number("/sys/class/graphics/fbcon/rotate")).unwrap_or(0) % 4;
        Framebuffer::new(file, &info, row_bytes, rotation).ok_or_else(|| ErrorKind::Unsupported.into())
    }

    /// None if its colors are not written in whole bytes.
    fn new(file: File, info: &[u32; 40], row_bytes: usize, rotation: usize) -> Option<Framebuffer> {
        let field = |i: usize| info[i] as usize;
        let channels = [(info[8], info[9]), (info[11], info[12]), (info[14], info[15])];
        let is_known = |&(position, bits): &(u32, u32)| (1..=8).contains(&bits) && position + bits <= info[6];
        let pixel_bytes = field(6).div_ceil(8);
        if !(2..=4).contains(&pixel_bytes) || !channels.iter().all(is_known) || field(0) * field(1) == 0 {
            return None;
        }
        let millimeters = Some(field(23)).filter(|millimeters| (21..5000).contains(millimeters));
        Some(Framebuffer {
            file,
            geometry: Geometry { glass_width: field(0), glass_height: field(1), rotation },
            pixels_per_millimeter: millimeters.map(|millimeters| field(0) as f64 / millimeters as f64),
            row_bytes,
            pixel_bytes,
            channels,
            start: field(5) * row_bytes + field(4) * pixel_bytes,
        })
    }

    /// Sends this area of an image that is as large as what is seen.
    pub fn show(&self, image: &[Pixel], area: Area) -> io::Result<()> {
        let target = self.geometry.on_glass(area);
        let mut line = vec![0u8; target.width * self.pixel_bytes];
        for row in 0..target.height {
            let (start, step) = self.geometry.walk(area, row);
            for (i, bytes) in line.chunks_exact_mut(self.pixel_bytes).enumerate() {
                let pixel = image[start.wrapping_add_signed(step * i as isize)];
                bytes.copy_from_slice(&self.color(pixel)[..self.pixel_bytes]);
            }
            let position = self.start + (target.y + row) * self.row_bytes + target.x * self.pixel_bytes;
            self.file.write_all_at(&line, position as u64)?;
        }
        Ok(())
    }

    /// The color as the screen wants it.
    fn color(&self, pixel: Pixel) -> [u8; 4] {
        let mut color = 0;
        for (shift, (position, bits)) in [16, 8, 0].into_iter().zip(self.channels) {
            color |= (((pixel >> shift) & 255) >> (8 - bits)) << position;
        }
        color.to_le_bytes()
    }
}

/// fb_var_screeninfo.
fn read_info(file: &File) -> io::Result<[u32; 40]> {
    let mut info = [0u32; 40];
    // SAFETY: the structure is 40 numbers of 32 bits
    match unsafe { libc::ioctl(file.as_raw_fd(), FBIOGET_VSCREENINFO as _, info.as_mut_ptr()) } {
        0 => Ok(info),
        _ => Err(io::Error::last_os_error()),
    }
}

fn read_number(path: impl AsRef<Path>) -> Option<usize> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPARE_BYTES: usize = 12;

    fn info(width: usize, height: usize, bits: u32, channels: [(u32, u32); 3]) -> [u32; 40] {
        let mut info = [0; 40];
        (info[0], info[1], info[6]) = (width as u32, height as u32, bits);
        for (i, (position, bits)) in channels.into_iter().enumerate() {
            (info[8 + i * 3], info[9 + i * 3]) = (position, bits);
        }
        info
    }

    /// What is touched must be what is seen there, whatever the turn and the colors.
    fn check(bits: u32, channels: [(u32, u32); 3], rotation: usize) {
        let (width, height) = (24, 17);
        let path =
            std::env::temp_dir().join(format!("touch-shell-fb-{}-{bits}-{rotation}", std::process::id()));
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let pixel_bytes = bits as usize / 8;
        let row_bytes = width * pixel_bytes + SPARE_BYTES;
        file.set_len((row_bytes * height) as u64).unwrap();
        let screen = Framebuffer::new(
            file.try_clone().unwrap(),
            &info(width, height, bits, channels),
            row_bytes,
            rotation,
        )
        .unwrap();

        let (seen_width, seen_height) = screen.geometry.size();
        let image: Vec<Pixel> =
            (0..width * height).map(|i| (i as u32).wrapping_mul(2654435761) >> 8).collect();
        screen.show(&image, Area { x: 0, y: 0, width: seen_width, height: seen_height }).unwrap();
        // and again by parts, that must not move anything
        for (x, y) in [(0, 0), (8, 0), (0, 8), (8, 8)] {
            let area = Area { x, y, width: (seen_width - x).min(8), height: (seen_height - y).min(8) };
            screen.show(&image, area).unwrap();
        }
        let mut data = vec![0; row_bytes * height];
        file.read_exact_at(&mut data, 0).unwrap();
        for (x, y) in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
            let middle = |part: usize, size: usize| (part as i64 * 2 + 1) * GLASS_SIZE / (size as i64 * 2);
            let (seen_x, seen_y) = screen.geometry.point(middle(x, width), middle(y, height));
            let start = y * row_bytes + x * pixel_bytes;
            let expected = screen.color(image[seen_y * seen_width + seen_x]);
            assert_eq!(data[start..start + pixel_bytes], expected[..pixel_bytes], "{rotation} {x},{y}");
        }
    }

    #[test]
    fn turns_and_colors() {
        for rotation in 0..4 {
            check(32, [(16, 8), (8, 8), (0, 8)], rotation);
            check(32, [(0, 8), (8, 8), (16, 8)], rotation);
            check(16, [(11, 5), (5, 6), (0, 5)], rotation);
        }
    }

    #[test]
    fn strange_colors_are_refused() {
        let file = || File::open("/dev/null").unwrap();
        assert!(Framebuffer::new(file(), &info(80, 60, 8, [(0, 8); 3]), 80, 0).is_none());
        assert!(Framebuffer::new(file(), &info(80, 60, 32, [(30, 8); 3]), 320, 0).is_none());
    }
}
