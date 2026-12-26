//! The end of the game, scene by scene.
use crate::egg::{Frame, ALL};
use crate::game::{Game, Sound, BRIGHTNESS};
use crate::image::Image;
use crate::things::{Id, List};
use crate::video::{Video, View};

impl Game {
    fn show_colors(&mut self) {
        self.palette.adjust(self.levels[BRIGHTNESS]);
        self.video.set_palette(&self.palette.bright);
    }

    /// All four planes of a picture that covers 320 x 200
    pub fn draw_centered(&mut self, image: &Image) {
        let view = self.video.center_view;
        for p in 0..4 {
            self.video.plane = p;
            self.video.draw_image(image, &view, 0);
        }
    }

    pub async fn show_launch(&mut self) {
        self.video.clear_screen();
        let Some(image) = self.load_image(b'M', 50, 0, true, ALL) else { return };
        let flyer = self.load_anim(50, b'S', ALL);
        self.video.clear_screen();
        self.show_colors();
        self.play_effect(12, 10000);
        let (mut x, mut y, mut dx, mut dy) = (2940, 2050, 16, 8);
        let mut frame = 0;
        let (mut slowing, mut opening, mut waiting) = (false, false, true);
        while y < 2800 {
            let view = self.video.center_view;
            for p in 0..4 {
                self.video.plane = p;
                self.video.draw_image(&image, &view, 0);
                self.video.draw_frame(&flyer[frame], x >> 3, (y >> 3) - 50, &view, 0);
            }
            if opening {
                frame += 1;
                dy += 2;
                opening = frame != 6;
            }
            if slowing {
                dx = (dx - 1).max(0);
                dy -= 1;
            }
            x -= dx;
            y -= dy;
            if waiting && x < 800 {
                self.play_effect(100, 10000);
                (opening, slowing, waiting) = (true, true, false);
            }
            self.flip_page().await;
        }
    }

    pub async fn show_still(&mut self) {
        let Some(image) = self.load_image(b'M', 54, 0, false, ALL) else { return };
        self.video.clear_screen();
        self.palette.adjust(self.levels[BRIGHTNESS]);
        for page in 0..2 {
            self.draw_centered(&image);
            self.flip_page().await;
            if page == 0 {
                self.video.set_palette(&self.palette.bright);
            }
        }
        self.wait_frames(150).await;
    }

    fn fade_from_white(&mut self) {
        self.fade += self.fade_dir;
        self.palette.adjust(self.levels[BRIGHTNESS]);
        if self.fade >= 15 {
            self.video.set_palette(&self.palette.bright);
            self.fade_dir = 0;
        } else {
            for (to, &c) in self.video.dac.iter_mut().zip(&self.palette.bright) {
                *to = ((c as i32 * self.fade >> 6) + ((15 - self.fade) << 2)) as u8 & 63;
            }
        }
    }

    pub async fn show_flashes(&mut self) {
        for number in 58..=60 {
            let Some(image) = self.load_image(b'M', number, 0, false, ALL) else { continue };
            self.video.clear_screen();
            self.video.dac[..765].fill(63);
            self.play_effect(104, 1);
            self.fade = 0;
            self.fade_dir = 1;
            for _ in 0..2 {
                self.draw_centered(&image);
                self.flip_page().await;
            }
            for _ in 0..150 {
                self.flip_page().await;
                self.fade_from_white();
            }
        }
    }

    /// The second picture rolls up over the first one
    pub async fn show_curtain(&mut self) {
        let mut image = Image::new(320, 200);
        let top = self.video.center_view.top;
        self.video.clear_screen();
        if self.load_part(&mut image, b'M', 55, 0, 10, ALL) {
            self.show_colors();
            for _ in 0..2 {
                self.draw_centered(&image);
                self.flip_page().await;
            }
            self.wait_frames(30).await;
        }
        if self.load_part(&mut image, b'M', 56, 24, 13, ALL) {
            self.show_colors();
            self.play_effect(103, 4);
            for y in (11..=198).rev() {
                let view = View::new(top + y, top + y + 2, top, top + 320);
                for p in 0..4 {
                    self.video.plane = p;
                    self.video.draw_image(&image, &view, y);
                }
                self.flip_page().await;
            }
            self.sound(Sound::StopLoop);
            self.play_effect(102, 1);
            self.wait_frames(50).await;
        }
        if self.load_part(&mut image, b'M', 57, 24, 13, ALL) {
            self.play_effect(13, 1);
            for page in 0..2 {
                self.draw_centered(&image);
                self.flip_page().await;
                if page == 0 {
                    self.show_colors();
                }
            }
            self.wait_frames(150).await;
        }
        self.flip_page().await;
    }

