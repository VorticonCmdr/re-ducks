//! `play_level()`: the main loop of a level.
use crate::egg::ALL;
use crate::game::{Game, Sound, BRIGHTNESS, GORE, SMOOTH_SCROLL, SPEED, VOLUME};
use crate::image::Image;
use crate::palette::Table;
use crate::things::{Id, List, NONE};
use crate::video::View;

fn center_axis(target: i32, size: i32, limit: i32) -> i32 {
    (target - (size >> 1)).min(limit).max(0)
}

impl Game {
    /// `show_message()`: a line at the bottom left; the two before it move up. The texts are lines of the menu text.
    pub fn show_text(&mut self, line: usize, detail: Option<usize>) {
        let detail = detail.map(|d| self.text[d].clone());
        self.show_message(self.text[line].clone(), detail);
    }

    fn show_message(&mut self, mut message: Vec<u8>, detail: Option<Vec<u8>>) {
        if let Some(detail) = detail {
            message.push(b' ');
            message.extend(detail);
        }
        self.messages.rotate_left(1);
        for i in 0..2 {
            self.message_views[i].right = self.message_views[i + 1].right;
            self.message_time[i] = self.message_time[i + 1];
        }
        self.message_time[2] = 100;
        self.messages[2].fill(0);
        self.font.draw_text(&mut self.messages[2], &message, 0, 0);
        self.message_views[2].right = self.font.text_width(&message) + self.game_view.left + 4;
    }

    fn show_tool_name(&mut self) {
        let name = self.actions.get(self.tool as usize).map_or(0, |a| a.tool_name);
        let name = self.tool_names.get(name as usize).cloned().unwrap_or_default();
        self.show_message(self.text[7].clone(), Some(name));
    }

    fn scroll_axis(&self, target: i32, middle: i32, pos: i32, limit: i32) -> i32 {
        let half = (2 << (self.smooth - 1)) - 1;
        let limit = limit + half;
        let target = target - (middle - half);
        let target = if limit < target { limit } else { target.max(0) };
        pos + ((target - pos) >> self.smooth)
    }

    /// Keep a place of the world in sight
    fn scroll_to(&mut self, x: i32, y: i32) {
        let mut v = self.game_view;
        if self.option(SMOOTH_SCROLL) {
            v.x = self.scroll_axis(x, v.width >> 1, v.x, self.world.width - v.width);
            v.y = self.scroll_axis(y, v.height >> 1, v.y, self.world.height - v.height);
        } else {
            v.x = v.x.min(x).max(x - v.width + 1);
            v.y = v.y.min(y).max(y - v.height + 1);
        }
        self.game_view = v;
    }

    /// `back_speed` is one of nine directions
    fn init_back_speed(&mut self) {
        let step = |d: i8, size: i32| ((size as u16).wrapping_sub((d - 1) as u16) % (size as u16).max(1)) as u8;
        self.scroll.y = 0;
        self.scroll.dy = step(self.back_speed / 3, self.background.height);
        self.scroll.x = 0;
        self.scroll.dx = step(self.back_speed % 3, self.background.width);
    }

    /// `text_colors` and the colours in the light of the level
    fn tint_palette(&mut self) {
        self.font.colors[1] = self.font.colors[1].wrapping_add(144);
        self.font.colors[2] = 91;
        self.palette.tint(self.tint, self.flags[4], self.flags[5]);
    }

    fn change_brightness(&mut self, by: i8) {
        self.levels[BRIGHTNESS] = self.levels[BRIGHTNESS].wrapping_add_signed(by);
        self.palette.adjust(self.levels[BRIGHTNESS]);
        self.palette.init_flash(self.levels[BRIGHTNESS]);
        self.video.set_palette(&self.palette.bright);
    }

