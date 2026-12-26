//! The small font, and the large letters of the menus.
use crate::egg::{Frame, Shape};
use crate::image::Image;

#[derive(Default, Clone)]
struct Letter {
    width: i32,
    height: i32,
    data: Vec<u8>,
}

pub struct Font {
    letters: Vec<Letter>,
    /// The original has only two of these and uses the unused letter 0 behind them as the third.
    pub colors: [u8; 3],
}

impl Default for Font {
    fn default() -> Self {
        Font { letters: vec![Letter::default(); 256], colors: [0x5b, 0x6f, 0] }
    }
}

impl Font {
    /// `load_font()`
    pub fn load(&mut self, shapes: &[Shape]) {
        self.letters = vec![Letter::default(); 256];
        self.colors[2] = 0;
        for s in shapes {
            for &c in &s.letters {
                self.letters[c as usize] =
                    Letter { width: s.width as i32, height: s.height as i32, data: s.data.clone() };
            }
        }
    }

    pub fn text_width(&self, s: &[u8]) -> i32 {
        1 + s.iter().map(|&c| self.letters[c as usize].width - 1).sum::<i32>()
    }

    pub fn draw_text(&self, image: &mut Image, s: &[u8], mut x: i32, y: i32) {
        for &c in s {
            let letter = &self.letters[c as usize];
            for (i, &color) in letter.data.iter().enumerate() {
                if color != 0 {
                    let i = i as i32;
                    let color = self.colors.get(color as usize).copied().unwrap_or(0);
                    image.set(x + i / letter.height, y + i % letter.height, color);
                }
            }
            x += if letter.width != 0 { letter.width - 1 } else { 1 };
        }
    }

    pub fn center_text(&self, s: &[u8]) -> i32 {
        (320 - self.text_width(s)) >> 1
    }

    /// `draw_text_block()`: texts of the data file in the middle of a picture, broken into lines.
    /// A digit at the start of a text is its colour, added to `color`.
    pub fn draw_text_block(&mut self, image: &mut Image, texts: &[Vec<u8>], color: u8, width: i32) {
        self.colors[2] = 0;
        let mut own = 0u8;
        let mut lines: Vec<(&[u8], u8)> = vec![];
        for s in texts {
            let mut rest = &s[..];
            if let Some(digit @ b'0'..=b'9') = s.first() {
                own = digit - b'0';
                rest = &rest[1..];
            }
            while self.text_width(rest) > width {
                // The last space that still fits. A word wider than the page would hang the original.
                let fits = |k: &usize| self.text_width(&rest[..*k]) <= width;
                let spaces = (0..rest.len()).filter(|&k| rest[k] == b' ');
                let Some(space) = spaces.take_while(fits).last() else { break };
                lines.push((&rest[..space], own.wrapping_add(color)));
                rest = &rest[space + 1..];
            }
            lines.push((rest, own.wrapping_add(color)));
        }
        lines.truncate(30);
        let mut y = (200 - lines.len() as i32 * 9) >> 1;
        for (s, color) in lines {
            self.colors[1] = color;
            self.draw_text(image, s, 160 - (self.text_width(s) >> 1), y);
            y += 9;
        }
    }
}

/// `init_char_index()`: which frame of the menu font shows a character
pub fn char_index(c: u8) -> usize {
    match c {
        b'0' => 14,
        _ => b"ABCDEFGHIJKLMNOPQRSTUVWXYZ/?:-_ !'123,987465`.x".iter().rposition(|&x| x == c).unwrap_or(27),
    }
}

/// `draw_big_text()`: one line in the middle, `y` is its foot
pub fn draw_big_text(image: &mut Image, s: &[u8], letters: &[Frame], y: i32, shade: u8, tight: u8) {
    let tight = tight.wrapping_sub(1) as i32;
    let step = |c: u8| {
        let f = &letters[char_index(c)];
        ((f.width - f.ox) << 2) - tight
    };
    image.fill_box(0, y - 18, image.width, y + 6, 0);
    let width: i32 = s.iter().map(|&c| step(c)).sum();
    let mut x = ((image.width + 4 - (width >> 2)) << 1) - (tight >> 1);
    for &c in s {
        image.paste_shaded(x >> 2, y, &letters[char_index(c)], shade << 4);
        x += step(c);
    }
}
