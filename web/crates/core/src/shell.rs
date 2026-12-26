//! The game around the levels: data files, settings, saved games, scores, and the main loop.
use crate::egg::{self, fatal_error, Reader, ALL};
use crate::game::{Game, Sound, VOLUME, WIDE};
use crate::menu::{kind, When, CONTROL, DISPLAY, GAME, MAIN};
use crate::palette::Table;
use std::fmt::Display;
use std::rc::Rc;

const NO_EPISODE: usize = 255;
const SETTINGS: &str = "SETTINGS.DAT";

/// What is known about an open data file, beside `eggs`
#[derive(Clone, Default)]
pub struct DataFile {
    pub id: Vec<u8>,
    pub free_levels: u8,
    /// Its levels and demos are offered
    pub in_play: bool,
}

/// An episode, a help text (from page `first` to `last`), or a demo (number `first`)
#[derive(Clone, Default)]
pub struct Episode {
    pub name: Vec<u8>,
    pub first: i16,
    pub last: i16,
    pub set: u8,
    pub number: u8,
    pub is_last: bool,
}

#[derive(Clone, Default)]
pub struct Score {
    pub name: Vec<u8>,
    pub score: u16,
    pub game: u16,
}

/// "text: value"
pub fn label(text: &[u8], value: impl Display) -> Vec<u8> {
    [text, b": ", value.to_string().as_bytes()].concat()
}

fn write_word(to: &mut Vec<u8>, v: u16) {
    to.extend(v.to_be_bytes()); // high byte first, as everywhere in its files
}

fn write_string(to: &mut Vec<u8>, s: &[u8]) {
    write_word(to, s.len() as u16);
    to.extend(s.iter().map(|c| c.wrapping_add(1)));
}

/// The number behind the name: its letters and spaces count, nothing else
fn code_for(name: &[u8]) -> u16 {
    let (mut sum, mut step) = (0x8f12u32, 0x30a8u32);
    for c in name {
        let value = match c {
            b'A'..=b'Z' => (c - b'A') as u32 + 1,
            b' ' => 27,
            _ => continue,
        };
        sum = (sum + step * value) % 65530;
        step = (step + 0x6b0b) % 0x406c;
    }
    (sum + 1) as u16
}

impl Game {
    /// What the open data files have to offer
    pub fn build_index(&mut self) {
        let main = self.eggs.find_in(b'G', 0, ALL).map_or(0, |x| x.0);
        let count = self.eggs.0.len();
        let kinds: Vec<u8> = (0..count)
            .map(|i| self.eggs.find(b'Z', 255, i as u8).map_or(1, |mut r| r.byte().wrapping_sub(b'0')))
            .collect();
        for i in 0..count {
            let in_play = main == i || kinds[main] != 2 && kinds[i] == 0;
            let name = self.eggs.0[i].name.clone();
            let Some(mut r) = self.eggs.find(b'Z', 1, i as u8) else {
                fatal_error("No information block in loaded EGG file", &name)
            };
            let info = egg::info(&mut r);
            if !(4..=6).contains(&info.version) {
                fatal_error("Not a data file for this version of Ducks", &name);
            }
            if info.primary == (i != 0) as u8 {
                let first = "Primary EGG must be a complete set of data";
                fatal_error(if i == 0 { first } else { "Attempting to load more than one primary EGG" }, &name);
            }
            if self.data_files.iter().any(|f| f.id == info.id) {
                fatal_error("Same EGG loaded twice", "");
            }
            let list = |parts: Vec<egg::Part>| -> Vec<Episode> {
                let count = parts.len();
                let parts = parts.into_iter().enumerate();
                parts
                    .map(|(n, (name, first, last))| Episode {
                        name,
                        first: first as i16,
                        last: last as i16,
                        set: i as u8,
                        number: n as u8,
                        is_last: n + 1 == count,
                    })
                    .collect()
            };
            self.help_texts.extend(list(info.help));
            if in_play {
                self.episodes.extend(list(info.episodes));
                self.demos.extend((0..info.demos).map(|n| Episode {
                    name: format!("{name} {n}").into_bytes(),
                    first: n as i16,
                    set: i as u8,
                    ..Episode::default()
                }));
            }
            self.data_files.push(DataFile { id: info.id, free_levels: info.free_levels, in_play });
        }
        if self.demos.is_empty() {
            fatal_error("No valid rolling demos found", "");
        }
    }

