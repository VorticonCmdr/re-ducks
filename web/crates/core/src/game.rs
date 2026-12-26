//! The state of the game: the global variables of the original, under their names where it helps.
use crate::egg::{self, fatal_error, Action, Animation, Demo, Eggs, Frame, ALL};
use crate::host::Shared;
use crate::image::{Image, Solid};
use crate::menu::Menu;
use crate::shell::{DataFile, Episode, Score};
use crate::palette::Palette;
use crate::rng::Rng;
use crate::text::Font;
use crate::things::{Id, List, Shot, Spark};
use crate::trace::Trace;
use crate::video::{Scroll, Video, View};
use std::cell::RefCell;
use std::rc::Rc;

/// Stands behind the last picture of an action
pub const END: u16 = 999;

/// What the page has to do for the ears
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sound {
    /// `play_sample()`: number and index. Index 1 plays beside the others, 4 repeats.
    Play(i16, i16),
    /// `loop_sample()`: number, volume up to 32, data file or ALL
    Loop(u8, u8, u8),
    /// `stop_loop()`
    StopLoop,
    /// `load_ambient()`: number, volume, data file
    LoadAmbient(u8, u8, u8),
    /// `play_ambient()`: a random number that chooses one of the loaded ones
    Ambient(i16),
    /// `free_samples()`: stop all, forget the ambient ones
    Free,
    /// Samples per second
    Rate(u16),
}

#[derive(Default)]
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

    pub bounce_step: i32,
    pub fade: i32,
    pub fade_dir: i32,
    pub fade_from: i32,
    pub blinking: bool,
    pub flashing: bool,
    pub flash_time: i32,
    pub walk_time: u8,
    pub walk_frame: u8,

    // input
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub button_run: bool,
    pub button_use: bool,
    pub button_next: bool,
    pub button_any: bool,
    pub button_held: bool,
    /// Buttons for walk, tool change and use: 0 left, 1 right, 2 middle
    pub buttons: [u8; 3],
    pub key: u16,

    // options
    pub options: [u8; 6],
    /// 0 to 31 each
    pub levels: [u8; 3],
    pub cheats: [bool; 10],

    // the level
    pub ducks: List,
    pub extras: List,
    pub tools: List,
    pub dropped: List,
    pub pointer: List,
    pub signs: List,
    pub panel: List,
    pub sparks: Vec<Spark>,
    pub spark_max: usize,
    pub extra_sparks: usize,
    pub solids: Vec<Solid>,
    pub holes: Vec<Frame>,
    pub hole_anim: u8,
    pub game_view: View,
    pub messages: [Image; 3],
    pub message_views: [View; 3],
    pub message_time: [u8; 3],
    pub level_name: Vec<u8>,
    pub flags: [bool; 7],
    pub tint: [u8; 4],
    pub back_speed: i8,
    pub music: u8,
    pub bonus_level: u8,
    pub level: i16,
    pub level_set: u8,
    pub lives: i16,
    pub score: i16,
    pub seed: u16,
    pub smooth: u8,
    pub tool_ids: Vec<i16>,
    pub tool_count: u8,
    pub tool_index: u8,
    /// Keeps its value once a level is decided, so a last change counts again at every step
    pub old_tool_index: u8,
    pub tool: i16,
    pub panel_time: u8,
    pub digger: i16,
    pub digging: bool,
    pub tool_flying: bool,
    pub shot_steps: i32,
    pub shot_fall: i32,
    pub shot_left: Shot,
    pub shot_right: Shot,
    pub left_was_on: bool,
    pub right_was_on: bool,
    pub sinks: u8,
    pub near_thing: Option<(Id, usize)>,
    pub near_index: i16,
    pub picked: bool,
    pub warp_x: i32,
    pub warp_y: i32,
    pub homes: u8,
    /// Ducks that must get home
    pub needed: i16,
    pub ducks_left: u16,
    pub ducks_right: bool,
    pub time_unit: i16,
    pub time_left: u16,
    pub fuse: u16,
    pub bonus_time: i16,
    pub combo_time: i16,
    pub ticks: i16,
    /// 0 going on, 1 just won, 2 won, 3 lost
    pub level_state: i16,
    pub all_dead: bool,
    pub home_lost: bool,
    pub in_bonus: bool,
    pub was_bonus: bool,
    pub return_level: i16,

    // the menus
    pub menus: Vec<Menu>,
    /// The visible one
    pub menu: usize,
    pub menu_top: i32,
    pub big_font: Vec<Frame>,
    pub pulse_step: u8,
    pub playing: bool,
    /// Without a sound card there is no menu for sound
    pub sound_on_card: bool,
    /// Write the settings and scores at every menu, not only at the end: web pages are often just closed
    pub autosave: bool,
    /// Things of a scene: a slider, the guide, the farewell
    pub scene: List,
    pub scores_next: bool,

    // the whole game
    pub data_files: Vec<DataFile>,
    pub episodes: Vec<Episode>,
    pub help_texts: Vec<Episode>,
    pub demos: Vec<Episode>,
    pub free_levels: u8,
    pub new_level: bool,
    pub next_life: i16,
    pub totals: [i16; 5],
    pub registered: bool,
    pub owner: Vec<u8>,
    pub owner_code: u16,
    pub game_id: u16,
    pub last_game_id: u16,
    pub scores: Vec<Score>,
    /// The cheat that writes down what a player does: name and content of the file
    pub log: Option<(String, String)>,
    pub logged_dx: i8,

    pub demo: Option<Demo>,
    pub demo_dir: i8,

    /// For searches: draws one plane without the world, and publishes nothing
    pub quick: bool,
    /// The lists of the level are no longer valid; only the trace asks
    pub freed: bool,
    /// Shared with the test that reads it
    pub trace: Option<Rc<RefCell<Trace>>>,
}

