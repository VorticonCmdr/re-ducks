//! The menus, and typing into them.
use crate::egg::ALL;
use crate::game::{Game, BRIGHTNESS, PULSING, WIDE};
use crate::image::Image;
use crate::palette::Table;
use crate::shell::Episode;
use crate::text::draw_big_text;
use crate::things::{Id, List};

/// Numbers in `menus`. More pages of long lists and menus for a moment come behind them.
pub const MAIN: usize = 0;
pub const GAME: usize = 1;
const OPTIONS: usize = 2;
const QUIT: usize = 3;
const VIDEO: usize = 4;
const EPISODES: usize = 5;
const SOUND: usize = 6;
pub const DISPLAY: usize = 7;
pub const CONTROL: usize = 8;
const SAVE: usize = 9;
/// What an idle main menu goes on with
const IDLE: usize = 10;
const HELP: usize = 11;
const BUTTONS: usize = 12;
const END: usize = 13;
const DEMOS: usize = 14;
const COUNT: usize = 15;

const NONE: u8 = 255;
const PULSE: [u8; 16] = [16, 16, 17, 19, 23, 27, 29, 30, 30, 30, 29, 27, 23, 19, 17, 16];

/// What happens when an item is chosen
pub mod kind {
    pub const TITLE: i16 = 0;
    pub const EPISODE: i16 = 1;
    pub const PLAY: i16 = 2;
    pub const END_GAME: i16 = 3;
    pub const QUIT: i16 = 4;
    pub const SAVE_GAME: i16 = 5;
    pub const LOAD_GAME: i16 = 6;
    pub const HELP: i16 = 7;
    pub const SAVE_TO: i16 = 8;
    pub const LOAD_FROM: i16 = 9;
    pub const IDLE: i16 = 10;
    pub const TYPE: i16 = 11;
    pub const NARROW: i16 = 12;
    pub const WIDE: i16 = 13;
    pub const ENTER_CODE: i16 = 14;
    pub const CANCEL: i16 = 15;
    pub const OPTION: i16 = 16;
    pub const LEVEL: i16 = 17;
    pub const MENU: i16 = 18;
    pub const BUTTON: i16 = 19;
    pub const BUTTONS_DONE: i16 = 20;
    pub const DEMO: i16 = 21;
}

/// When an item can be chosen
#[derive(Clone, Copy, PartialEq)]
pub enum When {
    Always,
    Never,
    Playing,
    WithSound,
}
use When::*;

#[derive(Clone)]
pub struct Item {
    pub text: Vec<u8>,
    pub next: usize,
    pub kind: i16,
    /// Where the state of a setting begins
    column: usize,
    pub number: u8,
    enabled: When,
}

#[derive(Clone, Default)]
pub struct Menu {
    pub items: Vec<Item>,
    pub back: u8,
}

impl Game {
    fn add_item(&mut self, m: usize, text: &[u8], next: usize, kind: i16, enabled: When, number: u8) {
        if self.menus[m].items.len() >= 7 {
            return;
        }
        let longest = |lines: &[Vec<u8>]| lines.iter().map(|l| l.len()).max().unwrap_or(0);
        let state = if kind == kind::OPTION { longest(&self.text[81..83]) } else { longest(&self.text2[6..9]) };
        let mut item = Item { text: text.to_vec(), next, kind, column: text.len().saturating_sub(state), number, enabled };
        self.set_item_text(&mut item);
        self.menus[m].items.push(item);
    }

    pub fn add_command(&mut self, m: usize, text: &[u8], kind: i16, enabled: When, number: u8) {
        self.add_item(m, text, 0, kind, enabled, number);
    }

    fn add_title(&mut self, m: usize, text: &[u8]) {
        self.add_item(m, text, 0, kind::TITLE, Never, 0);
    }

    fn add_menu(&mut self, m: usize, text: &[u8], next: usize, enabled: When) {
        self.add_item(m, text, next, kind::MENU, enabled, 0);
    }

    /// Write the state of a setting behind its name
    fn set_item_text(&self, item: &mut Item) {
        let state = match item.kind {
            kind::OPTION => &self.text[if self.option(item.number as usize) { 81 } else { 82 }],
            kind::BUTTON => &self.text2[self.buttons[item.number as usize] as usize + 6],
            _ => return,
        };
        item.text.truncate(item.column);
        item.text.extend(state);
    }

