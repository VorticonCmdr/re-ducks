//! The graphics card: four planes with two pages, and 256 colours of 3 x 6 bits.
//!
//! The functions draw only into the chosen plane, as in the original, and the game calls them four times.
use crate::egg::Frame;
use crate::image::Image;

/// A part of the screen, and what part of the world it shows
#[derive(Clone, Copy, Default, Debug)]
pub struct View {
    pub top: i32,
    pub bottom: i32,
    pub left: i32,
    pub right: i32,
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
}

impl View {
    pub fn new(top: i32, bottom: i32, left: i32, right: i32) -> View {
        View { top, bottom, left, right, width: right - left, height: bottom - top, x: 0, y: 0 }
    }
}

/// Where the background is, and how it waves
#[derive(Clone, Copy)]
pub struct Scroll {
    pub mask_x: u16,
    pub mask_y: u16,
    pub x: u8,
    pub y: u8,
    pub dx: u8,
    pub dy: u8,
    pub wave_start: u8,
    pub wave_speed: u8,
}

impl Default for Scroll {
    fn default() -> Self {
        Scroll { mask_x: 0, mask_y: 0, x: 0, y: 0, dx: 0, dy: 0, wave_start: 0, wave_speed: 1 }
    }
}

const WAVE: [u8; 32] = [
    0, 0, 0, 1, 1, 2, 3, 4, 6, 8, 10, 12, 13, 14, 15, 15, 16, 16, 16, 15, 15, 14, 13, 12, 10, 8, 6, 4, 3, 2, 1, 1,
];

/// The original cuts a frame at one end only: when it sticks out at the start, the end is not looked at.
fn cut(start: i32, size: i32, first: i32, last: i32) -> std::ops::Range<i32> {
    if start < first {
        first..start + size
    } else {
        start..(start + size).min(last)
    }
}

pub struct Video {
    planes: [Vec<u8>; 4],
    pub dac: [u8; 768],
    pub page_shown: u16,
    pub page_drawn: u16,
    pub wide: bool,
    pub width: i32,
    pub height: i32,
    /// `screen_left`
    pub left: i32,
    pub plane: usize,
    pub panel_view: View,
    pub center_view: View,
    pub full_view: View,
}

impl Default for Video {
    fn default() -> Self {
        Video::new(false)
    }
}

impl Video {
    pub fn new(wide: bool) -> Self {
        let mut v = Video {
            planes: std::array::from_fn(|_| vec![0; 65536]),
            dac: [0; 768],
            page_shown: 0,
            page_drawn: 0x7d00,
            wide,
            width: 0,
            height: 0,
            left: 0,
            plane: 0,
            panel_view: View::default(),
            center_view: View::default(),
            full_view: View::default(),
        };
        v.init_screen(wide);
        v
    }

    pub fn init_screen(&mut self, wide: bool) {
        self.wide = wide;
        (self.width, self.height, self.left) = if wide { (360, 240, 20) } else { (320, 200, 0) };
        let (h, l) = (self.height, self.left);
        self.panel_view = View::new(h - 40, h, l, l + 320);
        self.center_view = View::new((h >> 1) - 100, (h >> 1) + 100, l, l + 320);
        self.full_view = View::new(0, h, 0, self.width);
    }

    /// Bytes of one plane from one row to the next
    fn stride(&self) -> i32 {
        self.width >> 2
    }

    /// One byte of the chosen plane, counted from the start of the page
    fn poke(&mut self, at: i32, color: u8) {
        self.planes[self.plane][(at + self.page_drawn as i32) as u16 as usize] = color;
    }

    pub fn put_dot(&mut self, x: i32, y: i32, color: u8) {
        if self.plane as i32 == x & 3 {
            self.poke(y * self.stride() + (x >> 2), color);
        }
    }

    /// The scratch on an old film: a line in the chosen plane, from the top of the screen
    pub fn draw_scratch(&mut self, x: i32, rows: i32) {
        for y in 0..rows {
            self.poke(y * self.stride() + (x >> 2), b'o');
        }
    }

    pub fn swap_pages(&mut self) {
        std::mem::swap(&mut self.page_shown, &mut self.page_drawn);
    }

    pub fn clear_screen(&mut self) {
        for p in &mut self.planes {
            p[..64000].fill(0);
        }
    }

    /// `set_palette()`
    pub fn set_palette(&mut self, palette: &[u8; 768]) {
        for (to, c) in self.dac.iter_mut().zip(palette) {
            *to = c >> 2;
        }
    }

    /// Screen periods per second: 320 x 200 has 70, 360 x 240 has 60
    pub fn refresh(&self) -> f64 {
        if self.wide {
            28_322_000.0 / (896.0 * 527.0)
        } else {
            25_175_000.0 / (800.0 * 449.0)
        }
    }

    /// One of the two pages, a byte for each pixel
    pub fn page(&self, start: u16) -> Vec<u8> {
        (0..(self.width * self.height) as usize)
            .map(|i| self.planes[i & 3][start.wrapping_add((i >> 2) as u16) as usize])
            .collect()
    }

    pub fn draw_image(&mut self, image: &Image, view: &View, row: i32) {
        self.copy_image(image, view, row, |_| true);
    }

    pub fn draw_overlay(&mut self, image: &Image, view: &View, row: i32) {
        self.copy_image(image, view, row, |c| c != 0);
    }