/// Places in `options`; 2 is not used
pub const SOUND: usize = 0;
pub const GORE: usize = 1;
pub const SMOOTH_SCROLL: usize = 3;
pub const PULSING: usize = 4;
pub const WIDE: usize = 5;
/// Places in `levels`
pub const VOLUME: usize = 0;
pub const SPEED: usize = 1;
pub const BRIGHTNESS: usize = 2;

impl Game {
    pub fn new(host: Shared, eggs: Eggs, wide: bool) -> Game {
        let mut g = Game {
            host,
            eggs,
            video: Video::new(wide),
            options: [1, 1, 0, 1, 1, wide as u8],
            levels: [12, 29, 16],
            free_levels: 20,
            buttons: [1, 2, 0],
            ducks_right: true,
            messages: std::array::from_fn(|_| Image::new(316, 15)),
            pointer: List::new(1),
            ..Game::default()
        };
        g.pointer.add(0, 0, 20, 5);
        g.load_all_texts();
        match g.eggs.find(b'F', 0, ALL) {
            Some(mut r) => g.font.load(&egg::font(&mut r)),
            None => fatal_error("Can't find font", ""),
        }
        g.sprites = g.load_anim(0, b'S', ALL);
        g.load_actions();
        g.build_index();
        g.build_menus();
        g
    }

    pub fn option(&self, number: usize) -> bool {
        self.options[number] != 0
    }

    pub async fn flip_page(&mut self) {
        self.trace_line();
        if !self.quick {
            self.host.borrow_mut().publish(&self.video, self.levels[SPEED]);
        }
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
        if self.option(SOUND) {
            if let Some(t) = &mut self.trace {
                t.borrow_mut().sounds.push((number, index));
            }
            self.sound(Sound::Play(number, index));
        }
    }

    pub fn sound(&mut self, what: Sound) {
        if self.sound_on_card || !matches!(what, Sound::Rate(_)) {
            if let Some(t) = &mut self.trace {
                t.borrow_mut().heard.push(match what {
                    Sound::Play(n, index) => format!("{n}:{index}"),
                    Sound::Loop(n, volume, set) => format!("L{n}:{volume}:{set}"),
                    Sound::StopLoop => "S".into(),
                    Sound::LoadAmbient(n, volume, _) => format!("A{n}:{volume}"),
                    Sound::Ambient(_) => "W".into(),
                    Sound::Free => "F".into(),
                    Sound::Rate(r) => format!("H{r}"),
                });
            }
        }
        self.host.borrow_mut().sounds.push(what);
    }

    /// The mouse and at most one key
    pub fn read_input(&mut self, width: i32, height: i32) {
        let (dx, dy, pressed, released, key) = self.host.borrow_mut().input.take();
        let [run, next, using] = self.buttons.map(|b| b as usize);
        if pressed[run] {
            self.button_run = true;
        }
        if released[run] {
            self.button_run = false;
        }
        self.button_next = pressed[next];
        self.button_use = pressed[using];
        self.button_any = pressed.contains(&true);
        if self.button_any {
            self.button_held = true;
        }
        if released.contains(&true) {
            self.button_held = false;
        }
        self.mouse_x = (self.mouse_x + dx).clamp(0, width - 1);
        self.mouse_y = (self.mouse_y + dy).clamp(0, height - 1);
        self.key = if key == b'=' as u16 { b'+' as u16 } else { key };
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

    /// `load_part()`: a picture without its colour 0 into another picture
    pub fn load_part(&mut self, image: &mut Image, kind: u8, number: u8, color: u8, row: i32, set: u8) -> bool {
        let Some(mut r) = self.eggs.find(kind, number, set) else { return false };
        let p = egg::picture(&mut r);
        self.palette.load(color, &p.palette);
        image.draw_picture(&p, color, false, row, false);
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
        self.palette.init_flash(self.levels[BRIGHTNESS]);
    }

    /// Once per picture: fading, lightning, and the moving background
    pub fn update_colors(&mut self, always: bool) {
        if self.fade_dir != 0 {
            if self.fade == 0 {
                if self.fade_dir == -1 {
                    self.fade_dir = 0;
                } else {
                    self.palette.adjust(self.levels[BRIGHTNESS]);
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
