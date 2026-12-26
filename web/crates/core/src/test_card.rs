//! A moving picture until the game itself is there (phase 0).
use crate::host::{flip_page, Shared};

pub async fn run(machine: Shared) {
    let mut t = 0i16;
    loop {
        {
            let mut m = machine.borrow_mut();
            for c in 0..256usize {
                m.video.dac[c * 3] = (c >> 2) as u8;
                m.video.dac[c * 3 + 1] = (c & 63) as u8;
                m.video.dac[c * 3 + 2] = 63 - (c >> 2) as u8;
            }
            let (w, h) = (m.video.width, m.video.height);
            for p in 0..4 {
                m.video.plane = p;
                for y in 0..h {
                    for x in 0..w {
                        let bar = x == t % w;
                        m.video.put_dot(x, y, if bar { 255 } else { ((x ^ y) + t) as u8 >> 1 });
                    }
                }
            }
        }
        flip_page(&machine).await;
        t = (t + 1) & 0x3fff;
    }
}