    /// Keys during a level
    async fn game_keys(&mut self, fast: &mut bool) {
        if self.button_next && self.tool_count != 0 {
            self.tool_index = self.tool_index.wrapping_add(1);
            if self.tool_index == self.tool_count {
                self.tool_index = 0;
            }
        }
        const Q: u16 = b'Q' as u16;
        let upper = if self.key < 128 { (self.key as u8).to_ascii_uppercase() as u16 } else { self.key };
        match upper {
            27 | Q => self.kill_all(),
            331 => self.tool_index = self.tool_index.wrapping_sub(1),
            333 => self.tool_index = self.tool_index.wrapping_add(1),
            0..=255 => match upper as u8 {
                b'P' if self.cheats[5] => self.show_palette().await,
                b'#' if self.cheats[0] => self.level_state = 1,
                b'D' => {
                    *fast = !*fast;
                    self.sound(Sound::Rate(11000 << *fast as u16));
                }
                b'C' => self.options[SMOOTH_SCROLL] = !self.option(SMOOTH_SCROLL) as u8,
                b'.' | b'>' if self.levels[BRIGHTNESS] < 31 => self.change_brightness(1),
                b',' | b'<' if self.levels[BRIGHTNESS] > 0 => self.change_brightness(-1),
                b']' | b'}' => self.levels[SPEED] = (self.levels[SPEED] + 1).min(31),
                b'[' | b'{' => self.levels[SPEED] = self.levels[SPEED].saturating_sub(1),
                digit @ b'1'..=b'9' => self.tool_index = digit - b'1',
                _ => (),
            },
            _ => (),
        }
    }

    /// The panel below the level, on both pages
    async fn draw_panel(&mut self, image: &Image) {
        let view = self.video.panel_view;
        for _ in 0..2 {
            for p in 0..4 {
                self.video.plane = p;
                self.video.draw_image(image, &view, 0);
                for i in 0..self.tool_count as usize {
                    let x = ((i as i32) << 4) + 130;
                    self.video.draw_frame(&self.sprites[42], x, 16, &view, 144);
                    if let Some(f) = self.sprites.get(self.frame(self.tool_ids[i], 0) as usize) {
                        self.video.draw_outline(f, x, 16, &view);
                        self.video.draw_frame(f, x, 16, &view, 144);
                    }
                }
                self.video.draw_frame(&self.sprites[7], 212, 35, &view, 144);
                self.video.draw_frame(&self.sprites[79], 261, 35, &view, 144);
                self.video.draw_counter(self.score as i32, 6, 128, 34, &self.sprites);
                self.video.draw_counter(self.ducks_left as i16 as i32, 2, 225, 34, &self.sprites);
                self.video.draw_counter(self.lives as i32, 2, 275, 34, &self.sprites);
                self.video.draw_frame(&self.sprites[174], 309, 7, &view, 144);
            }
            self.flip_page().await;
        }
    }

    /// What the player of a demo did at this moment
    fn replay(&mut self, drops: bool) {
        let Some(demo) = self.demo.take() else { return };
        if drops {
            for d in &demo.drops {
                if d.2 == self.ticks {
                    self.place_tool(d.0 as i32, d.1 as i32);
                }
            }
        } else {
            for t in &demo.tools {
                if t.1 == self.ticks {
                    self.tool_index = t.0;
                }
            }
        }
        self.demo = Some(demo);
    }

    fn start_level(&mut self) {
        self.scroll.wave_speed = if self.flags[6] { 7 } else { 1 };
        self.all_dead = false;
        self.flashing = false;
        self.flash_time = 40;
        self.ticks = 0;
        self.bonus_time = 2560;
        self.combo_time = 0;
        self.time_left = 27;
        if !self.has_tool(18) && self.ducks.current != NONE {
            self.needed += 1;
        }
        self.spark_max = (self.ducks.items.len() + self.extra_sparks) * 40;
        self.sparks.clear();
        self.tool_flying = false;
        self.digging = false;
        self.level_state = 0;
        self.home_lost = false;
        self.fade = 0;
        self.fade_dir = 1;
        self.mouse_x = self.world.width >> 1;
        self.mouse_y = self.world.height >> 1;
        let (w, h) = (self.video.width, self.game_view.bottom);
        self.game_view.x = center_axis(self.mouse_x, w, self.world.width - w);
        self.game_view.y = center_axis(self.mouse_y, h, self.world.height - h);
        if self.levels[VOLUME] != 0 && self.music != 0 {
            self.sound(Sound::Loop(self.music, self.levels[VOLUME], self.level_set));
        }
    }