    /// The levels come from the data file with this description
    pub fn find_level_set(&self, id: &[u8], name: &[u8]) -> u8 {
        match self.data_files.iter().rposition(|f| f.id.starts_with(id)) {
            Some(i) => i as u8,
            None => fatal_error("A required data file isn't loaded", &String::from_utf8_lossy(name)),
        }
    }

    /// The time, as a number
    pub fn random_seed(&self) -> u16 {
        self.host.borrow().seconds as u16
    }

    pub fn random_demo(&mut self) -> usize {
        let seed = self.random_seed();
        self.rng.srand(seed);
        (self.score, self.lives) = (0, 5);
        self.rng.rand() as usize % self.demos.len()
    }

    pub async fn show_demo(&mut self, n: usize) {
        let demo = self.demos[n].clone();
        if self.load_demo(demo.first as u8, demo.set) {
            self.load_level();
            self.smooth = 5;
            self.in_bonus = false;
            let old = std::mem::replace(&mut self.cheats[2], false);
            self.play_level().await;
            self.cheats[2] = old;
            self.demo = None;
            self.sound(Sound::Free);
        } else {
            self.show_banner(b"DEMO MISSING", 100).await;
        }
    }

    pub fn current_episode(&self) -> usize {
        let here = |e: &Episode| e.first <= self.level && e.last >= self.level && e.set == self.level_set;
        self.episodes.iter().rposition(here).unwrap_or(NO_EPISODE)
    }

    /// After a level: was it the last one of an episode, and that the last of all?
    async fn end_episode(&mut self) -> bool {
        let (level, set) = (self.level, self.level_set);
        let mut last = false;
        for e in self.episodes.clone() {
            if e.last == level && e.set == set {
                self.play_effect(26, 1);
                self.show_banner(&self.text[47].clone(), 100).await;
                self.show_episode_end(e.number, set).await;
                last = e.is_last;
            }
        }
        last
    }

    /// The score goes into the list, but only once for every game
    async fn game_over(&mut self) {
        self.show_banner(&self.text[48].clone(), 100).await;
        self.sound(Sound::Free);
        self.in_bonus = false;
        self.was_bonus = false;
        self.show_banner(&label(&self.text[50], self.score), 100).await;
        let score = self.score as u16;
        let mut n = 9;
        if self.game_id != 0 {
            n = self.scores.iter().position(|s| s.game == self.game_id).unwrap_or(9);
        }
        if self.game_id == 0 || self.scores[n].game != self.game_id || self.scores[n].score < score {
            let place = self.scores.iter().rposition(|s| s.score > score).map_or(0, |i| i + 1);
            if place <= n {
                self.scores[place..=n].rotate_right(1);
                self.sound(Sound::Loop(39, self.levels[VOLUME], ALL));
                let name = self.enter_name().await;
                self.scores[place] = Score { name, score, game: self.game_id };
                self.sound(Sound::Free);
            }
        }
        self.show_scores(400).await;
    }

    async fn enter_name(&mut self) -> Vec<u8> {
        let m = self.new_menu(&self.text[0].clone(), 7);
        self.add_command(m, &self.text[60].clone(), kind::TYPE, When::Always, 0);
        self.add_command(m, &label(&self.text[50], self.score as u16), kind::TYPE, When::Never, 0);
        let (_, n) = self.use_menu(m, false).await;
        let mut name = b"`".to_vec();
        self.type_text(&mut name, n, false).await;
        self.drop_menu();
        name
    }

    fn file(&self, name: &str) -> Option<Reader> {
        self.host.borrow().files.get(name).map(|d| Reader::new(Rc::from(&d[..])))
    }

    fn save_name(number: u8) -> String {
        format!("GAME{number}.SG")
    }

    /// Reads up to the byte 0 and tells if a character was there
    fn header(r: &mut Reader, wanted: u8) -> bool {
        let mut found = false;
        loop {
            match r.byte() {
                0 => return found,
                c => found |= c == wanted,
            }
        }
    }