    /// A menu that is there for a moment only: `drop_menu()` takes it away
    pub fn new_menu(&mut self, title: &[u8], back: u8) -> usize {
        self.menus.push(Menu { items: vec![], back });
        self.add_title(self.menus.len() - 1, title);
        self.menus.len() - 1
    }

    pub fn drop_menu(&mut self) {
        self.menus.pop();
    }

    /// A list of names, in as many menus as it takes
    fn add_names(&mut self, mut m: usize, names: &[Episode], kind: i16, title: &[u8], back: usize) {
        let count = names.len() as i32;
        let mut fresh = true;
        for i in 0..=count {
            if fresh {
                self.menus[m] = Menu { items: vec![], back: 3 };
                self.add_title(m, title);
            }
            fresh = i < count - 2 && self.menus[m].items.len() == 4;
            if i != count {
                self.add_command(m, &names[i as usize].name, kind, Always, i as u8);
            }
            let more = self.menus.len();
            if fresh {
                self.menus.push(Menu::default());
                self.add_menu(m, &self.text[32].clone(), more, Always);
            }
            if fresh || i == count {
                self.add_menu(m, &self.text[33].clone(), back, Always);
            }
            if fresh {
                m = more;
            }
        }
    }

    pub fn build_menus(&mut self) {
        self.menus = vec![Menu { items: vec![], back: 3 }; COUNT];
        let (t, u) = (self.text.clone(), self.text2.clone());
        let (episodes, help, demos) = (self.episodes.clone(), self.help_texts.clone(), self.demos.clone());
        self.add_names(EPISODES, &episodes, kind::EPISODE, &t[31], GAME);
        self.add_names(HELP, &help, kind::HELP, &t[9], MAIN);
        self.add_names(DEMOS, &demos, kind::DEMO, &u[13], MAIN);
        self.add_command(IDLE, b"", kind::IDLE, Always, 0);
        self.add_menu(IDLE, b"", DEMOS, Always);

        self.add_menu(MAIN, &t[2], GAME, Always);
        self.add_menu(MAIN, &t[8], OPTIONS, Always);
        self.add_menu(MAIN, &t[9], HELP, Always);
        self.add_menu(MAIN, &t[10], QUIT, Always);
        self.menus[MAIN].back = 0;

        self.add_menu(GAME, &t[4], EPISODES, Always);
        self.add_menu(GAME, &t[11], SAVE, Always);
        self.add_menu(GAME, &t[17], END, Playing);
        self.add_menu(GAME, &t[12], MAIN, Always);
        self.menus[GAME].back = 12;

        self.add_title(END, &u[10]);
        self.add_command(END, &u[11], kind::END_GAME, Playing, 0);
        self.add_menu(END, &u[12], GAME, Always);
        self.menus[END].back = 13;

        self.add_title(SAVE, &t[11]);
        self.add_command(SAVE, &t[35], kind::SAVE_GAME, Playing, 0);
        self.add_command(SAVE, &t[34], kind::LOAD_GAME, Always, 0);
        self.add_menu(SAVE, &t[33], GAME, Always);
        self.menus[SAVE].back = 15;

        self.add_title(OPTIONS, &t[8]);
        self.add_menu(OPTIONS, &t[13], SOUND, Always);
        self.add_menu(OPTIONS, &t[14], DISPLAY, Always);
        self.add_menu(OPTIONS, &t[15], CONTROL, Always);
        self.add_command(OPTIONS, &t[23], kind::LEVEL, Always, 1);
        self.add_command(OPTIONS, &t[56], kind::ENTER_CODE, Always, 0);
        self.add_menu(OPTIONS, &u[1], MAIN, Always);

        self.add_title(SOUND, &t[13]);
        self.add_command(SOUND, &t[18], kind::OPTION, WithSound, 0);
        self.add_command(SOUND, &t[19], kind::LEVEL, WithSound, 0);
        self.add_menu(SOUND, &u[1], OPTIONS, Always);
        self.menus[SOUND].back = 22;

        self.add_title(DISPLAY, &t[14]);
        self.add_menu(DISPLAY, &t[25], VIDEO, Always);
        self.add_command(DISPLAY, &t[20], kind::OPTION, Always, 1);
        self.add_command(DISPLAY, &t[22], kind::OPTION, Always, 4);
        self.add_command(DISPLAY, &u[0], kind::LEVEL, Always, 2);
        self.add_menu(DISPLAY, &u[1], OPTIONS, Always);
        self.menus[DISPLAY].back = 22;

        self.add_title(VIDEO, &t[25]);
        self.add_command(VIDEO, &t[26], kind::NARROW, Always, 0);
        self.add_command(VIDEO, &t[27], kind::WIDE, Always, 0);
        self.add_menu(VIDEO, &t[33], DISPLAY, Always);
        self.menus[VIDEO].back = 15;

        self.add_title(CONTROL, &t[15]);
        self.add_command(CONTROL, &t[21], kind::OPTION, Always, 3);
        self.add_menu(CONTROL, &u[2], BUTTONS, Always);
        self.add_menu(CONTROL, &u[1], OPTIONS, Always);
        self.menus[CONTROL].back = 22;

        self.add_title(BUTTONS, &u[2]);
        self.add_command(BUTTONS, &u[5], kind::BUTTON, Always, 2);
        self.add_command(BUTTONS, &u[3], kind::BUTTON, Always, 0);
        self.add_command(BUTTONS, &u[4], kind::BUTTON, Always, 1);
        self.add_command(BUTTONS, &u[1], kind::BUTTONS_DONE, Always, 0);
        self.menus[BUTTONS].back = 10;

        self.add_title(QUIT, &t[28]);
        self.add_command(QUIT, &t[29], kind::QUIT, Always, 0);
        self.add_menu(QUIT, &t[30], MAIN, Always);
    }

