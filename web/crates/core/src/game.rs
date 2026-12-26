//! The state of the game: the global variables of the original, under their names where it helps.
use crate::egg::{self, fatal_error, Action, Animation, Eggs, Frame, ALL};
use crate::host::Shared;
use crate::image::Image;
use crate::palette::Palette;
use crate::rng::Rng;
use crate::text::Font;
use crate::video::{Scroll, Video};

/// Sprites and the numbers of colours that end an animation
pub const END: u16 = 999;

pub struct Game {
    pub host: Shared,
    pub eggs: Eggs,
    pub video: Video,
    pub palette: Palette,
    pub rng: Rng,
    pub font: Font,
    pub sprites: Vec<Frame>,
    pub actions: Vec<Action>,
    pub tool_names: Vec<Vec<u8>>,
    /// `text` and `text2`: the lines of the menus
    pub text: Vec<Vec<u8>>,
    pub text2: Vec<Vec<u8>>,
    pub cheat_words: Vec<Vec<u8>>,
    pub world: Image,
    pub background: Image,
    pub scroll: Scroll,

    /// 0 to 31
    pub speed_level: u8,
    pub brightness: u8,
    pub sound_wanted: bool,

    pub bounce_step: i32,
    pub fade: i32,
    pub fade_dir: i32,
    pub fade_from: i32,
    pub blinking: bool,
    pub flashing: bool,
    pub flash_time: i32,
    pub walk_time: u8,
    pub walk_frame: u8,
}

impl Game {
    pub fn new(host: Shared, eggs: Eggs, wide: bool) -> Game {
        let mut g = Game {
            host,
            eggs,
            video: Video::new(wide),
            palette: Palette::default(),
            rng: Rng::default(),
            font: Font::default(),
            sprites: vec![],
            actions: vec![],
            tool_names: vec![],
            text: vec![],
            text2: vec![],
            cheat_words: vec![],
            world: Image::default(),
            background: Image::default(),
            scroll: Scroll::default(),
            speed_level: 29,
            brightness: 16,
            sound_wanted: true,
            bounce_step: 0,
            fade: 0,
            fade_dir: 0,
            fade_from: 0,
            blinking: false,
            flashing: false,
            flash_time: 0,
            walk_time: 0,
            walk_frame: 0,
        };
        g.load_all_texts();
        match g.eggs.find(b'F', 0, ALL) {
            Some(mut r) => g.font.load(&egg::font(&mut r)),
            None => fatal_error("Can't find font", ""),
        }
        g.sprites = g.load_anim(0, b'S', ALL);
        g.load_actions();
        g
    }

    pub async fn flip_page(&mut self) {
        self.host.borrow_mut().publish(&self.video, self.speed_level);
        crate::host::next_picture().await;
        self.video.swap_pages();
        self.bounce_step = (self.bounce_step + 1) % 10;
    }

    pub async fn wait_frames(&mut self, count: i32) {
        for _ in 0..count {
            self.flip_page().await;
        }
    }

    pub fn play_effect(&mut self, number: i16, index: i16) {
        if self.sound_wanted {
            self.host.borrow_mut().sounds.push((number, index));
        }
    }

    fn load_texts(&self, number: u8, complaint: &str, set: u8) -> Vec<Vec<u8>> {
        match self.eggs.find(b'H', number, set) {
            Some(mut r) => egg::texts(&mut r),
            None => fatal_error(complaint, ""),
        }
    }

    fn load_all_texts(&mut self) {
        self.tool_names = self.load_texts(255, "Can't find tool names", ALL);
        self.text = self.load_texts(253, "No menu text", ALL);
        self.text2 = self.load_texts(251, "No v1.2 extended text", ALL);
        self.cheat_words = self.load_texts(254, "No cheats section", 0);
        if self.text.len() != 83 {
            fatal_error("Incorrect number of lines in menu text slice", "");
        }
        if self.text2.len() != 15 {
            fatal_error("Incorrect number of lines in extended text slice", "");
        }
        if self.cheat_words.len() != 10 {
            fatal_error("Incorrect number of cheats", "");
        }
    }

