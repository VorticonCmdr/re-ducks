//! Writes down the state at every `flip_page()`, in the format of tools/oracle.py.
use crate::game::Game;
use crate::things::List;
use std::fmt::Write;

#[derive(Default)]
pub struct Trace {
    pub lines: Vec<String>,
    pub sounds: Vec<(i16, i16)>,
    /// Everything for the ears, for sessions
    pub heard: Vec<String>,
    /// Write what oracle.py calls a session, for menus and scenes
    pub session: bool,
}

/// Tables to take 8 bytes at once: most of the time of the tests goes into checksums of pictures
const CRC: [[u32; 256]; 8] = {
    let mut t = [[0; 256]; 8];
    let mut i = 0;
    while i < 256 * 8 {
        let (table, n) = (i / 256, i % 256);
        if table == 0 {
            let mut c = n as u32;
            let mut bit = 0;
            while bit < 8 {
                c = if c & 1 != 0 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 };
                bit += 1;
            }
            t[0][n] = c;
        } else {
            let c = t[table - 1][n];
            t[table][n] = t[0][c as u8 as usize] ^ c >> 8;
        }
        i += 1;
    }
    t
};

pub fn crc32(data: &[u8]) -> u32 {
    let (parts, rest) = data.as_chunks::<8>();
    let crc = parts.iter().fold(!0, |c, part| {
        let v = u64::from_le_bytes(*part) ^ c as u64;
        (0..8).fold(0, |sum, i| sum ^ CRC[7 - i][(v >> (8 * i)) as u8 as usize])
    });
    !rest.iter().fold(crc, |c, &b| CRC[0][(c as u8 ^ b) as usize] ^ c >> 8)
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
    /// A checksum of the picture as red, green, blue: in the scenes some unused colours are undefined
    fn seen(&self, page: u16) -> u32 {
        let colors = self.video.dac.as_chunks::<3>().0;
        crc32(self.video.page(page).iter().map(|&dot| colors[dot as usize]).collect::<Vec<_>>().as_flattened())
    }

    fn session_line(&self, n: usize, sounds: &str) -> String {
        let digits = |v: &[u8]| v.iter().map(|x| x.to_string()).collect::<String>();
        let p = &self.pointer.items[0];
        format!(
            "{n} r{:08x} s{} l{} L{} i{}{}{} f{},{} m{},{} o{}{}{},{},{} P{:08x} V{:08x} a{sounds} p({},[({},{},{},{},{},{},{},{},{},{},{},{},{},{})])",
            self.rng.0,
            self.score,
            self.lives,
            self.level,
            self.playing as u8,
            self.in_bonus as u8,
            self.was_bonus as u8,
            self.fade,
            self.fade_dir,
            self.mouse_x,
            self.mouse_y,
            digits(&self.options),
            digits(&self.buttons),
            self.levels[0],
            self.levels[1],
            self.levels[2],
            self.seen(self.video.page_drawn),
            self.seen(self.video.page_shown),
            self.pointer.current,
            p.x, p.y, p.old_x, p.old_y, p.dx, p.dy, p.dir, p.speed, p.group, p.frame, p.fall, p.timer, p.action, p.last_action
        )
    }

    pub fn trace_line(&self) {
        let Some(t) = &self.trace else { return };
        let mut t = t.borrow_mut();
        let sounds: Vec<String> = t.sounds.drain(..).map(|(n, i)| format!("{n}:{i}")).collect();
        if t.session {
            let heard = std::mem::take(&mut t.heard).join(",");
            let line = self.session_line(t.lines.len() + 1, &heard);
            t.lines.push(line);
            return;
        }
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
            if self.freed { self.seen(self.video.page_drawn) } else { crc32(&self.video.dac) },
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
            if !self.freed || name == 'p' {
                list(&mut s, name, l);
            }
        }
        t.lines.push(s);
    }
}
