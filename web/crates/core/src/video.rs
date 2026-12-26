//! The graphics card: four planes with two pages, and 256 colours of 3 x 6 bits.

pub struct Video {
    planes: [Vec<u8>; 4],
    pub dac: [u8; 768],
    pub page_shown: u16,
    pub page_drawn: u16,
    pub width: i16,
    pub height: i16,
    /// Chosen plane, `plane` in the original
    pub plane: usize,
}

impl Video {
    pub fn new(wide: bool) -> Self {
        let (width, height) = if wide { (360, 240) } else { (320, 200) };
        Video {
            planes: std::array::from_fn(|_| vec![0; 65536]),
            dac: [0; 768],
            page_shown: 0,
            page_drawn: 0x7d00,
            width,
            height,
            plane: 0,
        }
    }

    /// Bytes of one plane from one row to the next
    pub fn stride(&self) -> usize {
        self.width as usize / 4
    }

    pub fn put_dot(&mut self, x: i16, y: i16, color: u8) {
        if self.plane == (x & 3) as usize {
            let at = (y as usize * self.stride() + (x >> 2) as usize + self.page_drawn as usize) & 0xffff;
            self.planes[self.plane][at] = color;
        }
    }

    pub fn swap_pages(&mut self) {
        std::mem::swap(&mut self.page_shown, &mut self.page_drawn);
    }

    /// Screen periods per second: 320 x 200 has 70, 360 x 240 has 60
    pub fn refresh(&self) -> f64 {
        if self.width == 360 {
            28_322_000.0 / (896.0 * 527.0)
        } else {
            25_175_000.0 / (800.0 * 449.0)
        }
    }

    /// The visible page as red, green, blue, opaque
    pub fn to_rgba(&self, out: &mut Vec<u8>) {
        out.clear();
        let base = self.page_shown as usize;
        for i in 0..self.width as usize * self.height as usize {
            let c = self.planes[i & 3][(base + (i >> 2)) & 0xffff] as usize * 3;
            for v in &self.dac[c..c + 3] {
                out.push(v << 2 | v >> 4);
            }
            out.push(255);
        }
    }
}
