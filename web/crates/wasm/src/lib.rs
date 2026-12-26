//! The browser's view of the game, and of the blocks of a data file.
use ducks_core::egg::{self, Egg, Eggs, ALL};
use ducks_core::game::Game;
use ducks_core::{viewer, Runner};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = globalThis, js_name = ducksError)]
    fn ducks_error(message: &str);
}

/// `fatal_error()` ends the game with a panic; the page shows its message.
#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|info| {
        let p = info.payload();
        let text = p.downcast_ref::<String>().map(|s| s.as_str()).or(p.downcast_ref::<&str>().copied());
        ducks_error(&match text {
            Some(s) if s.starts_with("OH NO") => s.to_string(),
            _ => info.to_string(),
        });
    }));
}

fn open(name: &str, data: Vec<u8>) -> Result<Eggs, JsError> {
    Ok(Eggs(vec![Egg::new(name, data).map_err(|e| JsError::new(&e))?]))
}

/// Number and name of every level: "1: ...". The numbers have gaps.
#[wasm_bindgen]
pub fn levels(name: &str, data: Vec<u8>) -> Result<Vec<String>, JsError> {
    let eggs = open(name, data)?;
    Ok((1..=255)
        .filter_map(|n| {
            let name = egg::level(&mut eggs.find(b'L', n, ALL)?).name;
            Some(format!("{n}: {}", name.iter().map(|&c| c as char).collect::<String>()))
        })
        .collect())
}

/// Phase 3: levels without menus. A lost level starts again, a won one leads to the next.
#[wasm_bindgen]
pub struct Player {
    runner: Runner,
    level: Rc<Cell<i16>>,
    rgba: Vec<u8>,
}

#[wasm_bindgen]
impl Player {
    #[wasm_bindgen(constructor)]
    pub fn new(name: &str, data: Vec<u8>, level: i16, wide: bool, seed: u16) -> Result<Player, JsError> {
        let eggs = open(name, data)?;
        let shown = Rc::new(Cell::new(level));
        let now = shown.clone();
        let runner = Runner::new(move |host| async move {
            let mut g = Game::new(host, eggs, wide);
            (g.level, g.lives, g.smooth) = (level, 5, 2);
            g.rng.srand(seed);
            loop {
                now.set(g.level);
                g.seed = g.rng.rand() as u16;
                g.load_level();
                if g.play_level().await && !g.in_bonus && !g.was_bonus {
                    g.level += 1;
                    if g.eggs.find(b'L', g.level as u8, ALL).is_none() {
                        g.level = 1;
                    }
                }
            }
        });
        Ok(Player { runner, level: shown, rgba: vec![] })
    }

    /// Runs up to the next picture. Returns how long it stays, in seconds.
    pub fn frame(&mut self) -> f64 {
        self.runner.frame();
        let mut m = self.runner.machine.borrow_mut();
        m.sounds.clear(); // phase 6
        m.duration
    }

    /// Prepares the visible picture as RGBA and returns its address in the memory of the module
    pub fn pixels(&mut self) -> *const u8 {
        self.runner.machine.borrow().to_rgba(&mut self.rgba);
        self.rgba.as_ptr()
    }

    pub fn width(&self) -> i32 {
        self.runner.machine.borrow().width
    }

    pub fn height(&self) -> i32 {
        self.runner.machine.borrow().height
    }

    pub fn level(&self) -> i16 {
        self.level.get()
    }

    /// Movement of the mouse, in pixels of the game
    pub fn mouse(&self, dx: i32, dy: i32) {
        let input = &mut self.runner.machine.borrow_mut().input;
        input.dx += dx;
        input.dy += dy;
    }

    /// 0 left, 1 right, 2 middle
    pub fn button(&self, number: usize, down: bool) {
        let input = &mut self.runner.machine.borrow_mut().input;
        if let Some(b) = if down { &mut input.pressed } else { &mut input.released }.get_mut(number) {
            *b = true;
        }
    }

    /// A character, or 256 + scan code. Like the PC's keyboard buffer it holds 15 keys.
    pub fn key(&self, key: u16) {
        let keys = &mut self.runner.machine.borrow_mut().input.keys;
        if keys.len() < 15 {
            keys.push_back(key);
        }
    }
}

#[wasm_bindgen]
pub struct Viewer {
    game: Game,
    pixels: Vec<u8>,
    width: u32,
    height: u32,
}

#[wasm_bindgen]
impl Viewer {
    #[wasm_bindgen(constructor)]
    pub fn new(name: &str, data: Vec<u8>) -> Result<Viewer, JsError> {
        Ok(Viewer { game: Game::new(Default::default(), open(name, data)?, false), pixels: vec![], width: 0, height: 0 })
    }

    /// Kind and number of every block: "M 1", "M 2", ...
    pub fn blocks(&self) -> Vec<String> {
        self.game.eggs.0[0].blocks.iter().map(|b| format!("{} {}", b.kind as char, b.number)).collect()
    }

    /// Draws a block. False if it has no picture.
    pub fn show(&mut self, kind: char, number: u8) -> bool {
        let Some(image) = viewer::show(&mut self.game, kind as u8, number) else { return false };
        (self.width, self.height) = (image.width as u32, image.height as u32);
        self.pixels.clear();
        for c in image.pixels() {
            self.pixels.extend(&self.game.palette.bright[c as usize * 3..][..3]);
            self.pixels.push(255);
        }
        true
    }

    /// Samples of a sound: 8 bits with a sign, 11,000 a second
    pub fn sound(&self, number: u8) -> Vec<u8> {
        self.game.eggs.find(b'X', number, ALL).map_or(vec![], |mut r| egg::sound(&mut r))
    }

    /// Address of the picture in the memory of the module: RGBA
    pub fn pixels(&self) -> *const u8 {
        self.pixels.as_ptr()
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }
}
