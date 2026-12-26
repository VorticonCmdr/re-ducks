//! Running the game picture by picture.
//!
//! The original waits inside `flip_page()`, deep in its functions. Here the whole game is one
//! future, and only `flip_page().await` can make it wait. `Runner::frame` runs it up to the next
//! wait. The page is exchanged when the game goes on, so what the game does to the colours after
//! the exchange still belongs to the picture that has just become visible, as on the real card.

use crate::game::Sound;
use crate::video::Video;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// What the player did since the game looked last
#[derive(Default, Clone)]
pub struct Input {
    pub dx: i32,
    pub dy: i32,
    /// Left, right, middle
    pub pressed: [bool; 3],
    pub released: [bool; 3],
    /// As the game sees them: characters, or 256 + scan code
    pub keys: VecDeque<u16>,
}

impl Input {
    /// Movement, buttons, and one key or 0. The other keys wait, as in the keyboard buffer.
    pub fn take(&mut self) -> (i32, i32, [bool; 3], [bool; 3], u16) {
        let keys = std::mem::take(&mut self.keys);
        let old = std::mem::replace(self, Input { keys, ..Input::default() });
        (old.dx, old.dy, old.pressed, old.released, self.keys.pop_front().unwrap_or(0))
    }
}

/// Where the game and the page meet
#[derive(Default)]
pub struct Machine {
    /// The visible picture: a byte for each pixel, and 256 colours of 3 x 6 bits
    pub picture: Vec<u8>,
    pub colors: Vec<u8>,
    pub width: i32,
    pub height: i32,
    /// How long it stays, in seconds
    pub duration: f64,
    pub input: Input,
    /// What the page has to play since it looked last
    pub sounds: Vec<Sound>,
    /// SETTINGS.DAT and the saved games
    pub files: BTreeMap<String, Vec<u8>>,
    /// Names of files the game has written since the page looked last
    pub written: Vec<String>,
    /// The clock of the computer in seconds
    pub seconds: u32,
    /// The player is in a level, not in a menu, a scene or a demo
    pub in_level: bool,
    /// For examples/explore.rs: how near the leading duck came to the door of a bonus level
    pub near: Option<i32>,
}

pub type Shared = Rc<RefCell<Machine>>;

impl Machine {
    pub fn write(&mut self, name: &str, data: Vec<u8>) {
        self.files.insert(name.into(), data);
        self.written.push(name.into());
    }

    /// The picture stays for whole screen periods that cover the original's delay of 31 - speed
    /// milliseconds. The time a real computer needed for drawing is not counted.
    pub fn publish(&mut self, video: &Video, speed: u8) {
        self.picture = video.page(video.page_shown);
        self.colors = video.dac.to_vec();
        (self.width, self.height) = (video.width, video.height);
        let hz = video.refresh();
        let delay = 31u8.saturating_sub(speed) as f64 / 1000.0;
        self.duration = ((delay * hz).floor() + 1.0) / hz;
    }

    /// Red, green, blue, opaque
    pub fn to_rgba(&self, out: &mut Vec<u8>) {
        out.clear();
        for &c in &self.picture {
            out.extend(self.colors[c as usize * 3..][..3].iter().map(|v| v << 2 | v >> 4));
            out.push(255);
        }
    }
}

struct NextPicture(bool);

impl Future for NextPicture {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context) -> Poll<()> {
        if std::mem::replace(&mut self.0, true) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

pub fn next_picture() -> impl Future<Output = ()> {
    NextPicture(false)
}

pub struct Runner {
    pub machine: Shared,
    game: Option<Pin<Box<dyn Future<Output = ()>>>>,
}

impl Runner {
    pub fn new<F: Future<Output = ()> + 'static>(game: impl FnOnce(Shared) -> F) -> Self {
        let machine = Shared::default();
        Runner { game: Some(Box::pin(game(machine.clone()))), machine }
    }

    /// Run up to the next wait. False when the game has ended.
    pub fn frame(&mut self) -> bool {
        let Some(game) = &mut self.game else { return false };
        if game.as_mut().poll(&mut Context::from_waker(Waker::noop())).is_ready() {
            self.game = None;
        }
        self.game.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_after_the_flip_belong_to_the_new_picture() {
        let mut r = Runner::new(|m| async move {
            let mut v = Video::new(false);
            v.put_dot(0, 0, 1);
            for red in [63, 0] {
                m.borrow_mut().publish(&v, 29);
                next_picture().await;
                v.swap_pages();
                v.dac[3] = red;
            }
        });
        let mut px = vec![];
        assert!(r.frame());
        r.machine.borrow().to_rgba(&mut px);
        assert_eq!(px[..4], [0, 0, 0, 255]);
        assert!(r.frame());
        r.machine.borrow().to_rgba(&mut px);
        assert_eq!(px[..4], [255, 0, 0, 255]);
        assert!(!r.frame());
        assert!(!r.frame());
    }

    #[test]
    fn speed() {
        let periods = |wide, speed| {
            let (v, mut m) = (Video::new(wide), Machine::default());
            m.publish(&v, speed);
            (m.duration * v.refresh()).round() as i32
        };
        assert_eq!([31, 29, 16, 0].map(|s| periods(false, s)), [1, 1, 2, 3]);
        assert!((Video::new(false).refresh() - 70.086).abs() < 0.01);
        assert!((Video::new(true).refresh() - 59.98).abs() < 0.01);
    }
}