    /// The saved games; for saving, the free places too
    fn add_saves(&mut self, m: usize, saving: bool) {
        let kind = if saving { kind::SAVE_TO } else { kind::LOAD_FROM };
        for i in 1..6 {
            if let Some(mut r) = self.file(&Self::save_name(i)) {
                Self::header(&mut r, 0);
                self.add_command(m, &r.string(), kind, When::Always, i);
            } else if saving {
                let name = [&self.text[36][..], b" ", i.to_string().as_bytes()].concat();
                self.add_command(m, &name, kind, When::Always, i);
            }
        }
    }

    /// The saved games have numbers too
    fn find_last_game(&mut self) {
        for n in 1..6 {
            if let Some(mut r) = self.file(&Self::save_name(n)) {
                Self::header(&mut r, 0);
                (0..3).for_each(|_| drop(r.string()));
                self.last_game_id = self.last_game_id.max(r.word());
            }
        }
    }

    async fn load_game(&mut self) {
        let m = self.new_menu(&self.text[34].clone(), 17);
        self.add_saves(m, false);
        self.add_command(m, &self.text[33].clone(), kind::CANCEL, When::Always, 0);
        let (item, _) = self.use_menu(m, true).await;
        self.drop_menu();
        let Some(mut r) = self.file(&Self::save_name(item.number)).filter(|_| item.kind != kind::CANCEL) else { return };
        let with_return = Self::header(&mut r, b'2');
        r.string();
        let (id, name) = (r.string(), r.string());
        self.level_set = self.find_level_set(&id, &name);
        self.free_levels = self.data_files[self.level_set as usize].free_levels;
        self.game_id = r.word();
        self.score = r.word() as i16;
        self.next_life = r.word() as i16;
        self.level = r.byte() as i16;
        self.lives = r.byte() as i16;
        self.new_level = r.byte() != 0;
        if with_return {
            self.return_level = r.byte() as i16;
        }
        self.start_playing();
        // A remark for those who go on with a game that is in the high scores
        for i in 0..10 {
            if self.scores[i].game == self.game_id {
                self.show_text_page(250, b'H', ALL).await;
            }
        }
    }

    async fn save_game(&mut self) {
        let m = self.new_menu(&self.text[35].clone(), 7);
        self.add_saves(m, true);
        self.add_command(m, &self.text[33].clone(), kind::CANCEL, When::Always, 0);
        let (item, n) = self.use_menu(m, false).await;
        if item.kind != kind::CANCEL {
            let mut name = [&item.text[..], b"`"].concat();
            if self.type_text(&mut name, n, true).await {
                let mut f = b"Ducks Saved Game v1.2\0".to_vec();
                let set = self.level_set as usize;
                write_string(&mut f, &name);
                write_string(&mut f, &self.data_files[set].id);
                write_string(&mut f, self.eggs.0[set].name.as_bytes());
                if self.game_id == 0 {
                    self.last_game_id = self.last_game_id.wrapping_add(1);
                    self.game_id = self.last_game_id;
                }
                for v in [self.game_id, self.score as u16, self.next_life as u16] {
                    write_word(&mut f, v);
                }
                f.extend([self.level as u8, self.lives as u8, self.new_level as u8, self.return_level as u8]);
                self.host.borrow_mut().write(&Self::save_name(item.number), f);
            } else {
                self.show_banner(&self.text[38].clone(), 100).await;
            }
        }
        self.drop_menu();
    }

    /// `check_code()` without its messages
    fn check_code(&mut self, name: &[u8], code: &[u8]) -> bool {
        let right = code_for(name);
        self.registered = code == format!("{right:06}").as_bytes() && name != b"MR. BLACK";
        if self.registered {
            self.owner = name.to_vec();
            self.owner_code = right.wrapping_add(1);
        }
        self.registered
    }

