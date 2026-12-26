//! Looks for input that reaches rare places of the level code: changes random input again and again
//! and keeps what gets to a new branch, or to one much more often. Started by tools/explore.py.
//!
//!     explore DATA LEVEL SECONDS ROUND [SEED FLIPS]
//!
//! With SEED it only tries to bring the leading duck through the door of a bonus level.
use ducks_core::egg::{Egg, Eggs};
use ducks_core::replay::{parse, play, Step};
use ducks_core::rng::Rng;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

static FIRST: AtomicUsize = AtomicUsize::new(0);
static LAST: AtomicUsize = AtomicUsize::new(0);

// The compiler puts a counter at each branch and tells here where they are.
#[no_mangle]
extern "C" fn __sanitizer_cov_8bit_counters_init(first: usize, last: usize) {
    FIRST.store(first, Relaxed);
    LAST.store(last, Relaxed);
}
#[no_mangle]
extern "C" fn __sanitizer_cov_pcs_init(_: usize, _: usize) {}

fn counters() -> &'static mut [u8] {
    let (a, b) = (FIRST.load(Relaxed), LAST.load(Relaxed));
    assert!(b > a, "built without counters: see tools/explore.py");
    unsafe { std::slice::from_raw_parts_mut(a as *mut u8, b - a) }
}

/// How long a level is played
static FLIPS: AtomicUsize = AtomicUsize::new(900);
const KEYS: [i32; 18] = [331, 333, 49, 50, 51, 52, 53, 54, 55, 99, 100, 44, 46, 91, 93, 65, 57, 333];

struct Dice(Rng);

impl Dice {
    fn below(&mut self, n: i32) -> i32 {
        ((self.0.rand() as i64) << 15 | self.0.rand() as i64).rem_euclid(n as i64) as i32
    }

    fn chance(&mut self, percent: i32) -> bool {
        self.below(1000) < percent * 10
    }

    /// Random input from one flip to another
    fn input(&mut self, from: usize, to: usize, out: &mut Vec<Step>) {
        let (rate, moves) = (self.below(8) + 1, self.below(8) + 1);
        let mut run = false;
        let mut n = from;
        while n < to {
            if self.chance(moves) {
                out.push((n, format!("d{},{}", self.below(241) - 120, self.below(121) - 60)));
            }
            if self.chance(4) {
                run = !run;
                out.push((n, format!("{}1", if run { 'p' } else { 'r' })));
            }
            if self.chance(rate) {
                out.push((n, "p0".into()));
            }
            if self.chance(1) {
                out.push((n, "p2".into()));
            }
            if self.chance(1) {
                let key = KEYS[self.below(KEYS.len() as i32) as usize];
                out.push((n, key.to_string()));
            }
            if self.below(3000) == 0 {
                // the palette waits for a key, so a second one must follow
                let key = ["113", "35", "112"][self.below(3) as usize];
                out.push((n, key.into()));
                out.push((n, "65".into()));
            }
            n += 1;
        }
    }

    fn settings(&mut self, level: i16, out: &mut Vec<Step>) {
        out.retain(|x| x.0 > 0);
        for (what, percent) in [("o1=0", 5), ("o3=0", 10), ("o4=0", 5), ("c0=1", 5), ("c2=1", 10), ("c5=1", 5), ("c6=1", 5), ("c9=1", 5), ("R", 5)] {
            if self.chance(percent) {
                out.push((0, what.into()));
            }
        }
        if self.chance(if level >= 200 { 80 } else { 3 }) {
            out.push((0, "B".into()));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let (level, seconds): (i16, f64) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let mut dice = Dice(Rng(level as u32 * 7919 + args[4].parse::<u32>().unwrap()));
    let given: Option<u16> = args.get(5).map(|s| s.parse().unwrap());
    if let Some(n) = args.get(6) {
        FLIPS.store(n.parse().unwrap(), Relaxed);
    }
    let flips_wanted = FLIPS.load(Relaxed);
    let mut nearest = i32::MAX;
    let start = Instant::now();
    let mut seen = vec![0u8; counters().len()];
    // script, seed, flips, counters
    let mut kept: Vec<(Vec<Step>, u16, usize, Vec<u8>)> = vec![];
    let mut runs = 0;
    while start.elapsed().as_secs_f64() < seconds {
        runs += 1;
        let mut script = vec![];
        let mut seed = given.unwrap_or(dice.below(256) as u16);
        if kept.is_empty() || dice.chance(15) {
            if given.is_none() {
                dice.settings(level, &mut script);
            }
            dice.input(3, flips_wanted, &mut script);
        } else {
            // the newest ones more often
            let n = kept.len() as i32;
            let old = &kept[dice.below(n).max(dice.below(n)) as usize];
            (script, seed) = (old.0.clone(), old.1);
            let at = dice.below(old.2.max(4) as i32) as usize;
            match dice.below(5) {
                0 | 1 => {
                    script.retain(|x| x.0 < at);
                    dice.input(at.max(3), flips_wanted, &mut script);
                }
                2 => {
                    let to = at + dice.below(100) as usize;
                    script.retain(|x| x.0 < at || x.0 >= to || x.0 == 0);
                    dice.input(at.max(3), to, &mut script);
                }
                3 => (0..1 + dice.below(4)).for_each(|_| {
                    let what = if dice.chance(50) { "p0".into() } else { format!("d{},{}", dice.below(81) - 40, dice.below(81) - 40) };
                    script.push((3 + dice.below(flips_wanted as i32 - 3) as usize, what));
                }),
                _ if given.is_none() => dice.settings(level, &mut script),
                _ => script.retain(|x| x.0 < at),
            }
        }
        script.sort_by_key(|x| x.0);
        let text: String = script.iter().map(|(n, what)| format!("{n}:{what} ")).collect();
        let eggs = Eggs(vec![Egg::new("MAIN.EGG", data.clone()).unwrap()]);
        counters().fill(0);
        let result = std::panic::catch_unwind(|| play(eggs, level, seed, flips_wanted, false, parse(&text), None));
        let Ok((flips, near)) = result else {
            println!("PANIC {level} {seed} {text}");
            continue;
        };
        if given.is_some() {
            if near.is_some_and(|n| n < nearest) {
                nearest = near.unwrap();
                script.retain(|x| x.0 <= flips);
                kept.push((script, seed, flips, vec![]));
                if nearest < 0 {
                    break;
                }
            }
            continue;
        }
        let now: Vec<u8> = counters().iter().map(|&c| if c == 0 { 0 } else { 1 << (7 - c.leading_zeros() as u8).min(7) }).collect();
        if now.iter().zip(&seen).any(|(a, b)| a & !b != 0) {
            seen.iter_mut().zip(&now).for_each(|(a, b)| *a |= b);
            script.retain(|x| x.0 <= flips);
            kept.push((script, seed, flips, now));
        }
    }
    eprintln!("nearest {nearest}, level {level}: {runs} runs, {} kept, {} branches", kept.len(), seen.iter().filter(|&&x| x != 0).count());
    for (script, seed, flips, now) in kept {
        let places: Vec<String> = now.iter().enumerate().filter(|x| *x.1 != 0).map(|x| x.0.to_string()).collect();
        let script: Vec<String> = script.iter().map(|(n, what)| format!("{n}:{what}")).collect();
        println!("RUN {level} {seed} {flips} {} {}", places.join(","), script.join(" "));
    }
}
