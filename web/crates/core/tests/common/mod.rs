//! The original's side of the comparison: web/traces, and the data file of the game.
use std::io::Read;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

pub fn main_egg() -> Vec<u8> {
    let path = root().join("game/Eggs/Main.egg");
    std::fs::read(&path).unwrap_or_else(|_| panic!("these tests need the data file of the game: {}", path.display()))
}

pub fn trace(name: &str) -> Vec<String> {
    let file = std::fs::File::open(root().join(format!("web/traces/{name}.txt.gz"))).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(file).read_to_string(&mut s).unwrap();
    s.lines().map(String::from).collect()
}

#[allow(dead_code)] // not every test uses it
pub fn crc(data: &[u8]) -> u32 {
    let mut c = flate2::Crc::new();
    c.update(data);
    c.sum()
}