    async fn enter_code(&mut self) {
        let was_playing = std::mem::replace(&mut self.playing, true);
        let mut typed: Vec<Vec<u8>> = vec![];
        for (line, can_cancel) in [(60, true), (61, false)] {
            let m = self.new_menu(&self.text[56].clone(), 7);
            self.add_command(m, &self.text[line].clone(), kind::TYPE, When::Always, 0);
            self.add_command(m, &self.text[33].clone(), kind::CANCEL, When::Always, 0);
            let (item, n) = self.use_menu(m, false).await;
            let mut s = b"`".to_vec();
            let ok = item.kind == kind::TYPE && self.type_text(&mut s, n, can_cancel).await;
            self.drop_menu();
            if !ok {
                break;
            }
            typed.push(s);
        }
        if let [name, code] = &typed[..] {
            if self.check_code(name, code) {
                self.show_banner(&self.text[57].clone(), 100).await;
            } else {
                self.show_banner(&self.text[58].clone(), 100).await;
                self.show_banner(&self.text[59].clone(), 100).await;
            }
        } else {
            self.show_banner(b"ABORTED", 100).await;
        }
        self.playing = was_playing;
    }

    /// `read_settings()`, and what holds without them
    pub fn read_settings(&mut self) {
        let score = |i: u16| Score { name: b"TIM FURNISH".to_vec(), score: (10 - i) * 1000, game: 0 };
        self.scores = (0..10).map(score).collect();
        self.last_game_id = 0;
        let Some(mut r) = self.file(SETTINGS) else { return };
        let old = !Self::header(&mut r, b'!');
        self.options = std::array::from_fn(|_| r.byte());
        if old {
            let swapped = self.options[2];
            self.buttons = [(swapped == 0) as u8, 2, swapped];
        } else {
            self.buttons = std::array::from_fn(|_| r.byte());
        }
        for i in 0..3 - old as usize {
            self.levels[i] = r.byte();
        }
        if r.byte() != 0 {
            let (name, code) = (r.string(), r.word());
            self.check_code(&name, format!("{:06}", code.wrapping_sub(1)).as_bytes());
        }
        for s in &mut self.scores {
            *s = Score { score: r.word(), name: r.string(), game: r.word() };
            self.last_game_id = self.last_game_id.max(s.game);
        }
    }

    pub fn write_settings(&mut self) {
        let mut f = b"!\0".to_vec();
        f.extend(self.options);
        f.extend(self.buttons);
        f.extend(self.levels);
        f.push(self.registered as u8);
        if self.registered {
            write_string(&mut f, &self.owner);
            write_word(&mut f, self.owner_code);
        }
        for s in &self.scores {
            write_word(&mut f, s.score);
            write_string(&mut f, &s.name);
            write_word(&mut f, s.game);
        }
        self.host.borrow_mut().write(SETTINGS, f);
    }

    fn init_screen(&mut self, wide: bool) {
        self.options[WIDE] = wide as u8;
        self.video.init_screen(wide);
    }

    /// The start of `main()`. `read_settings()` comes before it.
    pub async fn start(&mut self) {
        self.build_menus(); // the settings are in their texts
        self.init_screen(self.option(WIDE));
        self.flip_page().await;
        self.read_input(320, 200);
        self.find_last_game();
    }

    /// The rest of `main()`: titles, menus, farewell
    pub async fn main(&mut self) {
        self.show_banner(b"", 100).await;
        for i in 0..self.eggs.0.len() {
            self.show_text_page(0, b'H', i as u8).await;
        }
        self.play_effect(43, 1);
        self.show_picture(b'M', 5, 50, ALL).await;
        self.show_banner(&self.text[39].clone(), 100).await;
        self.play_effect(40, 1);
        self.show_picture(b'M', 8, 100, ALL).await;
        if !self.registered {
            self.show_banner(&self.text[62].clone(), 100).await;
        }
        self.play_effect(11, 1);
        self.main_loop().await;
        if !self.registered {
            for number in [100, 101, 102] {
                self.show_picture(b'M', number, 250, ALL).await;
            }
            self.show_help(2).await;
        }
        self.show_picture(b'M', 103, 250, ALL).await;
        self.sound(Sound::Free);
        self.write_settings();
    }

