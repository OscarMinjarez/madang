//! What slides over the screen, already drawn.
use super::canvas::{placed, Canvas, Pens};
use super::geometry::Area;
use crate::ui::Layer;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

pub struct Sheet {
    /// What was drawn, to draw only what is different.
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
        // the same one a moment ago, that has only moved or almost only that
        let before = old.iter().position(|sheet| sheet.is_like(area, (width, height)));
        let (old_buffer, mut canvas) = match before.map(|i| old.swap_remove(i)) {
            Some(sheet) => (sheet.buffer, sheet.canvas),
            None => {
                let size = in_pixels(area, width, height);
                (Buffer::empty(area), Canvas::new(size.width, size.height))
            }
        };
        for (x, y, cell) in old_buffer.diff(&layer.buffer) {
            canvas.paint(pens, cell, (x - area.x, y - area.y), false);
        }
        Sheet { buffer: layer.buffer, canvas, place, clip }
    }

    /// Whether it is in this place, and its letters have this size.
    fn is_like(&self, area: Rect, (width, height): (usize, usize)) -> bool {
        self.buffer.area == area
            && self.canvas.width == usize::from(area.width) * width
            && self.canvas.height == usize::from(area.height) * height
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

fn in_pixels(area: Rect, width: usize, height: usize) -> Area {
    Area {
        x: usize::from(area.x) * width,
        y: usize::from(area.y) * height,
        width: usize::from(area.width) * width,
        height: usize::from(area.height) * height,
    }
}
