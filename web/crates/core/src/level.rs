//! Loading a level, and the tools and rules in it.
use crate::egg::{self, fatal_error};
use crate::game::{Game, Sound, END, GORE, VOLUME};
use crate::image::{Image, Solid};
use crate::things::{Id, List, Shot, Spark, Thing, NONE};
use crate::video::View;

const SPARK_COLORS: [u8; 8] = [0x5c, 0x5d, 0x5e, 0x5c, 0x5d, 0x52, 0x64, 0x58];

impl Game {
    pub fn list(&mut self, id: Id) -> &mut List {
        match id {
            Id::Ducks => &mut self.ducks,
            Id::Extras => &mut self.extras,
            Id::Tools => &mut self.tools,
            Id::Dropped => &mut self.dropped,
            Id::Pointer => &mut self.pointer,
            Id::Signs => &mut self.signs,
            Id::Panel => &mut self.panel,
            Id::Scene => &mut self.scene,
        }
    }

    pub fn has_trait(&self, action: i16, bit: u8) -> bool {
        self.actions.get(action as usize).is_some_and(|a| a.traits & bit != 0)
    }

    /// `frames[action][step]`: the number of a sprite, or END
    pub fn frame(&self, action: i16, step: i16) -> u16 {
        self.actions.get(action as usize).and_then(|a| a.frames.get(step as usize)).copied().unwrap_or(END)
    }

    pub fn add_score(&mut self, points: i16) {
        self.score = self.score.wrapping_add(points);
    }

    pub fn load_level(&mut self) {
        self.freed = false;
        self.extra_sparks = 0;
        self.log = None;
        self.sound(Sound::Free);
        self.signs = List::new(1);
        self.dropped = List::new(1);
        let Some(mut r) = self.eggs.find(b'L', self.level as u8, self.level_set) else {
            fatal_error("Can't find level", &self.level.to_string())
        };
        let l = egg::level(&mut r);
        self.hole_anim = l.hole_anim;
        self.tool_count = l.tools.len() as u8;
        self.tool_ids = if l.tools.is_empty() { vec![0] } else { l.tools.iter().map(|&t| t as i16).collect() };
        let spare = if l.tools.contains(&80) { 16 } else { 0 };
        self.tools = List::new(l.things.len() + spare);
        self.tools.keep_order = true;
        self.homes = 0;
        self.needed = 0;
        let mut random_ducks = 0;
        let mut has_mine = false;
        for &(x, y, kind) in &l.things {
            let (x, y, kind) = (x as i32, y as i32, kind as i16);
            let mut speed = 5;
            match kind {
                79 => random_ducks = 16,
                66 => has_mine = true,
                77 if !self.cheats[9] && self.level == self.return_level => continue,
                6..=10 => {
                    self.homes = self.homes.wrapping_add(1);
                    speed = kind - 5;
                    self.needed += speed;
                }
                _ => (),
            }
            if ![81, 79, 66, 77].contains(&kind) && self.has_trait(kind, 2) {
                self.extra_sparks += 2;
                self.signs.add(x, y, kind, 5);
            } else {
                self.tools.add(x, y, kind, speed);
            }
        }
        let rocket = self.tools.first().action == 81;
        let count = l.ducks.len();
        self.ducks_left = count as u16;
        self.ducks = List::new(count + random_ducks + if rocket { 8 } else { 0 });
        self.extras = List::new(if has_mine { count + 5 } else { 5 });
        for &(x, y) in &l.ducks {
            self.ducks.add(x as i32, y as i32, 4, 0);
        }
        if rocket {
            self.ducks.add(160, 100, 83, 0);
            self.ducks.items[0].dx = ((self.rng.rand() & 2) - 1) as i8;
            self.ducks_left += 1;
        }
        self.ducks_left += random_ducks as u16 >> 1;
        if random_ducks == 0 && (l.leader as usize) < self.ducks.count {
            self.ducks.current = l.leader as i16;
            self.ducks.items[l.leader as usize].set_action(1);
        }
        self.level_name = l.name;
        self.flags = l.flags.map(|f| f != 0);
        self.back_speed = l.back_speed as i8;
        self.time_unit = l.time_unit as i16;
        // The original means "if there is a leader" but leaves out duck 0. Without a leader it writes
        // behind the list; the port does not.
        if self.ducks.current != 0 {
            if let Some(leader) = self.ducks.chosen() {
                self.ducks.items[leader].dx = l.direction as i8 - 1;
            }
        }
        self.music = l.music;
        self.bonus_level = l.bonus_level;
        self.tint = l.tint;
        self.solids.clear();
        for &(id, x, y) in &l.solids {
            let image = self.load_image(b'Q', id, 80, false, self.level_set);
            let Some(image) = image.or_else(|| self.load_image(b'Q', id, 80, false, 0)) else {
                fatal_error("Can't load solid object image", &id.to_string())
            };
            self.solids.push(Solid { image, x: x as i32, y: y as i32, id });
        }
        self.world = Image::with_border(l.width as i32 * 20, l.height as i32 * 20, 1, 1, 10);
        let tiles = self.load_image(b'T', l.tile_set, 16, false, self.level_set);
        let Some(tiles) = tiles.or_else(|| self.load_image(b'T', l.tile_set, 16, false, 0)) else {
            fatal_error("Can't load tiles", &l.tile_set.to_string())
        };
        for y in 0..self.world.height {
            for x in 0..self.world.width {
                let tile = l.map[(y / 20 * l.width as i32 + x / 20) as usize] as i32;
                self.world.set(x, y, tiles.get(x % 20, y % 20 + tile * 20));
            }
        }
        self.paste_solids();
        for _ in 0..random_ducks >> 1 {
            loop {
                let x = (self.rng.rand() & 255) as i32 + 32;
                let y = (self.rng.rand() & 63) as i32 + 2;
                if self.world.get(x, y) == 0 {
                    self.ducks.add(x, y, 4, 0);
                    break;
                }
            }
        }
        self.load_background(l.background, self.level_set);
        self.font.colors[1] = 111;
        let (w, h) = (self.video.width, self.video.height - 40);
        let x = if self.world.width > w { 0 } else { (w - self.world.width) >> 1 };
        let y = if self.world.height > h { 0 } else { (h - self.world.height) >> 1 };
        self.game_view = View::new(y, h - y, x, w - x);
        if self.levels[VOLUME] != 0 {
            for number in l.ambient {
                self.sound(Sound::LoadAmbient(number, self.levels[VOLUME], self.level_set));
            }
        }
    }