    pub async fn show_shore(&mut self) {
        let top = self.video.center_view.top;
        let above = View::new(top, top + 149, top, top + 320);
        let below = View::new(top + 149, top + 171, top, top + 320);
        let Some(sky) = self.load_image(b'M', 51, 0, true, ALL) else { return };
        let Some(water) = self.load_image(b'M', 52, 0, true, ALL) else { return };
        let anim = self.load_anim(52, b'S', ALL);
        self.video.clear_screen();
        self.show_colors();
        let center = self.video.center_view;
        // A duck in the air falls, its reflection comes up to meet it.
        fn diver(v: &mut Video, anim: &[Frame], x: i32, y: i32, above: &View, below: &View) {
            if y < 154 {
                v.draw_frame(&anim[2], x, y, above, 0);
                v.draw_frame(&anim[3], x, y - 149, below, 0);
            } else {
                let center = v.center_view;
                v.draw_frame(&anim[3], x, 154, &center, 0);
            }
        }
        for step in 0..255i32 {
            let v = &mut self.video;
            for p in 0..4 {
                v.plane = p;
                v.draw_pattern(&sky, &above, 0, 3);
                v.draw_pattern(&water, &below, step as u8, 31);
                for (frame, x) in [(0, 256), (4, 400), (1, 600), (4, 760), (0, 706)] {
                    v.draw_frame(&anim[frame], (x - step) >> 1, 148, &above, 0);
                }
                let y = if step < 48 { step + 100 } else { 148 };
                v.draw_frame(&anim[4], (530 - step) >> 1, y, &above, 0);
                v.draw_frame(&anim[2], 550 - step, (step << 1) - 400, &center, 0);
                diver(v, &anim, 220 - step, step << 1, &above, &below);
                diver(v, &anim, 400 - step, (step << 1) - 40, &above, &below);
                v.draw_frame(&anim[3], 330 - step, 154, &center, 0);
                v.draw_frame(&anim[3], 80 - step, 154, &center, 0);
                let swimmer = [5, 5, 6, 6, 7, 7, 6, 6][step as usize & 7];
                v.draw_frame(&anim[swimmer], 470 - step, 154, &center, 0);
                let sleeper = [5, 5, 5, 5, 5, 6, 6, 6, 7, 7, 7, 7, 7, 6, 6, 6][step as usize & 15];
                v.draw_frame(&anim[sleeper], 490 - step, 154, &center, 0);
            }
            self.flip_page().await;
        }
        self.flip_page().await;
    }

    pub async fn show_farewell(&mut self) {
        self.video.clear_screen();
        self.fade = 15;
        self.fade_dir = 0;
        (0..240).for_each(|i| self.palette.clear_color(i));
        let Some(mut image) = self.load_image(b'M', 50, 240, true, ALL) else { return };
        self.show_colors();
        self.scene = List::new(1);
        self.scene.add(250, 128, 57, 5);
        self.scene.items[0].dx = -1;
        image.paste_frame(250, 130, &self.sprites[self.frame(5, 0) as usize]);
        image.fill_box(0, 128, 320, 200, 0);
        image.fill_box(0, 80, 50, 128, 0);
        image.fill_box(0, 75, 53, 80, 0);
        while self.fade != 0 {
            let view = self.video.center_view;
            for p in 0..4 {
                self.video.plane = p;
                self.video.draw_image(&image, &view, 0);
                self.draw_list(Id::Scene, view, 0);
            }
            self.flip_page().await;
            self.animate(Id::Scene);
            self.scene.items[0].x -= 1;
            match self.scene.items[0].x {
                120 => self.fade_dir = -1,
                220 => self.play_effect(24, 1),
                _ => (),
            }
            self.update_colors(false);
        }
    }
}
