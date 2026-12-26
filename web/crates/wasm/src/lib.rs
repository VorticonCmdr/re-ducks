//! The browser's view of the game.
use ducks_core::Runner;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Ducks {
    runner: Runner,
    pixels: Vec<u8>,
}

#[wasm_bindgen]
impl Ducks {
    #[wasm_bindgen(constructor)]
    pub fn new(wide: bool) -> Ducks {
        Ducks { runner: Runner::test_card(wide), pixels: Vec::new() }
    }

    /// Run up to the next picture. False when the game has ended.
    pub fn frame(&mut self) -> bool {
        let going = self.runner.frame();
        self.runner.machine.borrow().video.to_rgba(&mut self.pixels);
        going
    }

    /// Seconds that the picture stays on the screen
    pub fn duration(&self) -> f64 {
        self.runner.duration()
    }

    /// Address of the picture in the memory of the module: RGBA
    pub fn pixels(&self) -> *const u8 {
        self.pixels.as_ptr()
    }

    pub fn width(&self) -> u32 {
        self.runner.machine.borrow().video.width as u32
    }

    pub fn height(&self) -> u32 {
        self.runner.machine.borrow().video.height as u32
    }
}