    /// `free_level()`, as far as it can be noticed
    pub fn free_level(&mut self) {
        self.freed = true;
        self.flags[0] = false;
        self.flags[3] = false;
        self.sound(Sound::Rate(11000));
    }

    fn paste_solids(&mut self) {
        for s in &self.solids {
            self.world.paste_solid(s);
        }
    }

    // -- digging

    fn move_shot(&mut self, mut shot: Shot, dx: i32) -> Shot {
        if shot.on {
            if shot.y >= self.world.height || shot.x < 0 {
                shot.on = false;
            } else {
                for _ in 0..self.shot_steps {
                    if shot.on && self.world.get(shot.x, shot.y) != 0 {
                        self.play_effect(17, 1);
                        shot.on = false;
                    }
                    shot.x += dx;
                    shot.y += self.shot_fall;
                }
            }
        }
        shot
    }

    fn move_shots(&mut self) {
        let (left, right) = (self.shot_left, self.shot_right);
        self.shot_left = self.move_shot(left, -1);
        self.shot_right = self.move_shot(right, 1);
        self.digging = self.left_was_on || self.right_was_on;
        if self.left_was_on {
            self.paste_hole(left);
        }
        if self.right_was_on && left.x != right.x {
            self.paste_hole(right);
        }
        self.left_was_on = self.shot_left.on;
        self.right_was_on = self.shot_right.on;
    }

    fn paste_hole(&mut self, at: Shot) {
        let n = self.rng.rand() as usize % self.holes.len().max(1);
        if let Some(f) = self.holes.get(n) {
            self.world.paste_frame(at.x, at.y, f);
        }
    }

    pub fn continue_digging(&mut self) {
        if self.digging && !self.tool_flying {
            match self.digger {
                12 | 25 => self.move_shots(),
                _ => self.digging = false,
            }
        }
    }

    /// Digging far below the ground annoys somebody, and the third time is the last
    fn check_depth(&mut self, x: i32, y: i32) {
        let (mut depth, mut hard) = (0, 0);
        let mut y = y + 1;
        while y < self.world.height && hard < 16 {
            if self.world.get(x, y) < 200 {
                hard += 1;
            }
            y += 1;
            depth += 1;
        }
        if depth > 28 {
            self.show_text(41 + self.sinks as usize, None);
            self.sinks += 1;
            if self.sinks == 3 {
                self.kill_all();
            } else {
                self.play_effect(45, 1);
            }
        }
    }

