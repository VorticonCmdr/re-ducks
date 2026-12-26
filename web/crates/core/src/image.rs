//! Pictures in memory, and copying shapes into them.
use crate::egg::{Frame, Picture};

/// `rows[y][x]` of the original. A border can lie left, right and above, and below it `extra` rows
/// that are all the same as the last one.
///
/// Outside of that the original touches foreign memory. Here such writes do nothing, and reads give 0.
#[derive(Default, Clone)]
pub struct Image {
    pub width: i32,
    pub height: i32,
    border_x: i32,
    border_y: i32,
    extra: i32,
    data: Vec<u8>,
}

impl Image {
    /// `create_image()`: new pictures are full of colour 1, the border stays so
    pub fn with_border(width: i32, height: i32, border_x: i32, border_y: i32, extra: i32) -> Image {
        let size = (width + 2 * border_x) * (height + border_y);
        Image { width, height, border_x, border_y, extra, data: vec![1; size as usize] }
    }

    /// `new_image()`
    pub fn new(width: i32, height: i32) -> Image {
        Self::with_border(width, height, 0, 0, 0)
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        let y = if y >= self.height && y < self.height + self.extra { self.height - 1 } else { y };
        let ok = x >= -self.border_x && x < self.width + self.border_x && y >= -self.border_y && y < self.height;
        ok.then(|| ((y + self.border_y) * (self.width + 2 * self.border_x) + x + self.border_x) as usize)
    }

    pub fn get(&self, x: i32, y: i32) -> u8 {
        self.at(x, y).map_or(0, |i| self.data[i])
    }

    pub fn set(&mut self, x: i32, y: i32, color: u8) {
        if let Some(i) = self.at(x, y) {
            self.data[i] = color;
        }
    }

    /// The visible part, row by row
    pub fn pixels(&self) -> Vec<u8> {
        (0..self.height).flat_map(|y| (0..self.width).map(move |x| self.get(x, y))).collect()
    }

    pub fn fill(&mut self, color: u8) {
        self.fill_box(0, 0, self.width, self.height, color);
    }

    pub fn fill_box(&mut self, left: i32, top: i32, right: i32, bottom: i32, color: u8) {
        for y in top..bottom {
            for x in left..right {
                self.set(x, y, color);
            }
        }
    }

    /// `read_image()` without the colours. A picture that is not opaque leaves out colour 0.
    pub fn draw_picture(&mut self, p: &Picture, color: u8, shift_all: bool, row: i32, opaque: bool) {
        let left = ((self.width as u16).wrapping_sub(p.width) >> 1) as i32;
        for (i, &c) in p.pixels.iter().enumerate() {
            if c != 0 || opaque {
                let (x, y) = (i as i32 % p.width as i32, i as i32 / p.width as i32);
                self.set(left + x, y + row, if c != 0 || shift_all { c.wrapping_add(color) } else { c });
            }
        }
    }

    pub fn paste_frame(&mut self, x: i32, y: i32, frame: &Frame) {
        for_clipped(x - frame.ox, y - frame.oy, frame, self.width, self.height, |px, py, c| self.set(px, py, c));
    }

    /// Letters of the menu font: only over what is not brighter
    pub fn paste_shaded(&mut self, x: i32, y: i32, frame: &Frame, shade: u8) {
        for_clipped(x - frame.ox, y - frame.oy, frame, self.width, self.height, |px, py, c| {
            if c & 15 >= self.get(px, py) & 15 {
                self.set(px, py, c.wrapping_add(shade));
            }
        });
    }

    pub fn paste_outline(&mut self, x: i32, y: i32, frame: &Frame) {
        for_clipped(x - frame.ox, y - frame.oy, frame, self.width, self.height, |px, py, _| {
            self.set(px, py - 1, 0);
            self.set(px, py + 1, 0);
            self.set(px - 1, py, 0);
            self.set(px + 1, py, 0);
        });
    }

    /// Cut the shape of a frame out. The indestructible objects must be pasted again afterwards.
    pub fn cut_out(&mut self, x: i32, y: i32, frame: &Frame) {
        for_clipped(x - frame.ox, y - frame.oy, frame, self.width, self.height, |px, py, _| self.set(px, py, 0));
    }

    /// Put an indestructible object (back) into the world
    pub fn paste_solid(&mut self, solid: &Solid) {
        for row in 0..solid.image.height {
            for column in 0..solid.image.width {
                let (x, y) = (solid.x + column, solid.y + row);
                if self.get(x, y) == 0 {
                    self.set(x, y, solid.image.get(column, row));
                }
            }
        }
    }

    /// `merge_image()`: copy what isn't transparent. In 360 x 240 the 20 rows at the edge are left out.
    pub fn merge(&mut self, from: &Image, mut y: i32, wide: bool) {
        let (mut first, mut last) = (0, from.height);
        if wide {
            if y != 0 {
                last -= 20;
                y += 20;
            } else {
                first += 20;
            }
        }
        for row in first..last {
            for x in 0..320 {
                let c = from.get(x, row);
                if c != 0 {
                    self.set(x, y, c);
                }
            }
            y += 1;
        }
    }
}

#[derive(Clone)]
pub struct Solid {
    pub image: Image,
    pub x: i32,
    pub y: i32,
    pub id: u8,
}

/// Goes through the part of a frame that lies in 0..width, 0..height. As in the original only one
/// side of each direction is cut; no frame is as large as the pictures.
fn for_clipped(x: i32, y: i32, frame: &Frame, width: i32, height: i32, mut put: impl FnMut(i32, i32, u8)) {
    for py in y.max(0)..(y + frame.height).min(height) {
        for px in x.max(0)..(x + frame.width).min(width) {
            let c = frame.data[((py - y) * frame.width + px - x) as usize];
            if c != 0 {
                put(px, py, c);
            }
        }
    }
}