    /// The menus as they are without a game
    pub fn reset_menus(&mut self) {
        self.menus[MAIN].items[0].text = self.text[2].clone();
        let game = &mut self.menus[GAME].items[0];
        game.text = self.text[4].clone();
        game.kind = kind::MENU;
        game.next = EPISODES;
        self.playing = false;
    }

    /// The menus as they are during a game
    pub fn start_playing(&mut self) {
        self.playing = true;
        self.menus[MAIN].items[0].text = self.text[3].clone();
        let game = &mut self.menus[GAME].items[0];
        game.kind = kind::PLAY;
        game.text = self.text[if self.new_level { 6 } else { 5 }].clone();
    }

    fn enabled(&self, item: &Item) -> bool {
        match item.enabled {
            Always => true,
            Never => false,
            Playing => self.playing,
            WithSound => self.sound_on_card,
        }
    }

    /// One line of the menu. `shade` 0 is the chosen one, 1 the others, 2 the title.
    fn draw_item(&mut self, number: u8, shade: u8, step: usize) {
        if let Some(item) = self.menus[self.menu].items.get(number as usize) {
            let y = self.menu_top + number as i32 * 24 + 42;
            draw_big_text(&mut self.world, &item.text, &self.big_font, y, shade, PULSE[step]);
        }
    }

    /// The last characters typed. Turns the cheat whose word is complete on or off.
    fn check_cheats(&mut self, typed: &mut Vec<u8>, c: u8) -> bool {
        typed.remove(0);
        typed.push(c);
        let mut found = false;
        for i in 0..self.cheat_words.len() {
            if typed.ends_with(&self.cheat_words[i]) {
                self.cheats[i] = !self.cheats[i];
                self.play_effect(13, 1);
                let on = self.cheats[i];
                self.video.dac[..3].copy_from_slice(&[(!on as u8) << 5, (on as u8) << 5, 0]);
                found = true;
                *typed = vec![b' '; 32];
            }
        }
        found
    }

    fn center_mouse(&mut self) {
        (self.mouse_x, self.mouse_y) = (self.world.width >> 1, self.world.height >> 1);
    }

    async fn draw_menu(&mut self, id: Option<Id>) {
        for p in 0..4 {
            self.video.plane = p;
            self.video.draw_full(&self.world, &self.background, &self.scroll);
            if let Some(id) = id {
                self.draw_list(id, self.video.full_view, 0);
            }
        }
        self.flip_page().await;
    }