    /// Go from menu to menu, and play
    async fn main_loop(&mut self) {
        let mut m = MAIN;
        loop {
            if self.autosave {
                self.write_settings();
            }
            let (item, _) = self.use_menu(m, true).await;
            match item.kind {
                kind::MENU => m = item.next,
                kind::QUIT => return,
                kind::NARROW | kind::WIDE => {
                    self.video.clear_screen();
                    self.init_screen(item.kind == kind::WIDE);
                    self.flip_page().await;
                    m = DISPLAY;
                }
                kind::BUTTONS_DONE => {
                    let b = self.buttons;
                    if b[0] == b[1] || b[0] == b[2] || b[1] == b[2] {
                        self.show_banner(&self.text2[9].clone(), 200).await;
                    } else {
                        m = CONTROL;
                    }
                }
                kind::SAVE_GAME => {
                    self.save_game().await;
                    m = GAME;
                }
                kind::ENTER_CODE => self.enter_code().await,
                kind::HELP => self.show_help(item.number as usize).await,
                kind::LOAD_GAME => {
                    self.load_game().await;
                    m = GAME;
                }
                kind::EPISODE => {
                    self.in_bonus = false;
                    self.return_level = 0;
                    m = GAME;
                    let e = &self.episodes[item.number as usize];
                    (self.level, self.level_set) = (e.first, e.set);
                    self.free_levels = self.data_files[self.level_set as usize].free_levels;
                    self.new_level = true;
                    self.lives = 5;
                    self.score = 0;
                    self.next_life = 5000;
                    self.start_playing();
                    self.play(&mut m).await;
                }
                kind::PLAY => self.play(&mut m).await,
                kind::END_GAME => {
                    self.end_game(&mut m).await;
                }
                _ => (),
            }
        }
    }

    async fn end_game(&mut self, m: &mut usize) {
        *m = MAIN;
        self.game_over().await;
        self.reset_menus();
    }

    /// One level, and the bonus levels that belong to it
    async fn play(&mut self, m: &mut usize) {
        loop {
            if self.in_bonus {
                self.play_effect(41, 1);
                self.show_banner(&self.text[40].clone(), 200).await;
            }
            while self.show_level(self.new_level).await {}
            self.smooth = 2;
            if (self.free_levels as i16) < self.level && !self.registered && !self.in_bonus {
                self.free_level();
                self.show_text_page(252, b'H', ALL).await;
                self.end_game(m).await;
            } else if self.play_level().await {
                if !self.in_bonus && !self.was_bonus {
                    self.level_done(m).await;
                }
            } else {
                self.new_level = false;
                if !self.cheats[3] {
                    self.lives -= 1;
                }
                self.show_banner(&label(&self.text[53], self.lives), 100).await;
                self.sound(Sound::Free);
                if self.lives == 0 {
                    self.play_effect(22, 1);
                    self.show_picture(b'M', 6, 50, ALL).await;
                    self.end_game(m).await;
                }
            }
            if self.playing {
                self.start_playing();
            }
            if !self.in_bonus && !self.was_bonus {
                break;
            }
        }
    }

    async fn level_done(&mut self, m: &mut usize) {
        self.new_level = true;
        self.play_effect(2, 1);
        self.show_picture(b'M', 2, 50, ALL).await;
        self.show_totals().await;
        if self.score > self.next_life {
            self.lives += 1;
            self.play_effect(32, 1);
            self.show_banner(&self.text[46].clone(), 100).await;
            self.next_life = self.next_life.wrapping_add(5000);
        }
        self.sound(Sound::Free);
        if self.end_episode().await {
            if self.level_set == 0 {
                self.palette.choose(Table::Own);
                self.show_launch().await;
                self.sound(Sound::Loop(74, self.levels[VOLUME], ALL));
                self.show_shore().await;
                self.show_curtain().await;
                self.show_still().await;
                self.sound(Sound::Free);
                self.show_flashes().await;
                self.sound(Sound::Loop(74, self.levels[VOLUME], ALL));
                self.show_farewell().await;
                self.sound(Sound::Free);
                self.flip_page().await;
                self.read_input(320, 200);
                self.palette.choose(Table::Base);
            }
            self.end_game(m).await;
        } else {
            self.level += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn code() {
        // published by the author, see README.md
        assert_eq!(super::code_for(b"EVERYONE"), 4893);
    }
}