    /// A tool has hit the ground
    pub fn use_tool(&mut self, x: i32, y: i32, action: i16) {
        self.digger = action;
        self.digging = true;
        match action {
            54 | 24 => {
                self.play_effect(9, 1);
                self.extras.add(x, y, 23, 0);
                if let Some(f) = self.sprites.get(self.frame(23, 0) as usize) {
                    self.world.cut_out(x, y, f);
                }
                self.paste_solids();
                self.digging = false;
            }
            12 | 25 => {
                self.check_depth(x, y);
                let pointed = action == 12;
                self.shot_left = Shot { x, y: y - 1, on: true };
                self.shot_right = self.shot_left;
                self.shot_steps = 4 - pointed as i32;
                self.shot_fall = pointed as i32;
                self.left_was_on = true;
                self.right_was_on = true;
            }
            _ => {
                self.play_effect(if action == 14 { 34 } else { 14 }, 1);
                self.digging = false;
                if let Some(f) = self.sprites.get(self.frame(action, 0) as usize) {
                    self.world.paste_frame(x, y, f);
                }
            }
        }
    }

    // -- sparks, and the end of ducks

    pub fn add_sparks(&mut self, x: i32, y: i32, count: i32) {
        for _ in 0..count {
            if self.sparks.len() < self.spark_max {
                let dx = (self.rng.rand() & 15) - 7;
                let dy = -7 - (self.rng.rand() & 15);
                let color = SPARK_COLORS[self.rng.rand() as usize & 7];
                let size = (self.rng.rand() & 1) as u8 + 1;
                self.sparks.push(Spark { x: (x << 3) as u32, y: (y << 3) as u32, dx, dy, color, size });
            }
        }
    }

    pub fn move_sparks(&mut self) {
        let gore = self.option(GORE);
        let mut i = 0;
        while i < self.sparks.len() {
            let s = &mut self.sparks[i];
            s.x = s.x.wrapping_add(s.dx as u32);
            s.y = s.y.wrapping_add(s.dy as u32);
            s.dy += 1;
            if s.x > (self.world.width << 3) as u32 || s.y > (self.world.height << 3) as u32 {
                self.sparks.swap_remove(i);
                continue;
            }
            let (x, y) = ((s.x >> 3) as i32, (s.y >> 3) as i32);
            if self.world.get(x, y) != 0 {
                if gore {
                    self.world.set(x, y, s.color);
                }
                s.dy = 8;
                s.size -= 1;
                if s.size == 0 {
                    self.sparks.swap_remove(i);
                    continue;
                }
            }
            i += 1;
        }
    }

    pub fn draw_sparks(&mut self) {
        let v = self.game_view;
        for s in &self.sparks {
            let x = (s.x >> 3) as i32 - v.x + v.left;
            let y = (s.y >> 3) as i32 - v.y + v.top;
            if x >= v.left && x < v.right && y >= v.top && y < v.bottom {
                self.video.put_dot(x, y, s.color);
            }
        }
    }

    pub fn kill_duck(&mut self, duck: &mut Thing, always: bool, noise: bool) {
        if (always || !self.cheats[2]) && duck.action != 3 {
            self.ducks_left = self.ducks_left.wrapping_sub(1);
            if noise {
                self.play_effect(5, 1);
            }
            duck.set_action(3);
            duck.dx = 0;
            self.add_sparks(duck.x, duck.y, 40);
        }
    }

    pub fn kill_all(&mut self) {
        for i in 0..self.ducks.count {
            let mut duck = self.ducks.items[i];
            self.kill_duck(&mut duck, true, false);
            self.ducks.items[i] = duck;
        }
        if !self.all_dead {
            self.play_effect(5, 1);
        }
        self.all_dead = true;
    }

    // -- movement

    pub fn move_list(&mut self, id: Id) {
        let mut i = 0;
        while i < self.list(id).count {
            self.move_thing(id, i, false, false);
            i += 1;
        }
    }

    /// Nothing that happens here touches the same place of the same list, so the thing can be
    /// taken out while it moves.
    pub fn move_thing(&mut self, id: Id, place: usize, flying: bool, remote: bool) {
        let mut t = self.list(id).items[place];
        self.move_it(&mut t, flying, remote);
        self.list(id).items[place] = t;
    }