    /// A bar of 32 steps for one of the levels
    async fn run_slider(&mut self, number: usize, y: i32) {
        let held = self.button_held;
        let left = self.video.center_view.left;
        for i in 0..38 {
            let sprite = 259 - (i == 0) as usize + (i == 37) as usize;
            if let Some(f) = self.sprites.get(sprite) {
                self.world.paste_frame((i << 3) + left + 9, y, f);
            }
        }
        self.scene = List::new(32);
        for i in 0..32 {
            self.scene.add(i * 9 + left + 20, y + 18, 0, 5);
        }
        self.mouse_x = (self.levels[number] as i32) << 2;
        loop {
            match self.key {
                333 => self.mouse_x += 4,
                331 => self.mouse_x -= 4,
                _ => (),
            }
            self.read_input(128, 1);
            self.levels[number] = (self.mouse_x >> 2) as u8;
            for i in 0..32 {
                self.scene.items[i].set_action(if self.levels[number] as usize > i { 18 } else { 4 });
            }
            self.animate(Id::Scene);
            self.draw_menu(Some(Id::Scene)).await;
            let going = if held { self.button_held } else { self.key != b' ' as u16 && self.key != 13 && !self.button_any };
            if number == BRIGHTNESS {
                self.palette.adjust(self.levels[BRIGHTNESS]);
            }
            self.update_colors(true);
            if !going {
                break;
            }
        }
    }

    /// Shows a menu until something is chosen. Returns the item and its number.
    /// With `leave` the picture fades out, without it stays for `type_text()`.
    async fn run_menu(&mut self, which: usize, mut leave: bool) -> (Item, u8) {
        let mut going = true;
        let mut idle = false;
        let mut waited = 0u16;
        let (mut before, mut over, mut now) = (0u8, 0u8, 0u8);
        let mut blink = 0;
        let mut by_cheat = 0;
        self.pulse_step = 6;
        loop {
            self.read_input(320, 200);
            if self.key == 0 {
                break;
            }
        }
        let mut typed = vec![b' '; 32];
        self.menu = which;
        self.big_font = self.load_anim(1, b'S', ALL);
        let colors = self.palette.colors();
        for i in 0..48 {
            colors[i + 48] = colors[i] >> 1;
            colors[i + 96] = if i % 3 == 0 { (colors[i] as f64 * 1.3) as i32 as u8 } else { 0 };
        }
        self.palette.clear_color(0);
        self.load_background(self.menus[which].back, ALL);
        (self.scroll.dy, self.scroll.y, self.scroll.dx, self.scroll.x) = (1, 0, 0, 0);
        let (width, height) = (self.video.width, self.video.height);
        let mut world = Image::new(width, height);
        world.fill(0);
        self.video.clear_screen();
        let count = self.menus[which].items.len() as i32;
        self.menu_top = (height >> 1) - (count * 24 >> 1);
        if count < 8 || self.option(WIDE) {
            self.load_part(&mut world, b'M', 44, 112, height - 15, ALL);
        } else {
            self.menu_top += 8;
        }
        if count < ((self.options[WIDE] as i32) << 1) + 5 {
            self.load_part(&mut world, b'M', 0, 128, 2, ALL);
        } else {
            self.menu_top -= 33;
        }
        self.world = world;
        for i in 0..count as usize {
            let title = self.menus[which].items[i].kind == kind::TITLE;
            self.draw_item(i as u8, title as u8 + 1, 8);
        }
        (self.game_view.x, self.game_view.y) = (0, 0);
        self.pointer.items[0].set_action(20);
        self.center_mouse();
        let top = self.menu_top;
        let line = move |n: u8| n as i32 * 24 + top + 35;
        self.mouse_y = line(before);
        if !self.enabled(&self.menus[which].items[0]) {
            before = NONE;
        }
        self.fade_dir = 1;
        self.fade = 0;
        while going {
            self.pulse_step = (self.pulse_step + 1) & 15;
            self.read_input(width, height);
            if blink != 0 {
                blink -= 1;
                if blink == 0 {
                    self.video.dac[..3].fill(0);
                }
            }
            if self.fade_dir != -1 {
                waited = waited.wrapping_add(1);
                if waited > 501 && !self.playing {
                    idle = true;
                    self.fade_dir = -1;
                }
                match self.key {
                    27 | 32 | 13 => {
                        if self.key == 27 {
                            over = count as u8 - 1;
                        }
                        self.button_any = true;
                        waited = 0;
                    }
                    328 | 336 => {
                        over = over.wrapping_add(if self.key == 328 { 255 } else { 1 });
                        if over as i32 >= count {
                            over = if self.key == 328 { count as u8 - 1 } else { 0 };
                        }
                        self.mouse_y = line(over);
                        waited = 0;
                    }
                    key => {
                        over = ((self.mouse_y - top) / 24 - 1) as u8;
                        if key != 0 && key < 256 {
                            if self.check_cheats(&mut typed, key as u8) {
                                blink = 5;
                            }
                            if self.cheats[8] {
                                self.cheats[8] = false;
                                if which == MAIN && !self.playing {
                                    idle = true;
                                    self.fade_dir = -1;
                                    by_cheat = 1;
                                }
                            }
                            waited = 0;
                        }
                    }
                }
                now = over;
                if let Some(item) = self.menus[which].items.get(now as usize) {
                    let (kind, number) = (item.kind, item.number as usize);
                    if !self.enabled(item) {
                        now = NONE;
                    } else if self.button_any {
                        match kind {
                            kind::OPTION | kind::BUTTON => {
                                if kind == kind::OPTION {
                                    self.options[number] = (self.options[number] == 0) as u8;
                                } else {
                                    self.buttons[number] = (self.buttons[number] + 1) % 3;
                                }
                                let mut item = self.menus[which].items[now as usize].clone();
                                self.set_item_text(&mut item);
                                self.menus[which].items[now as usize] = item;
                                self.play_effect(13, 1);
                                waited = 0;
                            }
                            kind::LEVEL => {
                                self.run_slider(number, top + now as i32 * 24 + 24).await;
                                self.center_mouse();
                                self.mouse_y = line(before);
                                waited = 0;
                            }
                            _ => {
                                if kind == kind::CANCEL {
                                    leave = true;
                                }
                                if leave {
                                    self.fade_dir = -1;
                                } else {
                                    going = false;
                                }
                                self.play_effect(3, 1);
                            }
                        }
                    }
                }
            }
            if now != before {
                self.draw_item(before, 1, 8);
                self.pulse_step = 8;
                before = now;
                waited = 0;
                if (now as i32) < count {
                    self.play_effect(0, 1);
                }
            } else {
                let step = if self.option(PULSING) { self.pulse_step as usize } else { 2 };
                self.draw_item(now, 0, step);
            }
            (self.pointer.items[0].x, self.pointer.items[0].y) = (self.mouse_x, self.mouse_y);
            self.animate(Id::Pointer);
            self.draw_menu(Some(Id::Pointer)).await;
            self.update_colors(false);
            if leave {
                going = self.fade != 0;
            }
        }
        self.palette.choose(Table::Base);
        let item = if idle { &self.menus[IDLE].items[by_cheat] } else { &self.menus[which].items[now as usize] };
        (item.clone(), now)
    }

