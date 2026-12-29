//! What is on the screen of a device, seen and touched from a terminal: also from another computer, by
//! ssh. The environment that has the screen shares its image, and whoever looks at it draws it.
mod blocks;
mod channel;
mod client;
mod fit;
mod server;
mod shared;
mod sixel;
mod terminal;
mod view;

pub use client::watch;
pub use server::open;
pub use shared::Shared;

use crate::pictures::{Pixel, Size};

/// Pixels, row by row.
#[derive(Clone)]
pub struct Image {
    pub size: Size,
    pub pixels: Vec<Pixel>,
}

impl Image {
    pub fn new(size: Size) -> Image {
        Image { size, pixels: vec![0; size.width * size.height] }
    }

    /// Part of a row.
    pub fn row(&self, x: usize, y: usize, width: usize) -> &[Pixel] {
        &self.pixels[y * self.size.width + x..][..width]
    }

    pub fn row_mut(&mut self, x: usize, y: usize, width: usize) -> &mut [Pixel] {
        &mut self.pixels[y * self.size.width + x..][..width]
    }
}
