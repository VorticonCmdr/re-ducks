//! Whole levels, step by step: state, picture and colours at every flip_page().
mod common;
use common::{main_egg, trace};
use ducks_core::egg::{Egg, Eggs};
use ducks_core::game::Game;
use ducks_core::host::Shared;
use ducks_core::replay;
use ducks_core::trace::{crc32, Trace};
use ducks_core::Runner;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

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
    let script = original.remove(0);
    let ours = Rc::new(RefCell::new(Trace::default()));
    replay::play(eggs(), level, seed, original.len(), wide, replay::parse(&script[2..]), Some(ours.clone()));
    compare(name, &ours.borrow().lines, &original);
}

/// The runs that tools/explore.py chose: all levels, as many places in the code as possible.
/// The original's states are stored as checksums; `explore.py show` writes them out.
#[test]
fn levels() {
    let lines = trace(&std::env::var("LEVELS").unwrap_or("levels".into()));
    let failed = Mutex::new(vec![]);
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| loop {
                let Some([input, sums]) = lines.chunks_exact(2).nth(next.fetch_add(1, Relaxed)) else { break };
                let p: Vec<&str> = input.splitn(5, ' ').collect();
                let sums: Vec<&str> = sums.split(' ').collect();
                let ours = Rc::new(RefCell::new(Trace::default()));
                let script = replay::parse(p[4]);
                let (level, seed, flips) = (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap());
                replay::play(eggs(), level, seed, flips, p[3] == "wide", script, Some(ours.clone()));
                let ours = &ours.borrow().lines;
                let same = ours.iter().zip(&sums).take_while(|(a, b)| format!("{:08x}", crc32(a.as_bytes())) == **b).count();
                if same < sums.len() || ours.len() != sums.len() {
                    let line = ours.get(same).map_or("", |x| x);
                    failed.lock().unwrap().push(format!(
                        "level {level}, seed {seed}, {}: flip {} of {} (we have {})\n  {line}\n  {}",
                        p[3], same + 1, sums.len(), ours.len(), &input[..input.len().min(300)]
                    ));
                }
            });
        }
    });
    let failed = failed.into_inner().unwrap();
    assert!(failed.is_empty(), "{} of {} runs differ\n{}", failed.len(), lines.len() / 2, failed.join("\n"));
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

/// `RUN="level seed flips narrow script" cargo test print -- --nocapture` shows a game as the port plays it.
#[test]
fn print() {
    if let Ok(run) = std::env::var("RUN") {
        let p: Vec<&str> = run.splitn(5, ' ').collect();
        let ours = Rc::new(RefCell::new(Trace::default()));
        let (level, seed, flips) = (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap());
        replay::play(eggs(), level, seed, flips, p[3] == "wide", replay::parse(p[4]), Some(ours.clone()));
        ours.borrow().lines.iter().for_each(|l| println!("{l}"));
    }
}
