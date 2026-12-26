//! The colours before they reach the graphics card: 0-255 for red, green and blue.

/// Which table new pictures write their colours to: the pointer `colors`
#[derive(Clone, Copy, PartialEq)]
pub enum Table {
    Base,
    Tinted,
    /// A scene's own colours. The original leaves unused ones undefined; here they are black.
    Own,
}

pub struct Palette {
    pub base: [u8; 768],
    pub tinted: [u8; 768],
    own: [u8; 768],
    table: Table,
    /// `palette`: as bright as the player wants it
    pub bright: [u8; 768],
    pub flash: [u8; 48],
}

fn brighten(c: i32, brightness: u8) -> u8 {
    (c * (brightness as i32 + 6) / 19).min(255) as u8
}

impl Default for Palette {
    fn default() -> Self {
        let none = [0; 768];
        Palette { base: none, tinted: none, own: none, table: Table::Base, bright: none, flash: [0; 48] }
    }
}

impl Palette {
    /// `use_colors()`
    pub fn choose(&mut self, table: Table) {
        self.table = table;
        if table == Table::Own {
            self.own = [0; 768];
        }
    }

    pub fn colors(&mut self) -> &mut [u8; 768] {
        match self.table {
            Table::Base => &mut self.base,
            Table::Tinted => &mut self.tinted,
            Table::Own => &mut self.own,
        }
    }

    pub fn load(&mut self, first: u8, values: &[u8]) {
        for (to, v) in self.colors().iter_mut().skip(first as usize * 3).zip(values) {
            *to = *v;
        }
    }

    pub fn clear_color(&mut self, color: u8) {
        self.colors()[color as usize * 3..][..3].fill(0);
    }

    /// `adjust_palette()`
    pub fn adjust(&mut self, brightness: u8) {
        let colors = *self.colors();
        for (to, c) in self.bright.iter_mut().zip(colors) {
            *to = brighten(c as i32, brightness);
        }
    }

    /// `init_flash()`: the background when lightning strikes
    pub fn init_flash(&mut self, brightness: u8) {
        for (to, &c) in self.flash.iter_mut().zip(&self.base[192..240]) {
            *to = brighten((c >> 1) as i32 + (c >> 2) as i32 + 64, brightness);
        }
    }

    /// The colours of the level in the light of the level. `tint` is strength, red, green, blue of 256.
    pub fn tint(&mut self, tint: [u8; 4], keep_background: bool, keep_low: bool) {
        self.table = Table::Tinted;
        let amount = tint[0] as f64 / 256.0;
        for c in (0..672).step_by(3) {
            let light = (self.base[c] as f64 + self.base[c + 1] as f64) / 2.0;
            for k in 0..3 {
                let own = self.base[c + k] as f64 * (1.0 - amount);
                self.tinted[c + k] = (own + tint[k + 1] as f64 / 256.0 * light * amount) as i32 as u8;
            }
        }
        if keep_background {
            self.tinted[192..240].copy_from_slice(&self.base[192..240]);
        }
        if keep_low {
            self.tinted[..48].copy_from_slice(&self.base[..48]);
            self.tinted[672..768].copy_from_slice(&self.base[240..336]);
        } else {
            self.tinted.copy_within(240..336, 672);
        }
    }
}