    fn move_it(&mut self, t: &mut Thing, flying: bool, remote: bool) {
        let mut limit = 4;
        match self.actions.get(t.action as usize).map_or(0, |a| a.fall_kind) {
            4 => limit = 0,
            3 => {
                t.y -= 1;
                return;
            }
            2 => return,
            1 => limit = 2,
            _ => (),
        }
        let sign = |a: i32| a.signum() as i8;
        let mut run = true;
        match t.action {
            74 => {
                t.y -= 1;
                if t.y == 0 {
                    t.set_action(2);
                } else if self.world.get(t.x, t.y) != 0 {
                    t.speed = 1;
                } else if t.speed != 0 {
                    t.set_action(2);
                }
                return;
            }
            82 => t.dy = -4,
            83 => (),
            37 => {
                t.timer += 1;
                if t.timer == 33 {
                    t.set_action(38);
                    t.timer = 0;
                }
            }
            38 => {
                t.timer += 2;
                if t.timer >= 10 {
                    t.set_action(34);
                    t.timer = 0;
                }
            }
            30 => {
                if self.all_dead {
                    self.kill_duck(t, true, false);
                }
                limit = -1;
            }
            54 => t.dy = -2,
            79 | 81 => {
                limit = 0;
                t.dx = ((self.mouse_x + 4 - t.x) >> 3) as i8;
            }
            1 => {
                if remote {
                    t.dx = self.demo_dir;
                    run = t.dx != 0;
                } else {
                    t.dx = sign(self.mouse_x - t.x);
                    run = self.button_run;
                }
                t.timer = 0;
            }
            28 | 64 => t.dx = (t.fall < 15) as i8 + 1,
            51 | 65 => t.dx = -((t.fall < 15) as i8) - 1,
            2 => {
                let ahead = t.leader.map_or(0, |(id, i)| self.list(id).items.get(i).map_or(0, |l| l.old_x));
                t.dx = sign(ahead - t.lag as i32 * t.dir as i32 - t.x);
                run = t.group != 0;
                t.timer = 0;
            }
            4 if self.flags[1] => {
                let free = |dx: i32| (self.world.get(t.x + dx, t.y + 1) == 0) as i16;
                let down = free(2) - free(-2);
                if t.dy < 4 {
                    if self.rng.rand() & 3 == 0 {
                        // both tests, one after the other, as there
                        t.speed -= (t.speed > 0) as i16;
                        t.speed += (t.speed < 0) as i16;
                    }
                } else {
                    t.timer = 5;
                }
                t.speed = (t.speed + 2 * down).clamp(-12, 12);
                let before = t.dx;
                t.dx = sign(t.speed as i32);
                if t.dx != before {
                    if t.timer != 0 {
                        t.dx = 0;
                        t.speed = 0;
                    }
                    t.timer = 0;
                } else if t.timer != 0 {
                    t.timer -= 1;
                }
            }
            4 => run = false,
            67 => self.add_sparks(t.x, t.y, 1),
            _ => {
                if self.has_trait(t.action, 1) {
                    if t.dx == 0 {
                        t.dx = if self.ducks_right { 1 } else { -1 };
                    }
                } else {
                    run = false;
                }
            }
        }
        if !run {
            t.dx = 0;
        }
        if t.dy < limit {
            t.dy += 1;
        }
        let start = (t.dy >> 1) as i32;
        let mut dx = t.dx as i32;
        let mut lowest = -5;
        let (mut done, mut tried, mut hit) = (false, false, false);
        while !done {
            let mut dy = t.dy;
            hit = false;
            if dx == 0 {
                done = true;
                match t.action {
                    30 => {
                        self.play_effect(1, 1);
                        t.set_action(0);
                        self.ducks.add(t.x, t.y, 2, 0);
                    }
                    82 | 83 => {
                        t.set_action(83);
                        self.use_tool(t.x, t.y, 24);
                        self.add_score(5);
                        t.dx = -t.dx;
                    }
                    a => {
                        if self.has_trait(a, 1) {
                            t.dx = -t.dx;
                        }
                    }
                }
            }
            let mut i = start;
            while i > lowest {
                if tried {
                    dy = (i << 1) as i8;
                }
                tried = true;
                if self.world.get(t.x + dx, t.y + i) == 0 {
                    // The way there must be free too; above the start one place is looked at.
                    let clear = (0.min(i - 1)..i).all(|k| self.world.get(t.x + dx, t.y + k) == 0);
                    if clear {
                        t.x = (t.x + dx).clamp(0, self.world.width - 1);
                        t.y += i;
                        t.dy = dy;
                        t.fall = t.fall.wrapping_add(1);
                        done = true;
                        break;
                    }
                } else {
                    hit = true;
                }
                i -= 1;
            }
            lowest = 0;
            dx -= t.dx as i32;
        }
        if t.action != 0 && hit {
            if flying {
                self.use_tool(t.x, t.y, t.action);
                t.set_action(0);
                self.tool_flying = false;
            } else {
                self.land(t);
            }
        }
        if t.y >= self.world.height + 10 - 2 || t.y <= 1 {
            self.leave_world(t);
            t.set_action(0);
            if flying {
                self.tool_flying = false;
            }
        }
    }

