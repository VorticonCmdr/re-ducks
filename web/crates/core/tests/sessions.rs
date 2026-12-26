//! Menus, scenes, settings and saved games: scripts through the whole program (tools/sessions.py).
//! The trace has two lines for each: the input, and a checksum of the state at each flip.
mod common;
use common::{main_egg, trace};
use ducks_core::egg::{Egg, Eggs};
use ducks_core::replay;
use ducks_core::trace::{crc32, Trace};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

fn run(input: &str) -> Vec<String> {
    let p: Vec<&str> = input.splitn(4, ' ').collect();
    let lines = Rc::new(RefCell::new(Trace { session: true, ..Trace::default() }));
    let eggs = Eggs(vec![Egg::new("MAIN.EGG", main_egg()).unwrap()]);
    let settings = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../game/SETTINGS.DAT")).unwrap();
    let end = replay::session(eggs, settings, p[1].parse().unwrap(), p[2] == "wide", replay::parse(p.get(3).unwrap_or(&"")), lines.clone());
    let mut lines = lines.take().lines;
    lines.push(end);
    lines
}

/// `SESSION="name flips narrow script" cargo test print -- --nocapture` shows a session as the port plays it.
#[test]
fn print() {
    if let Ok(s) = std::env::var("SESSION") {
        run(&s).iter().for_each(|l| println!("{l}"));
    }
}

#[test]
fn sessions() {
    let lines = trace("sessions");
    let failed = Mutex::new(vec![]);
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| loop {
                let Some([input, sums]) = lines.chunks_exact(2).nth(next.fetch_add(1, Relaxed)) else { break };
                let sums: Vec<&str> = sums.split(' ').collect();
                let ours = run(input);
                let same = ours.iter().zip(&sums).take_while(|(a, b)| format!("{:08x}", crc32(a.as_bytes())) == **b).count();
                if same < sums.len() || ours.len() != sums.len() {
                    let line = ours.get(same).map_or("", |x| x);
                    let name = input.split(' ').next().unwrap();
                    failed.lock().unwrap().push(format!("{name}: flip {} of {} (we have {})\n  {line}", same + 1, sums.len(), ours.len()));
                }
            });
        }
    });
    let failed = failed.into_inner().unwrap();
    assert!(failed.is_empty(), "{} of {} sessions differ\n{}", failed.len(), lines.len() / 2, failed.join("\n"));
}
