//! Ducks, without anything that belongs to a browser.
pub mod egg;
pub mod game;
pub mod host;
pub mod finale;
pub mod image;
pub mod level;
pub mod menu;
pub mod palette;
pub mod play;
pub mod replay;
pub mod rng;
pub mod scenes;
pub mod shell;
pub mod text;
pub mod things;
pub mod trace;
pub mod video;
pub mod viewer;

pub use host::{Input, Runner};
