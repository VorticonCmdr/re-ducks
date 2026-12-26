//! The browser's view of the game. In phase 2 it shows the blocks of a data file.
use ducks_core::egg::{self, Egg, Eggs, ALL};
use ducks_core::game::Game;
use ducks_core::viewer;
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
        let egg = Egg::new(name, data).map_err(|e| JsError::new(&e))?;
        Ok(Viewer { game: Game::new(Default::default(), Eggs(vec![egg]), false), pixels: vec![], width: 0, height: 0 })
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