    fn land(&mut self, t: &mut Thing) {
        match t.action {
            1 | 2 | 4 | 28 | 51 | 64 | 65 if t.fall > 50 => self.kill_duck(t, false, true),
            28 | 51 => {
                t.set_action(1);
                t.dx = 0;
            }
            64 | 65 => {
                t.set_action(2);
                t.dx = 0;
            }
            57 | 75 if t.fall > 8 => {
                self.play_effect(24, 1);
                t.set_action(75);
                self.fuse = 0;
            }
            49 => {
                t.set_action(50);
                self.play_effect(16, 3);
                self.add_sparks(t.x, t.y, 40);
            }
            83 => {
                t.set_action(82);
                self.use_tool(t.x, t.y, 24);
                self.add_score(5);
            }
            67..=69 if t.fall > 8 => {
                let up = 2 - (t.fall >> 2) as i32 - (self.rng.rand() & 3) as i32;
                t.dy = (up as i8).max(-8);
                t.set_action(67);
            }
            67 => t.set_action((self.rng.rand() & 1) + 68),
            _ => (),
        }
        t.fall = 0;
    }

    /// Something has fallen out below, or has reached the top
    fn leave_world(&mut self, t: &mut Thing) {
        match t.action {
            6..=10 => self.home_lost = true,
            1 | 2 | 4 | 28 | 30 | 32 | 33 | 51 | 64 | 65 | 74 => {
                self.play_effect(7, 1);
                self.ducks_left = self.ducks_left.wrapping_sub(1);
            }
            19 => self.play_effect(37, 1),
            40 => self.play_effect(36, 1),
            82 | 83 => {
                t.set_action(83);
                if !self.all_dead && !self.ducks.add(self.tools.first().x, 100, 84, 0) {
                    self.ducks_left = self.ducks_left.wrapping_sub(1);
                }
            }
            57 | 70 | 71 | 75 => {
                self.play_effect(25, 1);
                self.add_score(25);
                self.show_text(45, None);
                self.fuse = 0;
            }
            _ => (),
        }
    }

    /// Line the free ducks up behind a leader, the nearest one first
    fn line_up(&mut self, id: Id, place: usize, distance: i32) {
        let leader = &mut self.list(id).items[place];
        if leader.dx != 0 {
            leader.dir = leader.dx;
        }
        let mut before = (id, place);
        for number in 1..=self.ducks.count {
            let Thing { x, y, dir, .. } = self.list(before.0).items[before.1];
            if number == 1 && dir == 0 {
                return;
            }
            let (mut best, mut next) = (distance, None);
            for (i, d) in self.ducks.items[..self.ducks.count].iter().enumerate() {
                let away = (d.x - x).abs() + ((d.y - y).abs() >> 1);
                if i as i16 != self.ducks.current && away < best && d.group == 0 {
                    (best, next) = (away, Some(i));
                }
            }
            let Some(next) = next else { return };
            let d = &mut self.ducks.items[next];
            if d.action == 4 {
                d.set_action(2);
            }
            (d.dir, d.lag, d.group, d.leader) = (dir, 8, number as u8, Some(before));
            before = (Id::Ducks, next);
        }
    }

    pub fn line_up_all(&mut self) {
        for d in &mut self.ducks.items[..self.ducks.count] {
            d.group = 0;
            if d.action == 2 {
                d.set_action(4);
            }
        }
        if self.signs.count != 0 {
            self.line_up(Id::Signs, 0, 50);
        }
        if let Some(leader) = self.ducks.chosen() {
            self.line_up(Id::Ducks, leader, 50);
        }
    }

