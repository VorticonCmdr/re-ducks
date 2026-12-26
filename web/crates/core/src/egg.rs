//! EGG files. The formats are in docs/formats.md.
use std::rc::Rc;

/// Any data file
pub const ALL: u8 = 0xff;

/// Ends the game with a message, like `fatal_error()`
pub fn fatal_error(message: &str, detail: &str) -> ! {
    if detail.is_empty() {
        panic!("OH NO: {message}")
    } else {
        panic!("OH NO: {message} ({detail})")
    }
}

/// Reads bytes like `fgetc()`: behind the end of the file it gives 255.
#[derive(Clone)]
pub struct Reader {
    data: Rc<[u8]>,
    pub at: usize,
}

impl Reader {
    pub fn new(data: Rc<[u8]>) -> Self {
        Reader { data, at: 0 }
    }

    pub fn byte(&mut self) -> u8 {
        let b = self.data.get(self.at).copied().unwrap_or(0xff);
        self.at += 1;
        b
    }

    pub fn word(&mut self) -> u16 {
        let high = self.byte();
        u16::from_be_bytes([high, self.byte()])
    }

    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.byte()).collect()
    }

    /// Strings are stored with 1 added to every character
    pub fn string(&mut self) -> Vec<u8> {
        let n = self.word();
        (0..n).map(|_| self.byte().wrapping_sub(1)).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Block {
    pub kind: u8,
    pub number: u16,
    /// From the start of the file
    pub offset: usize,
}

#[derive(Clone)]
pub struct Egg {
    pub name: String,
    pub data: Rc<[u8]>,
    pub blocks: Vec<Block>,
}

impl Egg {
    pub fn new(name: &str, data: Vec<u8>) -> Result<Egg, String> {
        let mut r = Reader::new(data.into());
        let count = r.word() as usize;
        let start = count * 7 + 2;
        if count == 0 || r.data.len() < start {
            return Err(format!("{name} is not an EGG file"));
        }
        let blocks: Vec<Block> = (0..count)
            .map(|_| {
                let (kind, number) = (r.byte(), r.word());
                let o = r.bytes(4);
                let offset = u32::from_le_bytes([o[0], o[1], o[2], o[3]]) as usize;
                Block { kind, number, offset: offset.saturating_add(start) }
            })
            .collect();
        if blocks.iter().any(|b| b.offset >= r.data.len()) {
            return Err(format!("{name} is not an EGG file, or it is damaged"));
        }
        Ok(Egg { name: name.into(), data: r.data, blocks })
    }

    pub fn open(&self, b: &Block) -> Reader {
        Reader { data: self.data.clone(), at: b.offset }
    }
}

/// The open data files; the first one is the primary file.
#[derive(Default)]
pub struct Eggs(pub Vec<Egg>);

impl Eggs {
    /// In one data file, or in all of them, the last one first. Also tells which file it was.
    pub fn find_in(&self, kind: u8, number: u8, set: u8) -> Option<(usize, Reader)> {
        let files = if set == ALL { 0..self.0.len() } else { set as usize..set as usize + 1 };
        files.rev().find_map(|i| {
            let egg = self.0.get(i)?;
            let b = egg.blocks.iter().find(|b| b.kind == kind && b.number == number as u16)?;
            Some((i, egg.open(b)))
        })
    }

    pub fn find(&self, kind: u8, number: u8, set: u8) -> Option<Reader> {
        self.find_in(kind, number, set).map(|x| x.1)
    }
}

/// A picture as it is stored
pub struct Picture {
    pub width: u16,
    pub height: u16,
    pub palette: Vec<u8>,
    pub pixels: Vec<u8>,
}

/// Pictures are stored in runs with up to 16 colours of their own
pub fn picture(r: &mut Reader) -> Picture {
    let (width, height) = (r.word(), r.word());
    let count = r.byte() as usize;
    let palette = r.bytes(count * 3);
    let size = width as usize * height as usize;
    let mut pixels = Vec::with_capacity(size);
    let (mut own, mut left, mut next) = (vec![], 0u16, None);
    for _ in 0..size {
        if left == 0 {
            own = r.bytes(16);
            next = None;
            left = r.word();
        }
        left = left.wrapping_sub(1);
        pixels.push(own[match next.take() {
            Some(n) => n,
            None => {
                let b = r.byte();
                next = Some(b as usize >> 4);
                b as usize & 15
            }
        }]);
    }
    Picture { width, height, palette, pixels }
}

/// One picture of an animation, or one letter of the menu font
#[derive(Clone)]
pub struct Frame {
    pub width: i32,
    pub height: i32,
    pub ox: i32,
    pub oy: i32,
    pub data: Vec<u8>,
}

pub struct Animation {
    pub frames: Vec<Frame>,
    pub first_color: u8,
    pub palette: Vec<u8>,
}

pub fn animation(r: &mut Reader) -> Animation {
    let frames = (0..r.word())
        .map(|_| {
            let (width, height, ox, oy) = (r.byte(), r.byte(), r.byte(), r.byte());
            let data = r.bytes(width as usize * height as usize);
            Frame { width: width as i32, height: height as i32, ox: ox as i32, oy: oy as i32, data }
        })
        .collect();
    let count = r.byte() as usize;
    let first_color = r.byte();
    Animation { frames, first_color, palette: r.bytes(count * 3) }
}

/// A shape, and the characters that use it
pub struct Shape {
    pub width: u8,
    pub height: u8,
    pub letters: Vec<u8>,
    pub data: Vec<u8>,
}

pub fn font(r: &mut Reader) -> Vec<Shape> {
    (0..r.byte())
        .map(|_| {
            let (width, height) = (r.byte(), r.byte());
            let letters = std::iter::from_fn(|| Some(r.byte()).filter(|&c| c != 0)).collect();
            Shape { width, height, letters, data: r.bytes(width as usize * height as usize) }
        })
        .collect()
}

pub fn texts(r: &mut Reader) -> Vec<Vec<u8>> {
    (0..r.byte()).map(|_| r.string()).collect()
}

/// 8 bits, mono, 11,000 samples a second
pub fn sound(r: &mut Reader) -> Vec<u8> {
    let n = r.word() as usize;
    r.bytes(n)
}

/// What is known about one action
#[derive(Clone, Default)]
pub struct Action {
    /// Numbers of the sprites. The original puts 999 behind the last one.
    pub frames: Vec<u16>,
    pub reach: u8,
    pub fall_kind: u8,
    pub tool_name: u8,
    pub traits: u8,
    pub next: i16,
}

pub fn actions(r: &mut Reader) -> Vec<Action> {
    (0..r.word())
        .map(|_| Action {
            frames: (0..r.word()).map(|_| r.word()).collect(),
            reach: r.byte(),
            fall_kind: r.byte(),
            tool_name: r.byte(),
            traits: r.byte(),
            next: r.word() as i16,
        })
        .collect()
}

pub struct Level {
    pub tile_set: u8,
    pub hole_anim: u8,
    pub width: u8,
    pub height: u8,
    pub map: Vec<u8>,
    pub background: u8,
    pub tools: Vec<u8>,
    /// x, y, action
    pub things: Vec<(u16, u16, u8)>,
    pub ducks: Vec<(u16, u16)>,
    pub leader: u8,
    pub name: Vec<u8>,
    pub flags: [u8; 7],
    pub back_speed: u8,
    pub time_unit: u16,
    /// 0 left, 1 stands, 2 right
    pub direction: u8,
    pub music: u8,
    pub ambient: Vec<u8>,
    /// number, x, y
    pub solids: Vec<(u8, u16, u16)>,
    pub bonus_level: u8,
    pub tint: [u8; 4],
}

pub fn level(r: &mut Reader) -> Level {
    let (tile_set, hole_anim, width, height) = (r.byte(), r.byte(), r.byte(), r.byte());
    Level {
        tile_set,
        hole_anim,
        width,
        height,
        map: r.bytes(width as usize * height as usize),
        background: r.byte(),
        tools: (0..r.byte()).map(|_| r.byte()).collect(),
        things: (0..r.byte()).map(|_| (r.word(), r.word(), r.byte())).collect(),
        ducks: (0..r.byte()).map(|_| (r.word(), r.word())).collect(),
        leader: r.byte(),
        name: r.string(),
        flags: std::array::from_fn(|_| r.byte()),
        back_speed: r.byte(),
        time_unit: r.word(),
        direction: r.byte(),
        music: r.byte(),
        ambient: (0..r.byte()).map(|_| r.byte()).collect(),
        solids: (0..r.byte()).map(|_| (r.byte(), r.word(), r.word())).collect(),
        bonus_level: r.byte(),
        tint: std::array::from_fn(|_| r.byte()),
    }
}

/// A rolling demo. The last number of each entry is the game step.
pub struct Demo {
    pub egg_id: Vec<u8>,
    pub egg_name: Vec<u8>,
    pub seed: u8,
    pub level: u8,
    pub drops: Vec<(i16, i16, i16)>,
    pub tools: Vec<(u8, i16)>,
    pub moves: Vec<(u8, i16)>,
}

pub fn demo(r: &mut Reader) -> Demo {
    Demo {
        egg_id: r.string(),
        egg_name: r.string(),
        seed: r.byte(),
        level: r.byte(),
        drops: (0..r.byte()).map(|_| (r.word() as i16, r.word() as i16, r.word() as i16)).collect(),
        tools: (0..r.byte()).map(|_| (r.byte(), r.word() as i16)).collect(),
        moves: (0..r.byte()).map(|_| (r.byte(), r.word() as i16)).collect(),
    }
}

/// An episode or a help text: name, first and last number
pub type Part = (Vec<u8>, u8, u8);

pub struct Info {
    pub version: u8,
    pub free_levels: u8,
    pub episodes: Vec<Part>,
    pub title: Vec<u8>,
    pub author: Vec<u8>,
    pub primary: u8,
    pub id: Vec<u8>,
    pub help: Vec<Part>,
    pub demos: u8,
}

pub fn info(r: &mut Reader) -> Info {
    let (version, free_levels) = (r.byte(), r.byte());
    let (episodes, help) = (r.byte(), r.byte());
    let parts = |r: &mut Reader, n: u8| (0..n).map(|_| (r.string(), r.byte(), r.byte())).collect();
    Info {
        version,
        free_levels,
        episodes: parts(r, episodes),
        title: r.string(),
        author: r.string(),
        primary: r.byte(),
        id: r.string(),
        help: parts(r, help),
        demos: r.byte(),
    }
}