    /// A menu, and what goes on while nobody touches it
    pub async fn use_menu(&mut self, which: usize, leave: bool) -> (Item, u8) {
        loop {
            let (item, chosen) = self.run_menu(which, leave).await;
            match item.kind {
                kind::IDLE => {
                    if self.scores_next {
                        self.show_scores(400).await;
                    } else {
                        let n = self.random_demo();
                        self.show_demo(n).await;
                    }
                    self.scores_next = !self.scores_next;
                }
                kind::DEMO => self.show_demo(item.number as usize).await,
                _ => return (item, chosen),
            }
        }
    }

    /// Type into a line of the menu. The last character of the text is the cursor. False if cancelled.
    pub async fn type_text(&mut self, s: &mut Vec<u8>, line: u8, can_cancel: bool) -> bool {
        let mut ok = true;
        self.video.dac[..3].fill(0);
        loop {
            self.pulse_step = (self.pulse_step + 1) & 15;
            self.read_input(320, 200);
            if self.fade_dir != -1 && self.key != 0 && self.key < 256 {
                let length = s.len();
                self.key = (self.key as u8).to_ascii_uppercase() as u16;
                match self.key as u8 {
                    13 if length > 1 => {
                        self.fade_dir = -1;
                        s.pop();
                        self.play_effect(3, 1);
                    }
                    8 if length > 1 => {
                        s.truncate(length - 2);
                        s.push(b'`');
                        self.play_effect(8, 1);
                    }
                    27 if can_cancel => {
                        self.fade_dir = -1;
                        ok = false;
                        self.play_effect(15, 1);
                    }
                    key if b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ,.!'-?/:".contains(&key) => {
                        if length < 20 {
                            s[length - 1] = key;
                            s.push(b'`');
                            self.play_effect(18, 1);
                        }
                    }
                    _ => self.play_effect(23, 1),
                }
            }
            let tight = PULSE[if self.option(PULSING) { self.pulse_step as usize } else { 2 }];
            draw_big_text(&mut self.world, s, &self.big_font, self.menu_top + line as i32 * 24 + 42, 0, tight);
            self.draw_menu(None).await;
            self.update_colors(false);
            if self.fade == 0 {
                break;
            }
        }
        self.palette.choose(Table::Base);
        ok
    }
}