    // -- contacts

    /// What happens where a duck and a tool meet
    pub fn touch_things(&mut self) {
        for i in 0..self.ducks.count {
            if ![1, 2, 4, 64, 65, 83].contains(&self.ducks.items[i].action) {
                continue;
            }
            for k in 0..self.tools.count {
                let (d, t) = (self.ducks.items[i], self.tools.items[k]);
                let reach = self.actions.get(t.action as usize).map_or(0, |a| a.reach) as i32;
                if (d.x - t.x).abs() < reach && (d.y - t.y).abs() < 3 && d.action != 0 {
                    let (mut d, mut t) = (d, t);
                    self.touch(&mut d, &mut t, k);
                    self.ducks.items[i] = d;
                    self.tools.items[k] = t;
                }
            }
        }
    }

    fn lose_duck(&mut self, d: &mut Thing, action: i16) {
        d.set_action(action);
        self.ducks_left = self.ducks_left.wrapping_sub(1);
    }

    /// A duck is home
    fn save_duck(&mut self, d: &mut Thing, noise: i16) {
        self.lose_duck(d, 0);
        self.needed -= 1;
        d.y = -40;
        self.play_effect(noise, 1);
        self.add_score((self.combo_time >> 4) + (self.bonus_time >> 8) + 5);
        self.combo_time = 160;
    }

    fn touch(&mut self, d: &mut Thing, t: &mut Thing, k: usize) {
        let leads = d.action == 1;
        match t.action {
            81 => {
                d.set_action(82);
                let away = ((d.x - t.x).abs() >> 3) + 1;
                d.dx = if d.x > t.x { away } else { -away } as i8;
                self.play_effect(4, 1);
            }
            46 if leads => {
                self.play_effect(13, 1);
                t.set_action(47);
                self.add_score(20);
            }
            6..=10 if !leads => {
                self.save_duck(d, 4);
                t.set_action(26);
                t.speed -= 1;
            }
            72 if !leads => {
                self.play_effect(31, 1);
                t.set_action(73);
                d.set_action(74);
                (d.speed, d.dy, d.x, d.y) = (0, -4, t.x, t.y);
                self.add_score(30);
            }
            31 if !leads && d.dx != 0 => {
                d.set_action(0);
                t.set_action(30);
                t.dx = d.dx.signum();
                t.dy = -1;
                self.play_effect(20, 1);
                self.add_score(20);
            }
            11 | 88 => self.kill_duck(d, false, true),
            77 if leads => {
                d.set_action(78);
                self.play_effect(42, 1);
            }
            57 | 75 if !self.cheats[2] => {
                self.lose_duck(d, 0);
                t.set_action((t.dx == 1) as i16 + 70);
                self.play_effect(29, 1);
                self.fuse = 50;
                self.tools.current = k as i16;
            }
            45 if !self.cheats[2] => {
                self.play_effect(15, 1);
                self.lose_duck(d, 53);
                d.dy = -5;
            }
            34 if !leads => {
                d.set_action(36);
                t.set_action(35);
                t.timer = 0;
            }
            89 => {
                self.add_score(10);
                t.set_action(90);
                self.play_effect(44, 1);
            }
            55 if leads => {
                d.x = t.x;
                let exit = self.tools.items.get(k + 1).copied().unwrap_or_default();
                (self.warp_x, self.warp_y) = (exit.x, exit.y);
                d.set_action(32);
                self.play_effect(10, 1);
            }
            56 if leads => t.set_action(59),
            66 if !self.cheats[2] => {
                self.lose_duck(d, 0);
                let n = self.extras.count;
                if self.extras.add(d.x, d.y - 10, 67, 0) {
                    self.extras.items[n].dy = -5 - (self.rng.rand() & 3) as i8;
                    self.extras.items[n].dx = ((self.rng.rand() & 1) << 1) as i8 - 1;
                }
                self.play_effect(30, 1);
            }
            60 if d.action != 64 && d.action != 65 => {
                (d.x, d.y) = (t.x, t.y);
                t.set_action(62);
                d.set_action(if leads { 51 } else { 65 });
                self.jump(d);
            }
            61 => {
                t.set_action(63);
                d.set_action(if leads { 28 } else { 64 });
                self.jump(d);
            }
            79 => self.save_duck(d, 20),
            _ => (),
        }
    }

    fn jump(&mut self, d: &mut Thing) {
        self.play_effect(27, 1);
        d.dy = -7;
        d.fall = 0;
    }

