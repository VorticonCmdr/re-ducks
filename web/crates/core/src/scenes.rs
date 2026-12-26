//! Pictures and texts between the levels.
use crate::egg::{self, fatal_error, ALL};
use crate::game::Game;
use crate::image::Image;
use crate::palette::Table;

impl Game {
    /// Until a key is hit, or for some time
    pub async fn show_image(&mut self, image: &Image, time: u16) {
        let step = (time > 0) as u16;
        let mut time = time.wrapping_add(1);
        self.fade_dir = 1;
        self.fade_from = 0;
        self.palette.adjust(self.brightness);
        loop {
            self.read_input(320, 200);
            if time == 0 || self.key != 0 || self.button_any {
                self.fade_dir = -1;
            }
            time = time.wrapping_sub(step);
            let view = self.video.center_view;
            for p in 0..4 {
                self.video.plane = p;
                self.video.draw_image(image, &view, 0);
            }
            self.flip_page().await;
            self.update_colors(false);
            if self.fade == 0 {
                break;
            }
        }
    }

    pub async fn show_picture(&mut self, kind: u8, number: u8, time: u16, set: u8) {
        self.palette.choose(Table::Own);
        self.video.clear_screen();
        if let Some(image) = self.load_image(kind, number, 0, true, set) {
            self.show_image(&image, time).await;
        }
        self.palette.choose(Table::Base);
    }

    pub async fn show_text_page(&mut self, number: u8, kind: u8, set: u8) {
        self.video.clear_screen();
        self.palette.choose(Table::Own);
        let save = self.font.colors[2];
        if let Some(mut image) = self.load_image(b'M', 7, 0, true, ALL) {
            let Some(mut r) = self.eggs.find(kind, number, set) else {
                fatal_error("Can't find text section", &format!("{} {number}", kind as char))
            };
            self.font.draw_text_block(&mut image, &egg::texts(&mut r), 0, 270);
            self.show_image(&image, 0).await;
        }
        self.font.colors[2] = save;
        self.palette.choose(Table::Base);
    }

    /// All 256 colours, for a look at the palette
    pub async fn show_palette(&mut self) {
        let mut image = Image::new(320, 200);
        for i in 0..256 {
            let (x, y) = (i % 16 * 10, i / 16 * 10);
            image.fill_box(x, y, x + 10, y + 10, i as u8);
        }
        let view = self.video.center_view;
        for p in 0..4 {
            self.video.plane = p;
            self.video.draw_image(&image, &view, 0);
        }
        self.flip_page().await;
        self.wait_key().await;
    }

    /// `getch()`: the picture stays until a key is hit
    pub async fn wait_key(&mut self) -> u16 {
        loop {
            if let Some(key) = self.host.borrow_mut().input.keys.pop_front() {
                return key;
            }
            self.host.borrow_mut().publish(&self.video, self.speed_level);
            crate::host::next_picture().await;
        }
    }
}
