//! Running the game picture by picture.
//!
//! The original waits inside `flip_page()`, deep in its functions. Here the whole game is one
//! future, and only `flip_page().await` can make it wait. `Runner::frame` runs it up to the next
//! wait. The page is exchanged when the game goes on, so what the game does to the colours after
//! the exchange still belongs to the picture that has just become visible, as on the real card.

use crate::video::Video;
use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// What the player did since the last picture
#[derive(Default, Clone)]
pub struct Input {
    pub dx: i16,
    pub dy: i16,
    pub pressed: [i16; 3],
    pub released: [i16; 3],
    /// As the game sees them: characters, or 256 + scan code
    pub keys: Vec<u16>,
}

pub struct Machine {
    pub video: Video,
    pub input: Input,
    /// Setting for the speed, 0 to 31; the original waits 31 - speed milliseconds in every picture
    pub speed: u8,
}

pub type Shared = Rc<RefCell<Machine>>;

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

pub async fn flip_page(machine: &Shared) {
    NextPicture(false).await;
    machine.borrow_mut().video.swap_pages();
}

pub struct Runner {
    pub machine: Shared,
    game: Option<Pin<Box<dyn Future<Output = ()>>>>,
}

impl Runner {
    pub fn new<F: Future<Output = ()> + 'static>(wide: bool, game: impl FnOnce(Shared) -> F) -> Self {
        let machine = Rc::new(RefCell::new(Machine { video: Video::new(wide), input: Input::default(), speed: 29 }));
        Runner { game: Some(Box::pin(game(machine.clone()))), machine }
    }

    pub fn test_card(wide: bool) -> Self {
        Self::new(wide, crate::test_card::run)
    }

    /// Run up to the next wait. False when the game has ended.
    pub fn frame(&mut self) -> bool {
        let Some(game) = &mut self.game else { return false };
        if game.as_mut().poll(&mut Context::from_waker(Waker::noop())).is_ready() {
            self.game = None;
        }
        self.game.is_some()
    }

    /// How long the visible picture stays, in seconds: whole screen periods that cover the
    /// original's delay. The time a real computer needed for drawing is not counted.
    pub fn duration(&self) -> f64 {
        let m = self.machine.borrow();
        let hz = m.video.refresh();
        let delay = (31 - m.speed.min(31)) as f64 / 1000.0;
        ((delay * hz).floor() + 1.0) / hz
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_after_the_flip_belong_to_the_new_picture() {
        let mut r = Runner::new(false, |m| async move {
            m.borrow_mut().video.put_dot(0, 0, 1);
            flip_page(&m).await;
            m.borrow_mut().video.dac[3] = 63;
            flip_page(&m).await;
        });
        let mut px = vec![];
        assert!(r.frame());
        r.machine.borrow().video.to_rgba(&mut px);
        assert_eq!(px[..4], [0, 0, 0, 255]);
        assert!(r.frame());
        r.machine.borrow().video.to_rgba(&mut px);
        assert_eq!(px[..4], [255, 0, 0, 255]);
        assert!(!r.frame());
        assert!(!r.frame());
    }

    #[test]
    fn speed() {
        let r = Runner::test_card(false);
        let periods = |s: u8| {
            r.machine.borrow_mut().speed = s;
            (r.duration() * r.machine.borrow().video.refresh()).round() as i32
        };
        assert_eq!([periods(31), periods(29), periods(16), periods(0)], [1, 1, 2, 3]);
        assert!((r.machine.borrow().video.refresh() - 70.086).abs() < 0.01);
        assert!((Runner::test_card(true).machine.borrow().video.refresh() - 59.98).abs() < 0.01);
    }
}