    fn copy_image(&mut self, image: &Image, view: &View, row: i32, wanted: fn(u8) -> bool) {
        let plane = self.plane as i32;
        for y in view.top..view.bottom {
            for (i, x) in (view.left + plane..view.right).step_by(4).enumerate() {
                let c = image.get(plane + 4 * i as i32, row + y - view.top);
                if wanted(c) {
                    self.poke(y * self.stride() + (x >> 2), c);
                }
            }
        }
    }

    /// The whole screen, with the background where the world is empty
    pub fn draw_full(&mut self, world: &Image, background: &Image, scroll: &Scroll) {
        for y in 0..self.height {
            let back = (y + scroll.y as i32) & scroll.mask_y as i32;
            for x in (self.plane as i32..self.width).step_by(4) {
                let c = match world.get(x, y) {
                    0 => background.get(x & scroll.mask_x as i32, back),
                    c => c,
                };
                self.poke(y * self.stride() + (x >> 2), c);
            }
        }
    }

    /// The part of the world at `view.x`, `view.y`; the background moves half as fast
    pub fn draw_world(&mut self, view: &View, world: &Image, background: &Image, scroll: &Scroll, waves: bool) {
        let (left, top) = (view.x, view.y);
        let base = (left >> 1) + scroll.x as i32;
        let mut shift = base;
        let mut w = scroll.wave_start;
        if waves {
            w = w.wrapping_add(((top >> 1) as u8).wrapping_mul(scroll.wave_speed));
        }
        let skip = (self.width - view.width) >> 2;
        let mut to = (view.left >> 2) + view.top * self.stride();
        for y in view.top..view.bottom {
            let back = ((top >> 1) + scroll.y as i32 + y) & scroll.mask_y as i32;
            if waves {
                w &= 31;
                shift = base + WAVE[w as usize] as i32;
                w = w.wrapping_add(scroll.wave_speed);
            }
            for x in (self.plane as i32..view.width).step_by(4) {
                let c = match world.get(left + x, top + y - view.top) {
                    0 => background.get((x + shift) & scroll.mask_x as i32, back),
                    c => c,
                };
                self.poke(to, c);
                to += 1;
            }
            to += skip;
        }
    }

    /// `x` and `y` are counted from the corner of the view
    pub fn draw_frame(&mut self, frame: &Frame, x: i32, y: i32, view: &View, shade: u8) {
        // In 320 x 200 the original forgets the left edge of the view.
        let left = if self.wide { (view.left >> 2) as u8 as i32 } else { 0 };
        let x = x - frame.ox;
        let mut y = y + view.top - frame.oy;
        let mut rows = cut(y, frame.height, view.top, view.bottom);
        if y > i16::MAX as i32 {
            // An explosion above the world is at 65534. The test for the top edge sees that number,
            // the loop has only 16 bits: the picture is seen, and not cut.
            y = y as i16 as i32;
            rows = y..(y + frame.height).min(view.bottom);
        }
        for py in rows {
            for px in cut(x, frame.width, 0, view.width) {
                let c = frame.data[((py - y) * frame.width + px - x) as usize];
                if c != 0 && self.plane as i32 == px & 3 {
                    self.poke(left + py * self.stride() + (px >> 2), c.wrapping_add(shade));
                }
            }
        }
    }

    /// The dots around a frame, in black
    pub fn draw_outline(&mut self, frame: &Frame, x: i32, y: i32, view: &View) {
        let left = view.left as u8 as i32;
        let (x, y) = (x - frame.ox, y + view.top - frame.oy);
        for py in cut(y, frame.height, view.top + 1, view.bottom - 1) {
            for px in cut(x, frame.width, 1, 319) {
                if frame.data[((py - y) * frame.width + px - x) as usize] != 0 {
                    self.put_dot(left + px, py - 1, 0);
                    self.put_dot(left + px, py + 1, 0);
                    self.put_dot(left + px + 1, py, 0);
                    self.put_dot(left + px - 1, py, 0);
                }
            }
        }
    }

    /// A pattern that repeats across the view, moved a bit more in every row
    pub fn draw_pattern(&mut self, image: &Image, view: &View, speed: u8, mask: u8) {
        let mut shift = speed << 1;
        for y in view.top..view.bottom {
            shift = shift.wrapping_add(speed);
            for x in (self.plane as i32 + view.left..view.right).step_by(4) {
                let c = image.get((x + (shift >> 3) as i32) & mask as i32, y - view.top);
                self.poke(y * self.stride() + (x >> 2), c);
            }
        }
    }

    /// `draw_number()`: digits are the sprites from 113
    pub fn draw_number(&mut self, mut n: i32, x: i32, y: i32, sprites: &[Frame], view: &View, shade: u8, digits: i32) {
        for i in (0..digits).rev() {
            self.draw_frame(&sprites[(n % 10 + 113) as usize], x + i * 12, y, view, shade);
            n /= 10;
        }
    }

    /// `draw_counter()`: the same in the panel, over an empty field
    pub fn draw_counter(&mut self, mut n: i32, digits: i32, x: i32, y: i32, sprites: &[Frame]) {
        let view = self.panel_view;
        for i in (0..digits).rev() {
            self.draw_frame(&sprites[112], x + i * 12, y, &view, 144);
            self.draw_frame(&sprites[(n % 10 + 113) as usize], x + i * 12, y, &view, 144);
            n /= 10;
        }
    }
}
