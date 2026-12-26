//! Ducks, tools, the pointer: everything that moves or changes.

/// `current` when nothing is chosen
pub const NONE: i16 = 255;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Id {
    Ducks,
    Extras,
    Tools,
    Dropped,
    Pointer,
    Signs,
    Panel,
    Scene,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Thing {
    pub x: i32,
    pub y: i32,
    pub old_x: i32,
    pub old_y: i32,
    pub dx: i8,
    pub dy: i8,
    pub dir: i8,
    pub speed: i16,
    pub group: u8,
    pub lag: u8,
    /// A place in a list, not a thing: what stands there can change
    pub leader: Option<(Id, usize)>,
    pub frame: i16,
    pub fall: u16,
    pub timer: u16,
    pub action: i16,
    pub last_action: i16,
}

impl Thing {
    pub fn set_action(&mut self, action: i16) {
        if self.action != action {
            self.action = action;
            self.frame = 0;
        }
    }
}

/// All places exist from the start and keep their old contents, as in the original.
#[derive(Default)]
pub struct List {
    pub items: Vec<Thing>,
    pub count: usize,
    pub current: i16,
    pub keep_order: bool,
}

impl List {
    /// `init_list()`
    pub fn new(max: usize) -> List {
        List { items: vec![Thing::default(); max], count: 0, current: NONE, keep_order: false }
    }

    /// `items[0]`, which the original also reads in an empty list
    pub fn first(&self) -> Thing {
        self.items.first().copied().unwrap_or_default()
    }

    pub fn chosen(&self) -> Option<usize> {
        (self.current != NONE).then_some(self.current as usize)
    }

    /// `add_thing()`. False if the list is full.
    pub fn add(&mut self, x: i32, y: i32, action: i16, speed: i16) -> bool {
        let Some(t) = self.items.get_mut(self.count) else { return false };
        // the parameters x and y are unsigned
        (t.x, t.y) = (x as u16 as i32, y as u16 as i32);
        (t.dx, t.dy, t.dir) = (0, 0, 0);
        (t.fall, t.frame, t.timer, t.last_action) = (0, 0, 0, 0);
        (t.action, t.speed) = (action, speed);
        self.count += 1;
        true
    }

    /// `copy_thing()` leaves out the old place, the group and the leader
    fn copy(&mut self, from: usize, to: usize) {
        let f = self.items[from];
        let t = &mut self.items[to];
        *t = Thing { old_x: t.old_x, old_y: t.old_y, group: t.group, lag: t.lag, leader: t.leader, ..f };
    }

    /// `keep_places()`
    pub fn keep_places(&mut self) {
        for t in &mut self.items[..self.count] {
            (t.old_x, t.old_y) = (t.x, t.y);
        }
    }

    /// `clean_list()`: take out what has disappeared
    pub fn clean(&mut self) {
        let mut i = 0;
        while i < self.count {
            if self.items[i].action == 0 {
                if self.current == i as i16 {
                    self.current = NONE;
                }
                self.count -= 1;
                if self.keep_order {
                    for k in i..self.count {
                        self.copy(k + 1, k);
                    }
                } else {
                    if self.current == self.count as i16 {
                        self.current = i as i16;
                    }
                    self.copy(self.count, i);
                }
            } else {
                let t = &mut self.items[i];
                if t.last_action != t.action {
                    t.frame = 0;
                }
                t.last_action = t.action;
                i += 1;
            }
        }
    }
}

/// Lets a place of the world meet a tool that digs sideways
#[derive(Clone, Copy, Default)]
pub struct Shot {
    pub x: i32,
    pub y: i32,
    pub on: bool,
}

#[derive(Clone, Copy)]
pub struct Spark {
    pub x: u32,
    pub y: u32,
    pub dx: i16,
    pub dy: i16,
    pub color: u8,
    pub size: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleaning_moves_the_choice_along() {
        for keep_order in [false, true] {
            let mut l = List::new(4);
            l.keep_order = keep_order;
            (1..=4).for_each(|x| assert!(l.add(x, 0, x as i16, 0)));
            assert!(!l.add(5, 0, 5, 0));
            l.current = 3;
            l.items[1].action = 0;
            l.clean();
            let x: Vec<i32> = l.items[..l.count].iter().map(|t| t.x).collect();
            assert_eq!(x, if keep_order { [1, 3, 4] } else { [1, 4, 3] });
            // The original moves the choice only when the last one takes the free place.
            assert_eq!(l.current, if keep_order { 3 } else { 1 });
        }
    }
}