    /// The switch: traps go off, others come on
    fn toggle_traps(&mut self) {
        for t in &mut self.tools.items[..self.tools.count] {
            match t.action {
                45 => t.set_action(44),
                44 => t.set_action(45),
                _ => (),
            }
        }
    }

    // -- animation

    pub fn animate(&mut self, id: Id) {
        for i in 0..self.list(id).count {
            let t = &mut self.list(id).items[i];
            t.frame += 1;
            let mut t = *t;
            if self.frame(t.action, t.frame >> 1) == END {
                let mut go_on = true;
                match t.action {
                    84 => t.dx = ((self.rng.rand() & 2) - 1) as i8,
                    71 => t.dx = 1,
                    70 => t.dx = -1,
                    47 => self.toggle_traps(),
                    26 => t.dy = -4,
                    32 => {
                        (t.x, t.y) = (self.warp_x, self.warp_y);
                        (t.dy, t.fall, t.dir) = (0, 0, 0);
                    }
                    35 => t.y -= 10,
                    36 => {
                        self.kill_duck(&mut t, false, true);
                        go_on = self.cheats[2];
                    }
                    78 => {
                        self.ducks_left = self.ducks_left.wrapping_sub(1);
                        self.level_state = 1;
                        self.in_bonus = true;
                        self.return_level = self.level;
                    }
                    27 => {
                        t.set_action(t.speed + 5);
                        if t.speed <= 0 {
                            self.homes = self.homes.wrapping_sub(1);
                            if self.homes == 0 {
                                self.level_state = 1;
                            }
                            t.set_action(5);
                            self.show_text(44, None);
                            self.add_score(25);
                            self.play_effect(12, 1);
                        }
                    }
                    _ => (),
                }
                if go_on {
                    t.action = self.actions.get(t.action as usize).map_or(0, |a| a.next);
                    t.frame = 0;
                }
            }
            self.list(id).items[i] = t;
        }
    }

    /// One plane of all things of a list. This is also where a home that has flown away disappears.
    pub fn draw_list(&mut self, id: Id, view: View, shade: u8) {
        let mut last_marked = false;
        for i in 0..self.list(id).count {
            let mut t = self.list(id).items[i];
            let marked = t.action == 16 || t.action == 15;
            let step = t.frame >> 1;
            let mut y = t.y;
            let number = match t.action {
                54 => {
                    if t.speed != 1 {
                        y += 8;
                    }
                    self.frame(54, step) as i32
                }
                1 | 2 => {
                    let side = (t.dx as i32) << 2;
                    let base = (2 - t.action as i32) * 12 + 6 + self.walk_frame as i32;
                    if self.cheats[6] {
                        base + side
                    } else {
                        base - side
                    }
                }
                4 if t.dx != 0 => (t.dx < 0) as i32 + 123,
                4 => self.frame(4, step) as i32,
                38 => {
                    y -= t.timer as i32;
                    self.frame(38, step) as i32
                }
                _ => {
                    if t.action == 5 && t.y < 0 {
                        t.set_action(0);
                        self.list(id).items[i] = t;
                    }
                    let turned = t.dx == if self.cheats[6] { -1 } else { 1 };
                    let other = self.has_trait(t.action, 4) && turned;
                    self.frame(t.action + other as i16, t.frame >> 1) as i32
                }
            };
            if let Some(f) = self.sprites.get(number as usize) {
                let (x, y) = ((t.x - view.x) as i16 as i32, y - view.y);
                if last_marked {
                    self.video.draw_outline(f, x, y as i16 as i32, &view);
                }
                self.video.draw_frame(f, x, y, &view, shade);
            }
            last_marked = marked;
        }
    }

    // -- the pointer and the tools

    /// What the pointer points at
    fn find_near(&mut self, id: Id) {
        let (mx, my) = (self.mouse_x, self.mouse_y);
        let list = self.list(id);
        let mut best = 12;
        let mut near = None;
        for (i, t) in list.items[..list.count].iter().enumerate() {
            let d = (t.x - mx).abs() + (t.y - my - 6).abs();
            if d < best {
                (best, near) = (d, Some(i));
            }
        }
        self.near_index = near.map_or(-1, |i| i as i16);
        self.near_thing = near.map(|i| (id, i));
        if let Some(i) = near {
            let Thing { x, y, .. } = self.list(id).items[i];
            let mark = &mut self.dropped.items[0];
            mark.set_action(17);
            (mark.x, mark.y) = (x, y);
        }
        self.dropped.count = near.is_some() as usize;
    }

