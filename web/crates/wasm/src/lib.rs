//! The browser's view of the game, and of the blocks of a data file.
use ducks_core::egg::{self, Egg, Eggs, ALL};
use ducks_core::game::{Game, Sound};
use ducks_core::host::Machine;
use ducks_core::{viewer, Runner};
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

/// What a data file says about itself: title, author, and "1" if the game cannot do without it
#[wasm_bindgen]
pub fn describe(name: &str, data: Vec<u8>) -> Result<Vec<String>, JsError> {
    let mut r = open(name, data)?.find(b'Z', 1, ALL).ok_or_else(|| JsError::new(&format!("{name} is not a data file of Ducks")))?;
    let info = egg::info(&mut r);
    let text = |s: &[u8]| s.iter().map(|&c| c as char).collect::<String>();
    Ok(vec![text(&info.title), text(&info.author), (info.primary as u8).to_string()])
}

/// The whole game. Order of the calls: `add_egg` (the primary one first), `add_file`, `start`, then `frame` again and again.
#[wasm_bindgen]
#[derive(Default)]
pub struct Program {
    eggs: Vec<Egg>,
    files: Vec<(String, Vec<u8>)>,
    samples: Eggs,
    runner: Option<Runner>,
    rgba: Vec<u8>,
}

#[wasm_bindgen]
impl Program {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Program {
        Program::default()
    }

    pub fn add_egg(&mut self, name: &str, data: Vec<u8>) -> Result<(), JsError> {
        self.eggs.push(Egg::new(name, data).map_err(|e| JsError::new(&e))?);
        Ok(())
    }

    /// SETTINGS.DAT, and the saved games GAME1.SG to GAME5.SG
    pub fn add_file(&mut self, name: &str, data: Vec<u8>) {
        self.files.push((name.into(), data));
    }

    /// `seconds` is the time of day, from which the game takes its chance
    pub fn start(&mut self, seconds: u32) {
        let eggs = Eggs(std::mem::take(&mut self.eggs));
        self.samples = Eggs(eggs.0.clone());
        let files = std::mem::take(&mut self.files);
        let runner = Runner::new(move |host| async move {
            {
                let mut m = host.borrow_mut();
                m.files.extend(files);
                m.seconds = seconds;
            }
            let mut g = Game::new(host, eggs, false);
            (g.sound_on_card, g.autosave) = (true, true);
            g.read_settings();
            g.start().await;
            g.main().await;
        });
        self.runner = Some(runner);
    }

    fn machine(&self) -> std::cell::RefMut<'_, Machine> {
        self.runner.as_ref().expect("not started").machine.borrow_mut()
    }

    /// Runs up to the next picture. Returns how long it stays, in seconds, or -1 when the game has ended.
    pub fn frame(&mut self, seconds: u32) -> f64 {
        self.machine().seconds = seconds;
        if self.runner.as_mut().is_some_and(|r| r.frame()) { self.machine().duration } else { -1.0 }
    }

    /// Names of the files written since the last question
    pub fn written(&self) -> Vec<String> {
        std::mem::take(&mut self.machine().written)
    }

    pub fn file(&self, name: &str) -> Option<Vec<u8>> {
        self.machine().files.get(name).cloned()
    }

    pub fn in_level(&self) -> bool {
        self.machine().in_level
    }

    /// What there is to hear since the last question, four numbers each: see `Kind` in src/mixer.ts
    pub fn sounds(&self) -> Vec<i32> {
        let list = std::mem::take(&mut self.machine().sounds);
        list.into_iter()
            .flat_map(|s| match s {
                Sound::Play(n, index) => [0, n as i32, index as i32, 0],
                Sound::Loop(n, volume, set) => [1, n as i32, volume as i32, set as i32],
                Sound::StopLoop => [2, 0, 0, 0],
                Sound::LoadAmbient(n, volume, set) => [3, n as i32, volume as i32, set as i32],
                Sound::Ambient(n) => [4, n as i32, 0, 0],
                Sound::Free => [5, 0, 0, 0],
                Sound::Rate(r) => [6, r as i32, 0, 0],
            })
            .collect()
    }

    /// Samples of a sound: 8 bits with a sign. What a data file does not have comes from the first one.
    pub fn sample(&self, number: u8, set: u8) -> Vec<i8> {
        let found = self.samples.find(b'X', number, set).or_else(|| self.samples.find(b'X', number, 0));
        found.map_or(vec![], |mut r| egg::sound(&mut r).into_iter().map(|b| b as i8).collect())
    }

    /// Prepares the visible picture as RGBA and returns its address in the memory of the module
    pub fn pixels(&mut self) -> *const u8 {
        let mut rgba = std::mem::take(&mut self.rgba);
        self.machine().to_rgba(&mut rgba);
        self.rgba = rgba;
        self.rgba.as_ptr()
    }

    pub fn width(&self) -> i32 {
        self.machine().width
    }

    pub fn height(&self) -> i32 {
        self.machine().height
    }

    /// Movement of the mouse, in pixels of the game
    pub fn mouse(&self, dx: i32, dy: i32) {
        let mut m = self.machine();
        let input = &mut m.input;
        input.dx += dx;
        input.dy += dy;
    }

    /// 0 left, 1 right, 2 middle
    pub fn button(&self, number: usize, down: bool) {
        let mut m = self.machine();
        let input = &mut m.input;
        if let Some(b) = if down { &mut input.pressed } else { &mut input.released }.get_mut(number) {
            *b = true;
        }
    }

    /// A character, or 256 + scan code. Like the PC's keyboard buffer it holds 15 keys.
    pub fn key(&self, key: u16) {
        let mut m = self.machine();
        let keys = &mut m.input.keys;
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
