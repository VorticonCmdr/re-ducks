//! Writes down the state at every `flip_page()`, in the format of tools/oracle.py.
use crate::game::Game;
use crate::things::List;
use std::fmt::Write;

#[derive(Default)]
pub struct Trace {
    pub lines: Vec<String>,
    pub sounds: Vec<(i16, i16)>,
}

pub fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |c, &b| {
        (0..8).fold(c ^ b as u32, |c, _| if c & 1 != 0 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 })
    })
}

fn list(s: &mut String, name: char, l: &List) {
    let _ = write!(s, " {name}@{}", l.current);
    for t in &l.items[..l.count] {
        let _ = write!(
            s,
            "[{},{},{},{},{},{},{},{},{},{},{},{},{},{}]",
            t.x, t.y, t.old_x, t.old_y, t.dx, t.dy, t.dir, t.speed, t.group, t.frame, t.fall, t.timer, t.action, t.last_action
        );
    }
}

impl Game {
    pub fn trace_line(&self) {
        let Some(t) = &self.trace else { return };
        let mut t = t.borrow_mut();
        let sounds: Vec<String> = t.sounds.drain(..).map(|(n, i)| format!("{n}:{i}")).collect();
        let mut s = format!(
            "{} {} r{:08x} s{} l{} t{} d{} v{},{} m{},{} c{:08x} p{:08x} a{}",
            t.lines.len() + 1,
            self.ticks,
            self.rng.0,
            self.score,
            self.lives,
            self.time_left,
            self.ducks_left as i16,
            self.game_view.x,
            self.game_view.y,
            self.mouse_x,
            self.mouse_y,
            crc32(&self.video.dac),
            crc32(&self.video.page(self.video.page_drawn)),
            sounds.join(",")
        );
        for (name, l) in [
            ('d', &self.ducks),
            ('e', &self.extras),
            ('t', &self.tools),
            ('D', &self.dropped),
            ('p', &self.pointer),
            ('s', &self.signs),
        ] {
            list(&mut s, name, l);
        }
        t.lines.push(s);
    }
}