    /// Some tools are for a duck or a thing near the pointer
    pub fn look_near(&mut self) {
        match self.tool {
            18 => self.find_near(Id::Ducks),
            80 => self.find_near(Id::Tools),
            21 if !self.digging && !self.tool_flying => {
                if !self.picked {
                    self.find_near(Id::Signs);
                }
                self.picked = false;
            }
            _ => (),
        }
    }

    pub fn has_tool(&self, wanted: i16) -> bool {
        self.tool_ids[..self.tool_count as usize].contains(&wanted)
    }

    pub fn has_sign(&self) -> bool {
        self.tool_ids[..self.tool_count as usize].iter().any(|&t| self.has_trait(t, 2))
    }

    pub fn write_log(&mut self, what: &str) {
        let ticks = self.ticks;
        if let Some((_, log)) = &mut self.log {
            *log += &format!("{ticks:05} {what}\r\n");
        }
    }

    /// Use the chosen tool at this place
    pub fn place_tool(&mut self, x: i32, y: i32) {
        let y = y.max(1);
        self.write_log(&format!("DROP {x} {y}"));
        let free = self.world.get(x, y) == 0;
        let y = y + 1;
        let near = self.near_thing.and_then(|(id, i)| self.list(id).items.get(i).copied());
        let chosen = self.ducks.chosen();
        let leads = chosen.is_some_and(|i| self.ducks.items[i].action == 1);
        match self.tool {
            13 if free => match chosen {
                Some(leader) => {
                    if leads {
                        self.play_effect(10, 1);
                        (self.warp_x, self.warp_y) = (x, y);
                        self.ducks.items[leader].set_action(32);
                    }
                }
                None => {
                    self.show_text(74, None);
                    self.play_effect(23, 1);
                }
            },
            13 => (),
            21 => {
                if let (Some(t), Some((id, i))) = (near, self.near_thing) {
                    match t.action {
                        19 => {
                            self.use_tool(t.x, t.y, 24);
                            self.list(id).items[i].set_action(0);
                        }
                        40 => {
                            self.list(id).items[i].set_action(49);
                            self.add_sparks(t.x, t.y, 40);
                            self.play_effect(6, 3);
                        }
                        _ => self.play_effect(23, 1),
                    }
                }
                self.dropped.count = 0;
                self.picked = true;
            }
            18 => {
                if self.ducks.current != self.near_index && (chosen.is_none() || leads) {
                    if let Some(leader) = chosen {
                        self.ducks.items[leader].set_action(2);
                    }
                    // read again: the old leader may be the one that is near
                    let near = self.near_thing.and_then(|(id, i)| self.list(id).items.get(i).copied());
                    if near.is_some_and(|t| t.action == 2 || t.action == 4) && self.near_index >= 0 {
                        self.ducks.current = self.near_index;
                        if let Some(t) = self.ducks.items.get_mut(self.near_index as usize) {
                            t.set_action(1);
                            t.dir = 0;
                        }
                        self.play_effect(19, 1);
                    } else {
                        self.ducks.current = NONE;
                        self.play_effect(20, 1);
                    }
                }
            }
            80 => {
                if let (Some(t), Some((id, i))) = (near, self.near_thing) {
                    if t.action != 23 && t.action != 0 {
                        self.fuse = 0;
                        self.list(id).items[i].set_action(23);
                        self.add_score((self.ducks.count << 3) as i16);
                        self.play_effect(9, 1);
                    }
                }
            }
            82 => {
                if !self.all_dead {
                    if self.ducks.add(self.tools.first().x, 100, 84, 0) {
                        self.ducks_left = self.ducks_left.wrapping_add(1);
                    } else {
                        self.play_effect(23, 1);
                    }
                }
            }
            tool if self.has_trait(tool, 2) => {
                if !free {
                    self.play_effect(23, 1);
                } else if self.signs.add(x, y, tool, 5) {
                    self.play_effect((tool == 40) as i16 + 35, 1);
                } else {
                    self.show_text(75, None);
                    self.play_effect(23, 1);
                }
            }
            tool if free && tool != 0 => {
                self.play_effect(8, 1);
                self.dropped.add(x, y, tool, 5);
                self.tool_flying = true;
            }
            _ => self.play_effect(23, 1),
        }
    }
}
