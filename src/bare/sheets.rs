//! What slides over the screen, already drawn.
use super::canvas::{placed, Canvas, Pens};
use super::framebuffer::Area;
use crate::ui::Layer;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

pub struct Sheet {
    /// What was drawn, to not do it again if it only moves.
    buffer: Buffer,
    canvas: Canvas,
    place: (i32, i32),
    clip: Area,
}

impl Sheet {
    pub fn new(layer: Layer, old: &mut Vec<Sheet>, pens: &mut Pens) -> Sheet {
        let area = layer.buffer.area;
        let (width, height) = (pens.letters.width, pens.letters.height);
        let pixels =
            |cells: u16, shift: f32, size: usize| ((f32::from(cells) + shift) * size as f32).round() as i32;
        let place = (pixels(area.x, layer.shift.0, width), pixels(area.y, layer.shift.1, height));
        let clip = in_pixels(layer.clip, width, height);
        let same = old.iter().position(|sheet| sheet.buffer == layer.buffer);
        let canvas = match same {
            Some(i) => old.swap_remove(i).canvas,
            None => draw(&layer.buffer, pens),
        };
        Sheet { buffer: layer.buffer, canvas, place, clip }
    }

    pub fn visible(&self) -> Option<Area> {
        placed(self.canvas.whole(), self.place, self.clip)
    }

    pub fn copy_to(&self, target: &mut Canvas, area: Area) {
        if let Some(area) = placed(self.clip, (0, 0), area) {
            target.copy(&self.canvas, self.place, area);
        }
    }
}

fn draw(buffer: &Buffer, pens: &mut Pens) -> Canvas {
    let area = buffer.area;
    let size = in_pixels(area, pens.letters.width, pens.letters.height);
    let mut canvas = Canvas::new(size.width, size.height);
    for place in area.positions() {
        canvas.paint(pens, &buffer[place], (place.x - area.x, place.y - area.y), false);
    }
    canvas
}

fn in_pixels(area: Rect, width: usize, height: usize) -> Area {
    Area {
        x: usize::from(area.x) * width,
        y: usize::from(area.y) * height,
        width: usize::from(area.width) * width,
        height: usize::from(area.height) * height,
    }
}