    /// Play the loaded level, or the demo in `self.demo`. True if it was completed.
    pub async fn play_level(&mut self) -> bool {
        let demo = self.demo.is_some();
        let bar_left = self.video.left + 309;
        let mut shown_score = self.score;
        let mut shown_ducks = self.ducks_left;
        let (mut new_score, mut new_ducks) = (2, 2);
        let mut seconds = self.time_unit;
        let (mut running, mut warned, mut fast, mut odd) = (true, false, false, false);
        let mut ending = 0u8;
        let mut scratch = self.rng.rand() & 1023;
        let (mut mid_x, mut mid_y) = (0, 0);
        let mut hold = 0;
        let mut look = (0, 0);
        let mut demo_move = 0;

        self.host.borrow_mut().in_level = !demo;
        self.blinking = self.flags[0];
        self.button_run = false;
        self.holes = self.load_anim(self.hole_anim, b'C', self.level_set);
        self.sinks = 0;
        self.was_bonus = self.in_bonus;
        self.in_bonus = false;
        self.rng.srand(self.seed);
        self.video.clear_screen();
        let panel_image = self.load_image(b'M', 33, 0, true, ALL).unwrap_or_default();
        self.tint_palette();
        self.tool_index = 0;
        self.tool = self.tool_ids[0];
        self.panel = List::new(2);
        self.panel.add(130, 16, 16, 5);
        self.panel.add(130, 16, self.tool, 5);
        self.panel.items[1].speed = 1;
        for i in 0..3 {
            let (y, x) = (self.game_view.bottom - 34 + i * 10, self.game_view.left + 4);
            self.message_views[i as usize] = View::new(y, y + 15, x, x);
            self.message_time[i as usize] = 0;
        }
        if self.tool_count != 0 {
            self.show_tool_name();
        }
        self.fuse = 0;
        self.draw_panel(&panel_image).await;
        self.init_back_speed();
        // Neither a sign nor a new leader can be had, and nothing rolls: without a leader all is lost.
        let helpless = !self.has_sign() && !self.has_tool(18) && !self.flags[1];
        let no_control = helpless && self.signs.count == 0;
        let no_drops = helpless && self.signs.count != 0;
        let mut can_warn = true;
        self.start_level();
        loop {
            if self.rng.rand() & 127 == 0 {
                let n = self.rng.rand();
                self.sound(Sound::Ambient(n));
            }
            self.ticks = self.ticks.wrapping_add(1);
            if self.quick {
                self.measure();
            }
            if self.was_bonus {
                self.bonus_arrivals();
            }
            if self.fuse != 0 {
                self.fuse -= 1;
                if self.fuse == 0 {
                    self.play_effect(38, 1);
                    if let Some(t) = self.tools.items.get_mut(self.tools.current as usize) {
                        t.set_action(75);
                    }
                }
            }
            if let Some(d) = &self.demo {
                if d.moves.get(demo_move).is_some_and(|m| m.1 == self.ticks) {
                    demo_move += 1;
                }
                // Behind the last move the original reads foreign memory, in its demos a 0.
                self.demo_dir = d.moves.get(demo_move).map_or(0, |m| m.0).wrapping_sub(5) as i8;
            }
            if self.time_left != 0 {
                if seconds != 0 {
                    seconds -= 1;
                } else {
                    seconds = self.time_unit;
                    self.time_left -= 1;
                    if self.time_left == 0 {
                        self.play_effect(28, 1);
                    }
                }
            } else if !self.all_dead && self.was_bonus {
                self.kill_all();
            }
            self.read_input(self.world.width, self.world.height);
            self.continue_digging();
            if running {
                if self.ducks_left == 0 || self.all_dead {
                    ending += 1;
                }
                if ending >= 32 {
                    self.level_state = 3;
                }
                self.old_tool_index = self.tool_index;
                if demo {
                    if self.button_any || self.key != 0 {
                        self.fade_dir = -1;
                    }
                    self.replay(false);
                } else {
                    self.game_keys(&mut fast).await;
                }
                if !self.digging && !self.tool_flying {
                    let sign = self.has_trait(self.tool, 2);
                    let shape = if sign { self.ducks_right as i16 + 42 } else { 20 };
                    self.pointer.items[0].set_action(shape);
                    if demo {
                        self.replay(true);
                    } else if self.button_use {
                        self.place_tool(self.mouse_x, self.mouse_y);
                    }
                } else {
                    self.pointer.items[0].set_action(22);
                    self.tool_index = self.old_tool_index;
                }
            }
            if self.level_state == 1 || self.level_state == 3 {
                running = false;
                self.fade_dir = -1;
                can_warn = false;
                if self.level_state == 1 {
                    self.level_state = 2;
                }
            }
            if !warned && !self.all_dead && !demo && !self.was_bonus {
                let alone = self.ducks.current == NONE;
                let reasons = [
                    (alone && no_control && can_warn, 76),
                    (alone && self.signs.count == 0 && no_drops, 77),
                    (self.needed as u16 > self.ducks_left, 78),
                    (self.home_lost, 79),
                ];
                for (is, line) in reasons {
                    if is {
                        self.show_text(line, Some(80));
                        warned = true;
                    }
                }
            }
            if self.tool_index != self.old_tool_index {
                let index = self.tool_index;
                self.write_log(&format!("TOOL {index}"));
                if self.tool_index >= self.tool_count {
                    self.tool_index = self.old_tool_index;
                } else {
                    self.tool = self.tool_ids[self.tool_index as usize];
                    self.dropped.count = 0;
                    self.panel_time = if fast { 5 } else { 3 };
                    self.panel.items[0].set_action(15);
                    self.play_effect(3, 1);
                }
            }
            if self.panel_time != 0 {
                self.panel_time -= 1;
                self.panel.items[1].frame = 0;
            }
            for id in [Id::Ducks, Id::Tools, Id::Dropped, Id::Signs, Id::Extras] {
                self.list(id).keep_places();
            }
            self.line_up_all();
            if self.ducks.count != 0 {
                (mid_x, mid_y) = (0, 0);
                let mut n = 0;
                let mut i = 0;
                while i < self.ducks.count {
                    self.move_thing(Id::Ducks, i, false, demo);
                    if i as i16 != self.ducks.current || self.ducks.count == 1 {
                        mid_x += self.ducks.items[i].x;
                        mid_y += self.ducks.items[i].y;
                        n += 1;
                    }
                    i += 1;
                }
                if n != 0 {
                    mid_x /= n;
                    mid_y /= n;
                }
                self.ducks_right = mid_x > self.mouse_x;
            }
            if self.log.is_some() {
                let dx = self.ducks.chosen().map_or(self.logged_dx, |i| self.ducks.items[i].dx);
                if dx != self.logged_dx && (-1..=1).contains(&dx) {
                    self.logged_dx = dx;
                    self.write_log(["MOVE LEFT", "MOVE STOP", "MOVE RIGHT"][(dx + 1) as usize]);
                }
            }
            self.move_list(Id::Tools);
            self.move_list(Id::Extras);
            self.move_list(Id::Signs);
            if self.tool_flying {
                self.move_thing(Id::Dropped, 0, true, false);
            }
            for id in [Id::Ducks, Id::Tools, Id::Dropped, Id::Signs, Id::Pointer, Id::Extras] {
                self.list(id).clean();
            }
            self.look_near();
            self.touch_things();
            self.pointer.items[0].x = self.mouse_x;
            self.pointer.items[0].y = self.mouse_y;
            if demo {
                let leader = self.ducks.chosen().map(|i| self.ducks.items[i]).filter(|d| d.dx != 0);
                if self.tool_flying {
                    hold = 20;
                    look = (self.dropped.items[0].x, self.dropped.items[0].y);
                } else if let Some(leader) = leader {
                    hold = 20;
                    look = (leader.x, leader.y);
                }
                if hold == 0 {
                    look = (mid_x, mid_y);
                } else {
                    hold -= 1;
                }
                self.scroll_to(look.0, look.1);
            } else {
                self.scroll_to(self.mouse_x, self.mouse_y);
            }
            for id in [Id::Ducks, Id::Extras, Id::Tools, Id::Dropped, Id::Signs, Id::Pointer] {
                self.animate(id);
            }
            if self.tool_count != 0 {
                self.animate(Id::Panel);
            }
            self.move_sparks();
            if shown_score != self.score {
                new_score = 2;
                shown_score = shown_score.wrapping_add((self.score.wrapping_sub(shown_score) >> 2) + 1);
            }
            if shown_ducks != self.ducks_left {
                new_ducks = 2;
                shown_ducks = self.ducks_left;
            }
            odd = !odd;
            if odd || !fast {
                for t in &mut self.message_time {
                    *t = t.saturating_sub(1);
                }
                let (view, panel) = (self.game_view, self.video.panel_view);
                for p in 0..if self.quick { 1 } else { 4 } {
                    self.video.plane = p;
                    if !self.quick {
                        self.video.draw_world(&view, &self.world, &self.background, &self.scroll, self.flags[2]);
                    }
                    if self.option(GORE) {
                        self.draw_sparks();
                    }
                    for id in [Id::Extras, Id::Ducks, Id::Tools, Id::Dropped, Id::Signs] {
                        self.draw_list(id, view, 0);
                    }
                    if !demo {
                        self.draw_list(Id::Pointer, view, 144);
                    }
                    if self.tool_count != 0 {
                        self.draw_list(Id::Panel, panel, 144);
                    }
                    for i in 0..3 {
                        if self.message_time[i] != 0 {
                            self.video.draw_overlay(&self.messages[i], &self.message_views[i], 0);
                        }
                    }
                    if new_score != 0 {
                        self.video.draw_number(shown_score as i32, 128, 34, &self.sprites, &panel, 144, 6);
                    }
                    if new_ducks != 0 {
                        self.video.draw_number(self.ducks_left as i16 as i32, 225, 34, &self.sprites, &panel, 144, 2);
                    }
                    let y = self.video.height - 7 - self.time_left as i32;
                    for x in bar_left..bar_left + 5 {
                        self.video.put_dot(x, y, 0);
                    }
                }
                if self.flags[3] {
                    let x = scratch as i32;
                    if x >= view.left && x < view.right {
                        self.video.plane = scratch as usize & 3;
                        self.video.draw_scratch(x, view.bottom - view.top);
                    }
                    if self.rng.rand() & 31 != 0 {
                        let more = self.rng.rand() & 1;
                        scratch = scratch.wrapping_add(more - (self.rng.rand() & 1));
                    } else {
                        scratch = self.rng.rand() & 1023;
                    }
                }
                if new_score != 0 {
                    new_score -= 1;
                }
                self.flip_page().await;
            }
            if self.panel_time == 1 {
                self.show_tool_name();
                self.panel.items[0].set_action(16);
                self.panel.items[1].set_action(self.tool);
                let x = ((self.tool_index as i32) << 4) + 130;
                self.panel.items[0].x = x;
                self.panel.items[1].x = x;
            }
            self.update_colors(false);
            self.bonus_time = (self.bonus_time - 1).max(0);
            self.combo_time = (self.combo_time - 1).max(0);
            if self.fade == 0 {
                break;
            }
        }
        self.blinking = false;
        self.free_level();
        self.palette.choose(Table::Base);
        self.font.colors[1] = self.font.colors[1].wrapping_add(112);
        if self.in_bonus {
            self.return_level = self.level;
            if self.bonus_level != 0 {
                self.level = self.bonus_level as i16;
            } else {
                self.show_text_page(self.level as u8, b'Y', self.level_set).await;
                self.show_picture(b'A', self.level as u8, 0, ALL).await;
                self.in_bonus = false;
                self.was_bonus = true;
            }
        }
        self.host.borrow_mut().in_level = false;
        if self.was_bonus {
            self.level = self.return_level;
            self.level_state = 2;
        }
        if let Some((name, log)) = self.log.take() {
            self.host.borrow_mut().write(&name, log.into_bytes());
        }
        self.level_state == 2
    }

