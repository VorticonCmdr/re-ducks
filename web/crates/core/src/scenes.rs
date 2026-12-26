//! Pictures and texts between the levels.
use crate::egg::{self, fatal_error, ALL};
use crate::game::{Game, BRIGHTNESS, SPEED};
use crate::image::Image;
use crate::palette::Table;
use crate::shell::label;
use crate::text::{char_index, draw_big_text};
use crate::things::{Id, List};
use crate::video::View;

impl Game {
    /// Until a key is hit, or for some time
    pub async fn show_image(&mut self, image: &Image, time: u16) {
        let step = (time > 0) as u16;
        let mut time = time.wrapping_add(1);
        self.fade_dir = 1;
        self.fade_from = 0;
        self.palette.adjust(self.levels[BRIGHTNESS]);
        loop {
            self.read_input(320, 200);
            if time == 0 || self.key != 0 || self.button_any {
                self.fade_dir = -1;
            }
            time = time.wrapping_sub(step);
            self.draw_centered(image);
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

    /// One line in big letters, until a key is hit or for some time
    pub async fn show_banner(&mut self, s: &[u8], time: i32) {
        let left = self.video.left;
        let view = View::new(80, 104, left, left + 320);
        let mut image = Image::new(320, 24);
        let letters = self.load_anim(1, b'S', ALL);
        self.palette.clear_color(0);
        draw_big_text(&mut image, s, &letters, 18, 0, 28);
        self.video.clear_screen();
        self.fade_dir = 1;
        self.fade_from = 0;
        let mut t = 0;
        loop {
            self.read_input(320, 200);
            if t == time || self.key != 0 || self.button_any {
                self.fade_dir = -1;
            }
            t += 1;
            for p in 0..4 {
                self.video.plane = p;
                self.video.draw_image(&image, &view, 0);
            }
            self.flip_page().await;
            self.update_colors(false);
            if self.fade == 0 {
                break;
            }
        }
    }

    /// Letters that fall into place and bounce. Returns the picture where they rest.
    async fn bounce_title(&mut self, s: &[u8], shade: u8, mut top: i32) -> Image {
        struct Bounce {
            y: i32,
            speed: i32,
            power: i32,
            low: bool,
        }
        if top != 0 && self.video.wide {
            top += 40;
        }
        let left = self.video.left;
        let view = View::new(top, top + 45, left, left + 320);
        let mut image = Image::new(320, 45);
        let letters = self.load_anim(1, b'S', ALL);
        if shade != 0 {
            let colors = self.palette.colors();
            for i in 0..48 {
                let part = if i % 3 == 2 { 0.6 + 0.8 } else { 0.8 };
                colors[i + 48] = (colors[i] as f64 * part) as i32 as u8;
            }
        }
        self.palette.clear_color(0);
        let step = |c: u8| {
            let f = &letters[char_index(c)];
            ((f.width - f.ox) << 2) - 26
        };
        let width = s.iter().map(|&c| step(c)).sum::<i32>() >> 2;
        let left = ((324 - width) << 1) - 13;
        let mut fall: Vec<Bounce> = (0..s.len() as i32)
            .map(|i| Bounce { y: if shade != 0 { (i << 3) + 90 } else { -(i << 3) }, speed: 4, power: 4, low: true })
            .collect();
        self.palette.adjust(self.levels[BRIGHTNESS]);
        self.video.set_palette(&self.palette.bright);
        let mut rest = 0;
        while rest < 4 {
            image.fill(0);
            let mut x = left;
            let mut still = true;
            for (&c, f) in s.iter().zip(&mut fall) {
                image.paste_shaded(x >> 2, f.y, &letters[char_index(c)], shade);
                x += step(c);
                f.y += f.speed;
                let was = std::mem::replace(&mut f.low, f.y < 30);
                if f.low != was {
                    if f.power < 0 {
                        f.power = -f.power - 1;
                    } else if f.power > 0 {
                        f.power = 1 - f.power;
                    }
                } else {
                    f.speed += (f.power - f.speed).signum();
                }
                still &= f.speed == 0 && f.power == 0;
            }
            for p in 0..4 {
                self.video.plane = p;
                self.video.draw_image(&image, &view, 0);
            }
            self.flip_page().await;
            self.update_colors(false);
            rest += still as i32;
        }
        self.fade = 0;
        image
    }

    /// If an episode begins with this level: its picture and its name
    async fn show_episode(&mut self) {
        self.palette.choose(Table::Own);
        for e in self.episodes.clone() {
            if e.first != self.level || e.set != self.level_set {
                continue;
            }
            let title = [&self.text[54][..], b" ", (e.number as i32 + 1).to_string().as_bytes()].concat();
            self.play_effect(33, 1);
            let Some(mut image) = self.load_image(b'W', e.number, 32, true, self.level_set) else {
                self.show_banner(&title, 100).await;
                self.show_banner(&e.name, 100).await;
                continue;
            };
            self.video.clear_screen();
            let title = self.bounce_title(&title, 0, 0).await;
            let name = self.bounce_title(&e.name, 16, 155).await;
            self.fade_from = 32;
            image.merge(&title, 0, self.video.wide);
            image.merge(&name, 155, self.video.wide);
            self.flip_page().await;
            self.fade = 0;
            self.fade_dir = 1;
            loop {
                self.read_input(320, 200);
                if self.fade_dir == 0 && (self.key != 0 || self.button_any) {
                    self.fade_dir = -1;
                    self.fade_from = 0;
                }
                self.draw_centered(&image);
                self.flip_page().await;
                self.update_colors(false);
                if self.fade == 0 {
                    break;
                }
            }
        }
        self.palette.choose(Table::Base);
    }

    /// The whole level in a quarter of its size
    fn draw_map(&self, image: &mut Image) {
        let (width, height) = ((self.world.width + 1) >> 2, (self.world.height + 1) >> 2);
        let left = (320 - (self.world.width >> 2)) >> 1;
        let top = (200 - (self.world.height >> 2)) >> 1;
        let (right, bottom) = (left + width, top + height);
        for y in 0..height {
            for x in 0..width {
                let (wx, wy) = (x * 4 + 2, y * 4 + 2);
                let c = match self.world.get(wx, wy) {
                    0 => self.background.get(wx & self.scroll.mask_x as i32, wy & self.scroll.mask_y as i32),
                    c => c,
                };
                image.set(left + x, top + y, c);
            }
        }
        for d in &self.ducks.items[..self.ducks.count] {
            image.paste_frame(d.x / 4 + left, d.y / 4 + top, &self.sprites[(d.action == 1) as usize + 80]);
        }
        for t in &self.tools.items[..self.tools.count] {
            if (6..=10).contains(&t.action) {
                image.paste_frame(t.x / 4 + left, t.y / 4 + top, &self.sprites[82]);
            }
        }
        for x in left..right {
            image.set(x, top - 1, 0);
            image.set(x, bottom, 0);
            image.set(x + 1, bottom + 1, 0);
        }
        for y in top..bottom {
            image.set(left - 1, y, 0);
            image.set(right, y, 0);
            image.set(right + 1, y + 1, 0);
        }
        image.set(right, bottom, 0);
    }

    fn framed_page(&mut self) -> Image {
        match self.load_image(b'M', 1, 128, true, ALL) {
            Some(image) => image,
            None => fatal_error("Can't load image", ""),
        }
    }

    /// Text in the middle of a line
    fn write_centered(&self, image: &mut Image, s: &[u8], y: i32) {
        self.font.draw_text(image, s, self.font.center_text(s), y);
    }

    /// One of the numbered boxes to choose a level from
    fn draw_box(&self, image: &mut Image, first: i16, number: i16, current: i16, hot: bool) {
        let i = (number - first) as i32;
        if i < 40 {
            let color = [[0x50, 0x59], [0x5c, 0x5d]][(current == number) as usize][hot as usize];
            let (x, y) = ((i % 10 << 5) + 2, (i / 10 << 5) + 22);
            for row in y..y + 26 {
                image.fill_box(x + 2, row + 2, x + 28, row + 3, 0);
                image.fill_box(x, row, x + 26, row + 1, color);
            }
            self.font.draw_text(image, number.to_string().as_bytes(), x + 1, y + 16);
        }
    }

    /// A cheat: go to any level
    async fn choose_level(&mut self) {
        let mut again = true;
        while again {
            let old = self.level;
            again = false;
            let n = self.current_episode();
            let Some(e) = self.episodes.get(n).cloned() else { return };
            let mut image = self.framed_page();
            let t = &self.text;
            for (s, y) in [(&t[55], 10), (&t[63], 168), (&e.name, 178), (&t[64], 188)] {
                self.write_centered(&mut image, s, y);
            }
            (e.first..=e.last).for_each(|i| self.draw_box(&mut image, e.first, i, old, false));
            self.level = -1;
            self.video.clear_screen();
            self.palette.adjust(self.levels[BRIGHTNESS]);
            self.video.set_palette(&self.palette.bright);
            let mut done = false;
            while !done {
                let view = self.video.center_view;
                self.read_input(view.width, view.height);
                if self.level != -1 {
                    self.draw_box(&mut image, e.first, self.level, old, false);
                }
                self.level = -1;
                if self.mouse_y > 20 {
                    self.level = ((self.mouse_y - 20) / 32 * 10 + self.mouse_x / 32) as i16 + e.first;
                    if e.last < self.level {
                        self.level = -1;
                    }
                }
                if self.level != -1 {
                    self.draw_box(&mut image, e.first, self.level, old, true);
                    done = self.button_any;
                }
                (self.pointer.items[0].x, self.pointer.items[0].y) = (self.mouse_x, self.mouse_y);
                self.animate(Id::Pointer);
                for p in 0..4 {
                    self.video.plane = p;
                    self.video.draw_image(&image, &view, 0);
                    self.draw_list(Id::Pointer, view, 0);
                }
                self.flip_page().await;
                let next = match self.key as u8 {
                    b'-' if self.key < 256 && n > 0 => n - 1,
                    b'+' if self.key < 256 && n + 1 < self.episodes.len() => n + 1,
                    _ => continue,
                };
                (self.level, self.level_set) = (self.episodes[next].first, self.episodes[next].set);
                (again, done) = (true, true);
            }
            self.flip_page().await;
        }
    }

    /// Load a level and show what it is. True if the player wants another one.
    pub async fn show_level(&mut self, with_episode: bool) -> bool {
        let mut again = false;
        self.font.colors[2] = 0;
        self.font.colors[1] = 111;
        if self.cheats[1] {
            self.choose_level().await;
        } else if with_episode {
            self.show_episode().await;
        }
        let number = self.episodes.get(self.current_episode()).map_or(255, |e| e.number);
        self.load_level();
        self.video.clear_screen();
        let title = self.bounce_title(&self.level_name.clone(), 0, 0).await;
        self.fade_from = 16;
        let image = self.load_image(b'J', number, 128, true, self.level_set);
        let Some(mut image) = image.or_else(|| self.load_image(b'M', 1, 128, true, ALL)) else {
            self.flip_page().await;
            self.video.clear_screen();
            self.fade_from = 0;
            return false;
        };
        self.draw_map(&mut image);
        if self.cheats[1] {
            let s = &self.text[65];
            self.font.draw_text(&mut image, s, 160 - (self.font.text_width(s) >> 1), 95);
        }
        image.merge(&title, 0, self.video.wide);
        let left = 160 - ((self.tool_count as i32 - 1) << 3);
        for (i, &tool) in self.tool_ids[..self.tool_count as usize].iter().enumerate() {
            if let Some(f) = self.sprites.get(self.frame(tool, 0) as usize) {
                image.paste_outline(((i as i32) << 4) + left, 180, f);
                image.paste_frame(((i as i32) << 4) + left, 180, f);
            }
        }
        let status = [label(&self.text[49], self.level), label(&self.text[50], self.score), label(&self.text[51], self.lives)];
        let status = status.join(&b"  -  "[..]);
        self.font.draw_text(&mut image, &status, 160 - (self.font.text_width(&status) >> 1), 185);
        let mut hint = self.eggs.find(b'D', self.level as u8, self.level_set).map(|mut r| egg::texts(&mut r));
        self.fade_dir = 1;
        self.fade = 0;
        self.flip_page().await;
        loop {
            self.read_input(320, 200);
            if self.fade_dir == 0 {
                if self.cheats[1] && self.key == b' ' as u16 {
                    again = true;
                    hint = None;
                }
                if self.key != 0 || self.button_any {
                    self.fade_dir = -1;
                    if hint.is_none() {
                        self.fade_from = 0;
                    }
                }
            }
            self.draw_centered(&image);
            self.flip_page().await;
            self.update_colors(false);
            if self.fade == 0 {
                break;
            }
        }
        if let Some(hint) = hint {
            self.scene = List::new(1);
            self.scene.add(160, 60, 52, 5);
            let mut image = self.framed_page();
            image.merge(&title, 0, self.video.wide);
            self.font.draw_text_block(&mut image, &hint, self.font.colors[1], 310);
            self.fade_dir = 1;
            self.fade = 0;
            loop {
                self.read_input(320, 200);
                if (self.key != 0 || self.button_any) && self.fade_dir == 0 {
                    self.fade_dir = -1;
                    self.fade_from = 0;
                }
                self.animate(Id::Scene);
                let view = self.video.center_view;
                for p in 0..4 {
                    self.video.plane = p;
                    self.video.draw_image(&image, &view, 0);
                    self.draw_list(Id::Scene, view, 0);
                }
                self.flip_page().await;
                self.update_colors(false);
                if self.fade == 0 {
                    break;
                }
            }
        }
        if again {
            self.free_level();
        }
        self.seed = self.random_seed();
        if self.cheats[7] {
            self.seed %= 255;
            let name = format!("LEVEL{:03}.DE2", self.level);
            self.show_banner(&[&self.text2[14][..], b" ", name.as_bytes()].concat(), 100).await;
            let start = format!(
                "DUCKS ROLLING DEMO v2\r\n\r\nLEVEL:    {}\r\nRANDOM:   {}\r\nTIME:     5000\r\n\r\n[DATA]\r\n",
                self.level, self.seed as i16
            );
            self.log = Some((name, start));
        }
        again
    }

    pub async fn show_episode_end(&mut self, number: u8, set: u8) {
        self.palette.choose(Table::Own);
        if let Some(mut image) = self.load_image(b'M', 7, 0, true, ALL) {
            let Some(mut r) = self.eggs.find(b'E', number, set) else {
                fatal_error("Can't find text section", &format!("E {number}"))
            };
            self.font.draw_text_block(&mut image, &egg::texts(&mut r), 1, 270);
            self.pointer.items[0].set_action(0);
            self.show_image(&image, 0).await;
        }
        self.palette.choose(Table::Base);
    }

    pub async fn show_scores(&mut self, time: u16) {
        self.palette.choose(Table::Own);
        self.video.clear_screen();
        if let Some(mut image) = self.load_image(b'M', 7, 0, true, ALL) {
            self.font.colors = [self.font.colors[0], 3, 0];
            self.write_centered(&mut image, &self.text[1], 30);
            let mut y = 50;
            for (i, s) in self.scores.iter().enumerate() {
                self.font.colors[1] = if i == 0 { 1 } else { 2 };
                self.font.draw_text(&mut image, &s.name, 45, y);
                let points = s.score.to_string();
                self.font.draw_text(&mut image, points.as_bytes(), 275 - self.font.text_width(points.as_bytes()), y);
                y += if i == 0 { 16 } else { 12 };
            }
            self.font.colors[1] = 2;
            self.show_image(&image, time).await;
        }
        self.palette.choose(Table::Base);
    }

    /// The pages of a help text
    pub async fn show_help(&mut self, number: usize) {
        let Some(help) = self.help_texts.get(number).cloned() else { return };
        let mut page = help.first;
        let mut going = true;
        self.video.clear_screen();
        self.palette.choose(Table::Own);
        self.fade = 0;
        self.fade_dir = 1;
        while going {
            let Some(mut image) = self.load_image(b'M', 7, 0, true, ALL) else { break };
            let (more, less) = (help.last != page, help.first != page);
            let Some(mut r) = self.eggs.find(b'H', page as u8, help.set) else {
                fatal_error("Can't find text section", &format!("H {page}"))
            };
            self.font.draw_text_block(&mut image, &egg::texts(&mut r), 0, 270);
            let s = format!("Page {} of {}", page - help.first + 1, help.last - help.first + 1);
            self.font.colors[1] = 3;
            self.font.draw_text(&mut image, &help.name, 5, 3);
            self.font.draw_text(&mut image, s.as_bytes(), 315 - self.font.text_width(s.as_bytes()), 3);
            let t = &self.text;
            let s = [if less { &t[71][..] } else { b"" }, &t[72], if more { &t[73] } else { b"" }].concat();
            self.font.colors[1] = 5;
            self.font.draw_text(&mut image, &s, 160 - (self.font.text_width(&s) >> 1), 187);
            let mut stay = true;
            while stay {
                if self.fade_dir == 0 {
                    self.read_input(320, 200);
                    if self.button_any || self.key == b' ' as u16 {
                        self.key = if more { 337 } else { 27 };
                    }
                    let turn = match self.key {
                        0 => 0,
                        43 | 333 | 336 | 337 if more => 1,
                        45 | 328 | 329 | 331 if less => -1,
                        27 => {
                            self.fade_dir = -1;
                            going = false;
                            self.play_effect(5, 1);
                            0
                        }
                        _ => {
                            self.play_effect(23, 1);
                            0
                        }
                    };
                    if turn != 0 {
                        page += turn;
                        stay = false;
                        self.play_effect(3, 1);
                    }
                }
                self.draw_centered(&image);
                self.flip_page().await;
                self.update_colors(false);
                if self.fade == 0 {
                    stay = false;
                }
            }
        }
        self.palette.choose(Table::Base);
        self.read_input(320, 200);
    }

    /// Count a sum up, or move it from one line to another
    async fn count_up(&mut self, to: usize, amount: i16, from: Option<usize>, time: i32, skip: &mut bool) {
        let mut n = self.totals[to];
        let end = n.wrapping_add(amount);
        let mut other = from.map_or(0, |f| self.totals[f]);
        let mut more = 1;
        let mut rest = 0;
        while !*skip && more != 0 {
            if n != end {
                more = time;
                let step = (end.wrapping_sub(n) >> 4) + 1;
                n = n.wrapping_add(step);
                other = other.wrapping_sub(step);
                if rest != 0 {
                    rest -= 1;
                } else {
                    rest = if step > 12 { 3 } else { 12 - step + 3 };
                    self.play_effect(18, 1);
                }
            }
            let view = self.video.center_view;
            for p in 0..4 {
                self.video.plane = p;
                self.video.draw_number(n as i32, 150, to as i32 * 20 + 70, &self.sprites, &view, 0, 6);
                if let Some(from) = from {
                    self.video.draw_number(other as i32, 150, from as i32 * 20 + 70, &self.sprites, &view, 0, 6);
                }
            }
            self.flip_page().await;
            more -= 1;
            self.read_input(320, 200);
            if self.button_any || self.key != 0 {
                *skip = true;
            }
        }
        self.totals[to] = end;
        if let Some(from) = from {
            self.totals[from] = 0;
        }
    }

    async fn draw_totals(&mut self) {
        let view = self.video.center_view;
        for _ in 0..2 {
            for p in 0..4 {
                self.video.plane = p;
                for (line, &n) in self.totals.iter().enumerate() {
                    let y = line as i32 * 20 + 70;
                    for digit in 0..6 {
                        self.video.draw_frame(&self.sprites[112], digit * 12 + 150, y, &view, 0);
                    }
                    self.video.draw_number(n as i32, 150, y, &self.sprites, &view, 0, 6);
                }
            }
            self.flip_page().await;
        }
    }

    async fn count_totals(&mut self) {
        let mut skip = false;
        let left = (self.time_left * 5) as i16;
        self.count_up(0, left, None, 10, &mut skip).await;
        self.count_up(1, self.ducks_left.wrapping_mul(10) as i16, None, 10, &mut skip).await;
        self.count_up(2, self.lives * 10, None, 50, &mut skip).await;
        for (to, from, time) in [(3, 0, 10), (3, 1, 10), (3, 2, 50), (4, 3, 2)] {
            self.count_up(to, self.totals[from], Some(from), time, &mut skip).await;
        }
        self.draw_totals().await;
        for _ in 0..151 {
            self.read_input(320, 200);
            self.flip_page().await;
            if self.button_any || self.key != 0 {
                break;
            }
        }
    }

    /// The points for a level
    pub async fn show_totals(&mut self) {
        let mut image = self.framed_page();
        self.font.draw_text(&mut image, &self.text[52], 10, 10);
        for (i, name) in self.text[66..71].iter().enumerate() {
            self.font.draw_text(&mut image, name, 140 - self.font.text_width(name), i as i32 * 20 + 62);
        }
        self.totals = [0, 0, 0, 0, self.score];
        for _ in 0..2 {
            self.draw_centered(&image);
            self.flip_page().await;
        }
        self.draw_totals().await;
        self.fade = 0;
        self.fade_dir = 1;
        self.fade_from = 0;
        while self.fade_dir != 0 {
            self.update_colors(false);
            self.flip_page().await;
        }
        self.count_totals().await;
        self.score = self.totals[4];
        self.fade_dir = -1;
        while self.fade != 0 {
            self.update_colors(false);
            self.flip_page().await;
        }
    }

    /// All 256 colours, for a look at the palette
    pub async fn show_palette(&mut self) {
        let mut image = Image::new(320, 200);
        for i in 0..256 {
            let (x, y) = (i % 16 * 10, i / 16 * 10);
            image.fill_box(x, y, x + 10, y + 10, i as u8);
        }
        self.draw_centered(&image);
        self.flip_page().await;
        self.wait_key().await;
    }

    /// `getch()`: the picture stays until a key is hit
    pub async fn wait_key(&mut self) -> u16 {
        loop {
            if let Some(key) = self.host.borrow_mut().input.keys.pop_front() {
                return key;
            }
            self.host.borrow_mut().publish(&self.video, self.levels[SPEED]);
            crate::host::next_picture().await;
        }
    }
}
