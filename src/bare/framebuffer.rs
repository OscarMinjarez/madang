//! The screen, through its file: which pixels it has, and how they are written.
use super::geometry::Geometry;
use super::memory::Memory;
pub use crate::pictures::Pixel;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::ops::Range;
use std::os::fd::AsRawFd;
use std::path::Path;

const PATH: &str = "/dev/fb0";
const FBIOGET_VSCREENINFO: u32 = 0x4600;
const FBIO_WAITFORVSYNC: u32 = 0x40044620;
/// Where a pixel of ours has its colors.
const OWN_CHANNELS: [(u32, u32); 3] = [(16, 8), (8, 8), (0, 8)];

pub struct Framebuffer {
    file: File,
    memory: Memory,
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

impl Framebuffer {
    /// Unless chosen, turned as the console is.
    pub fn open(rotation: Option<usize>) -> io::Result<Framebuffer> {
        let named = |error: io::Error| io::Error::new(error.kind(), format!("{PATH}: {error}"));
        let file = OpenOptions::new().read(true).write(true).open(PATH).map_err(named)?;
        let info = read_info(&file).map_err(named)?;
        let row_bytes = read_number("/sys/class/graphics/fb0/stride").ok_or(ErrorKind::Unsupported)?;
        let rotation = rotation.or_else(|| read_number("/sys/class/graphics/fbcon/rotate")).unwrap_or(0) % 4;
        Framebuffer::new(file, &info, row_bytes, rotation).map_err(named)
    }

    /// Unsupported if its colors are not written in whole bytes.
    fn new(file: File, info: &[u32; 40], row_bytes: usize, rotation: usize) -> io::Result<Framebuffer> {
        let field = |i: usize| info[i] as usize;
        let channels = [(info[8], info[9]), (info[11], info[12]), (info[14], info[15])];
        let is_known = |&(position, bits): &(u32, u32)| (1..=8).contains(&bits) && position + bits <= info[6];
        let pixel_bytes = field(6).div_ceil(8);
        if !(2..=4).contains(&pixel_bytes) || !channels.iter().all(is_known) || field(0) * field(1) == 0 {
            return Err(ErrorKind::Unsupported.into());
        }
        let start = field(5) * row_bytes + field(4) * pixel_bytes;
        let memory = Memory::open(&file, start + field(1) * row_bytes)?;
        let millimeters = Some(field(23)).filter(|millimeters| (21..5000).contains(millimeters));
        Ok(Framebuffer {
            file,
            memory,
            geometry: Geometry { glass_width: field(0), glass_height: field(1), rotation },
            pixels_per_millimeter: millimeters.map(|millimeters| field(0) as f64 / millimeters as f64),
            row_bytes,
            pixel_bytes,
            channels,
            start,
        })
    }

    /// Sends these rows of an image that is already turned. All at once, if it can be.
    pub fn show(&mut self, glass: &[Pixel], rows: Range<usize>) {
        let width = self.geometry.glass_width;
        let pixels = &glass[rows.start * width..rows.end * width];
        let position = self.start + rows.start * self.row_bytes;
        if self.is_as_ours() && self.row_bytes == width * self.pixel_bytes {
            return self.memory.write(position, as_bytes(pixels));
        }
        let mut bytes = Vec::with_capacity(self.row_bytes);
        for (i, line) in pixels.chunks_exact(width).enumerate() {
            self.encode(line, &mut bytes);
            self.memory.write(position + i * self.row_bytes, &bytes);
        }
    }

    /// Until the screen begins again from the top. What is sent then is not seen half old and half new.
    /// Not all of them say when it is.
    pub fn wait_for_turn(&self) {
        let first = 0u32;
        // SAFETY: it only reads which screen it is
        unsafe { libc::ioctl(self.file.as_raw_fd(), FBIO_WAITFORVSYNC as _, &first) };
    }

    /// Its pixels are written as we have them.
    fn is_as_ours(&self) -> bool {
        self.pixel_bytes == 4 && self.channels == OWN_CHANNELS && cfg!(target_endian = "little")
    }

    /// As the screen wants them.
    fn encode(&self, line: &[Pixel], bytes: &mut Vec<u8>) {
        bytes.clear();
        line.iter().for_each(|&pixel| bytes.extend(&self.color(pixel)[..self.pixel_bytes]));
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

fn as_bytes(pixels: &[Pixel]) -> &[u8] {
    // SAFETY: any number is four bytes, one after another
    unsafe { std::slice::from_raw_parts(pixels.as_ptr().cast(), size_of_val(pixels)) }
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
    use crate::bare::geometry::{Area, GLASS_SIZE};
    use std::os::unix::fs::FileExt;

    fn info(width: usize, height: usize, bits: u32, channels: [(u32, u32); 3]) -> [u32; 40] {
        let mut info = [0; 40];
        (info[0], info[1], info[6]) = (width as u32, height as u32, bits);
        for (i, (position, bits)) in channels.into_iter().enumerate() {
            (info[8 + i * 3], info[9 + i * 3]) = (position, bits);
        }
        info
    }

    /// What is touched must be what is seen there, whatever the turn and the colors.
    fn check(bits: u32, channels: [(u32, u32); 3], rotation: usize, spare_bytes: usize) {
        let (width, height) = (24, 17);
        let path = std::env::temp_dir()
            .join(format!("madang-fb-{}-{bits}-{rotation}-{spare_bytes}", std::process::id()));
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let pixel_bytes = bits as usize / 8;
        let row_bytes = width * pixel_bytes + spare_bytes;
        file.set_len((row_bytes * height) as u64).unwrap();
        let mut screen = Framebuffer::new(
            file.try_clone().unwrap(),
            &info(width, height, bits, channels),
            row_bytes,
            rotation,
        )
        .unwrap();

        let (seen_width, seen_height) = screen.geometry.size();
        let image: Vec<Pixel> =
            (0..width * height).map(|i| (i as u32).wrapping_mul(2654435761) >> 8).collect();
        let mut glass = vec![0; width * height];
        let mut show = |area| {
            let rows = screen.geometry.turn(&image, area, &mut glass);
            screen.show(&glass, rows);
        };
        show(Area { x: 0, y: 0, width: seen_width, height: seen_height });
        // and again by parts, that must not move anything
        for (x, y) in [(0, 0), (8, 0), (0, 8), (8, 8)] {
            let area = Area { x, y, width: (seen_width - x).min(8), height: (seen_height - y).min(8) };
            show(area);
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
            check(32, OWN_CHANNELS, rotation, 12);
            check(32, OWN_CHANNELS, rotation, 0);
            check(32, [(0, 8), (8, 8), (16, 8)], rotation, 12);
            check(16, [(11, 5), (5, 6), (0, 5)], rotation, 12);
        }
    }

    #[test]
    fn strange_colors_are_refused() {
        let file = || File::open("/dev/null").unwrap();
        assert!(Framebuffer::new(file(), &info(80, 60, 8, [(0, 8); 3]), 80, 0).is_err());
        assert!(Framebuffer::new(file(), &info(80, 60, 32, [(30, 8); 3]), 320, 0).is_err());
    }
}