    /// See `Machine::near`. 0 is at the door, -1 inside
    fn measure(&self) {
        let Some(leader) = self.ducks.chosen() else { return };
        let d = &self.ducks.items[leader];
        let now = if self.in_bonus {
            Some(-1)
        } else {
            let doors = self.tools.items[..self.tools.count].iter().filter(|t| t.action == 77);
            doors.map(|t| (t.x - d.x).abs() + (t.y - d.y).abs()).min()
        };
        let near = &mut self.host.borrow_mut().near;
        *near = [*near, now].into_iter().flatten().min();
    }

    /// In a bonus level new ducks fall from the sky, and new mines
    fn bonus_arrivals(&mut self) {
        let door = self.tools.first().action == 79;
        if door && self.level_state == 0 && !self.all_dead && (self.rng.rand() & 15) + 1 > self.ducks.count as i16 {
            let x = (self.rng.rand() & 255) as i32 + 32;
            self.ducks.add(x, 2, 4, 0);
            self.ducks_left = self.ducks_left.wrapping_add(1);
        }
        if self.tool == 80 && (self.rng.rand() & 15) + 1 > self.tools.count as i16 {
            let x = (self.rng.rand() & 255) as i32 + 32;
            self.tools.add(x, 2, 57, 0);
            let dx = ((self.rng.rand() & 2) - 1) as i8;
            if let Some(t) = self.tools.count.checked_sub(1).and_then(|i| self.tools.items.get_mut(i)) {
                t.dx = dx;
            }
        }
    }

    /// `load_demo()` and what the menus do before they play it. False if there is no such demo.
    pub fn load_demo(&mut self, number: u8, set: u8) -> bool {
        let Some(mut r) = self.eggs.find(b'R', number, set) else { return false };
        let demo = crate::egg::demo(&mut r);
        self.seed = demo.seed as u16;
        self.level = demo.level as i16;
        self.level_set = if demo.egg_id.is_empty() { set } else { self.find_level_set(&demo.egg_id, &demo.egg_name) };
        self.demo = Some(demo);
        true
    }
}