    fn load_actions(&mut self) {
        let Some(mut r) = self.eggs.find(b'G', 0, ALL) else { fatal_error("No animation data", "") };
        self.actions = egg::actions(&mut r);
        if self.actions.len() > 111 {
            fatal_error("Too many animations", "");
        }
        for a in &mut self.actions {
            a.frames.push(END);
        }
    }

    /// Any file comes first, then `set`, as in the original
    pub fn load_anim(&mut self, number: u8, kind: u8, set: u8) -> Vec<Frame> {
        let found = self.eggs.find(kind, number, ALL).or_else(|| self.eggs.find(kind, number, set));
        let Some(mut r) = found else { fatal_error("Can't find animations", "") };
        let Animation { frames, first_color, palette } = egg::animation(&mut r);
        self.palette.load(first_color, &palette);
        frames
    }

    pub fn load_image(&mut self, kind: u8, number: u8, color: u8, shift_all: bool, set: u8) -> Option<Image> {
        let p = egg::picture(&mut self.eggs.find(kind, number, set)?);
        self.palette.load(color, &p.palette);
        let mut image = Image::new(p.width as i32, p.height as i32);
        image.draw_picture(&p, color, shift_all, 0, true);
        Some(image)
    }

    /// `load_part()`: a picture without its colour 0 into the world
    pub fn load_part(&mut self, kind: u8, number: u8, color: u8, row: i32, set: u8) -> bool {
        let Some(mut r) = self.eggs.find(kind, number, set) else { return false };
        let p = egg::picture(&mut r);
        self.palette.load(color, &p.palette);
        self.world.draw_picture(&p, color, false, row, false);
        true
    }

    pub fn load_background(&mut self, number: u8, set: u8) {
        let image = self.load_image(b'B', number, 64, true, set);
        let Some(image) = image.or_else(|| self.load_image(b'B', number, 64, true, 0)) else {
            fatal_error("Can't load background image", "")
        };
        self.scroll.mask_x = image.width as u16 - 1;
        self.scroll.mask_y = image.height as u16 - 1;
        self.background = image;
        self.palette.init_flash(self.brightness);
    }

    /// Once per picture: fading, lightning, and the moving background
    pub fn update_colors(&mut self, always: bool) {
        if self.fade_dir != 0 {
            if self.fade == 0 {
                if self.fade_dir == -1 {
                    self.fade_dir = 0;
                } else {
                    self.palette.adjust(self.brightness);
                }
            }
            self.fade += self.fade_dir;
            if self.fade >= 15 {
                self.video.set_palette(&self.palette.bright);
                self.fade_dir = 0;
            } else {
                for i in self.fade_from as usize * 3..768 {
                    self.video.dac[i] = ((self.palette.bright[i] as i32 * self.fade) >> 6) as u8 & 63;
                }
                if self.fade <= 0 {
                    self.fade = 0;
                    self.fade_dir = 0;
                }
            }
        } else if self.blinking && self.fade != 0 {
            if self.flash_time != 0 {
                self.flash_time -= 1;
            } else {
                self.flashing = !self.flashing;
                for i in 0..48 {
                    let c = if self.flashing { self.palette.flash[i] } else { self.palette.bright[192 + i] };
                    self.video.dac[192 + i] = c >> 2;
                }
                if self.flashing {
                    self.flash_time = (self.rng.rand() as i32 & 1) + 2;
                    self.play_effect(21, 1);
                } else {
                    self.flash_time = (self.rng.rand() as i32 & 255) + 5;
                }
            }
        } else if always {
            self.video.set_palette(&self.palette.bright);
        }
        self.walk_time += 1;
        if self.walk_time == 2 {
            self.walk_frame = (self.walk_frame + 1) & 3;
            self.walk_time = 0;
        }
        let s = &mut self.scroll;
        s.y = s.y.wrapping_add(s.dy) & s.mask_y as u8;
        s.x = s.x.wrapping_add(s.dx) & s.mask_x as u8;
        s.wave_start = s.wave_start.wrapping_add(1);
        s.wave_start = s.wave_start.wrapping_add(s.dy.wrapping_mul(s.wave_speed));
    }
}
