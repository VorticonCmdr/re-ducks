//! `rand()` of Borland's library. The order of the calls is part of the game.

pub struct Rng(pub u32);

impl Default for Rng {
    fn default() -> Self {
        Rng(1)
    }
}

impl Rng {
    pub fn srand(&mut self, seed: u16) {
        self.0 = seed as u32;
    }

    pub fn rand(&mut self) -> i16 {
        self.0 = self.0.wrapping_mul(0x015A_4E35).wrapping_add(1);
        (self.0 >> 16) as i16 & 0x7fff
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Written down from the original function in the emulator (tools/oracle.py).
    #[test]
    fn like_borland() {
        for (seed, expected) in [
            (1, [346, 130, 10982, 1090]),
            (42, [14544, 24056, 29925, 21512]),
            (65535, [19674, 22826, 13739, 4027]),
        ] {
            let mut r = Rng::default();
            r.srand(seed);
            assert_eq!([r.rand(), r.rand(), r.rand(), r.rand()], expected);
        }
    }
}
