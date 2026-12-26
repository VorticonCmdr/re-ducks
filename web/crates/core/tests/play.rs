//! Whole levels, step by step: state, picture and colours at every flip_page().
mod common;
use common::{main_egg, trace};
use ducks_core::egg::{Egg, Eggs};
use ducks_core::game::Game;
use ducks_core::host::Shared;
use ducks_core::trace::Trace;
use ducks_core::Runner;
use std::cell::RefCell;
use std::rc::Rc;

fn eggs() -> Eggs {
    Eggs(vec![Egg::new("MAIN.EGG", main_egg()).unwrap()])
}

/// Panics at the first line that differs, and shows the part where it does
fn compare(name: &str, ours: &[String], original: &[String]) {
    for (n, (a, b)) in ours.iter().zip(original).enumerate() {
        if a != b {
            let (x, y): (Vec<&str>, Vec<&str>) = (a.split([' ', '[']).collect(), b.split([' ', '[']).collect());
            let parts: Vec<String> = (0..x.len().max(y.len()))
                .filter(|&i| x.get(i) != y.get(i))
                .map(|i| format!("  part {i}: {:?}, original {:?}", x.get(i), y.get(i)))
                .take(8)
                .collect();
            panic!("{name}, flip {}: {}\n{}", n + 1, &b[..b.len().min(60)], parts.join("\n"));
        }
    }
    assert_eq!(ours.len(), original.len(), "{name}: number of flips");
}

fn demo(number: u8, wide: bool) {
    let lines = Rc::new(RefCell::new(Trace::default()));
    let out = lines.clone();
    let mut runner = Runner::new(move |host: Shared| async move {
        let mut g = Game::new(host, eggs(), wide);
        (g.lives, g.smooth) = (5, 5);
        assert!(g.load_demo(number, 0));
        g.load_level();
        g.trace = Some(out);
        g.play_level().await;
    });
    let name = format!("demo{number}{}", if wide { "wide" } else { "" });
    let original = trace(&name);
    // one more than there should be, so that a demo that does not end is noticed
    for _ in 0..=original.len() {
        runner.frame();
    }
    compare(&name, &lines.borrow().lines, &original);
}

macro_rules! demos {
    ($($name:ident $n:literal $wide:literal)*) => { $(#[test] fn $name() { demo($n, $wide); })* };
}
demos! {
    demo0 0 false  demo1 1 false  demo2 2 false  demo3 3 false  demo4 4 false  demo5 5 false
    demo0_wide 0 true  demo1_wide 1 true  demo2_wide 2 true  demo3_wide 3 true  demo4_wide 4 true  demo5_wide 5 true
}

/// `play()` in tools/oracle.py: a level with random input, which stands in the first line of the trace
fn play(name: &str, level: i16, seed: u16, wide: bool) {
    let mut original = trace(name);
    let mut script: Vec<(usize, String)> = original.remove(0)[2..]
        .split_whitespace()
        .map(|x| x.split_once(':').map(|(n, what)| (n.parse().unwrap(), what.to_string())).unwrap())
        .collect();
    script.sort_by_key(|x| x.0);
    let lines = Rc::new(RefCell::new(Trace::default()));
    let mut runner = Runner::new(|host: Shared| {
        let lines = lines.clone();
        async move {
            let mut g = Game::new(host, eggs(), wide);
            (g.level, g.lives, g.smooth, g.seed) = (level, 5, 2, seed);
            g.rng.srand(seed);
            g.load_level();
            g.trace = Some(lines);
            g.play_level().await;
        }
    });
    let mut script = script.into_iter().peekable();
    for n in 1..=original.len() {
        if !runner.frame() {
            break;
        }
        let input = &mut runner.machine.borrow_mut().input;
        while let Some((_, what)) = script.next_if(|x| x.0 == n) {
            let number = |s: &str| s.parse::<i32>().unwrap();
            match what.as_bytes()[0] {
                b'd' => {
                    let (x, y) = what[1..].split_once(',').unwrap();
                    input.dx += number(x);
                    input.dy += number(y);
                }
                b'p' => input.pressed[number(&what[1..]) as usize] = true,
                b'r' => input.released[number(&what[1..]) as usize] = true,
                _ => input.keys.push_back(number(&what) as u16),
            }
        }
    }
    let ours = &lines.borrow().lines;
    compare(name, ours, &original);
}

macro_rules! plays {
    ($($name:ident $n:literal $wide:literal)*) => { $(#[test] fn $name() { play(stringify!($name), $n, $n + 7, $wide); })* };
}
plays! {
    play1 1 false  play14 14 false  play27 27 false  play40 40 false  play53 53 false  play66 66 false  play79 79 false
    play1wide 1 true  play14wide 14 true  play27wide 27 true  play40wide 40 true  play53wide 53 true  play66wide 66 true
    play79wide 79 true
}

#[test]
fn win1() {
    play("win1", 1, 5, false);
}

#[test]
fn win1wide() {
    play("win1wide", 1, 5, true);
}
