//! Plays a level with written-down input, as `oracle.py play` does with the original.
use crate::egg::{Egg, Eggs};
use crate::game::Game;
use crate::host::{Input, Shared};
use crate::trace::Trace;
use crate::Runner;
use std::cell::RefCell;
use std::rc::Rc;

/// What happens at a flip, or before the level when the flip is 0
pub type Step = (usize, String);

pub fn parse(script: &str) -> Vec<Step> {
    let step = |x: &str| x.split_once(':').map(|(n, what)| (n.parse().unwrap(), what.to_string())).unwrap();
    script.split_whitespace().map(step).collect()
}

/// A number is a key, `dX,Y` moves the mouse, `pB` and `rB` press and release button B
pub fn feed(input: &mut Input, what: &str) {
    let number = |s: &str| s.parse::<i32>().unwrap();
    match what.as_bytes()[0] {
        b'd' => {
            let (x, y) = what[1..].split_once(',').unwrap();
            input.dx += number(x);
            input.dy += number(y);
        }
        b'p' => input.pressed[number(&what[1..]) as usize] = true,
        b'r' => input.released[number(&what[1..]) as usize] = true,
        _ => input.keys.push_back(number(what) as u16),
    }
}

/// `oN=V` sets an option, `cN=V` a cheat, `B` starts as a bonus level, `R` as the level to return to,
/// `H` empties the list of scores, `N` is a computer without sound card
fn set(g: &mut Game, what: &str) {
    match what.as_bytes()[0] {
        b'B' => g.in_bonus = true,
        b'R' => g.return_level = g.level,
        b'N' => g.sound_on_card = false,
        b'H' => g.scores.iter_mut().for_each(|s| s.score = 0),
        kind => {
            let (n, value) = what[1..].split_once('=').unwrap();
            let value = value != "0";
            match (kind, n.parse::<usize>().unwrap()) {
                (b'c', n) => g.cheats[n] = value,
                (_, n) => g.options[n] = value as u8,
            }
        }
    }
}

/// Returns how often the page was flipped, at most `flips` times, and `Machine::near`.
pub fn play(eggs: Eggs, level: i16, seed: u16, flips: usize, wide: bool, mut script: Vec<Step>, trace: Option<Rc<RefCell<Trace>>>) -> (usize, Option<i32>) {
    script.sort_by_key(|x| x.0);
    let first = script.iter().position(|x| x.0 > 0).unwrap_or(script.len());
    let settings: Vec<Step> = script.drain(..first).collect();
    let mut runner = Runner::new(|host: Shared| async move {
        let mut g = Game::new(host, eggs, wide);
        (g.level, g.lives, g.smooth, g.seed) = (level, 5, 2, seed);
        settings.iter().for_each(|(_, what)| set(&mut g, what));
        g.rng.srand(seed);
        g.load_level();
        g.quick = trace.is_none();
        g.trace = trace;
        g.play_level().await;
    });
    let mut script = script.into_iter().peekable();
    for n in 1..=flips {
        if !runner.frame() {
            return (n - 1, runner.machine.borrow().near);
        }
        let input = &mut runner.machine.borrow_mut().input;
        while let Some((_, what)) = script.next_if(|x| x.0 == n) {
            feed(input, &what);
        }
    }
    let near = runner.machine.borrow().near;
    (flips, near)
}

/// Bytes in hexadecimal, or a level of the first data file: "L10". Its end is where the next block begins.
fn file_part(eggs: &Eggs, part: &str) -> Vec<u8> {
    if let Some(number) = part.strip_prefix('L') {
        let egg = &eggs.0[0];
        let b = egg.blocks.iter().find(|b| b.kind == b'L' && b.number.to_string() == number).unwrap();
        let end = egg.blocks.iter().map(|x| x.offset).filter(|&o| o > b.offset).min().unwrap_or(egg.data.len());
        return egg.data[b.offset..end].to_vec();
    }
    (0..part.len()).step_by(2).map(|i| u8::from_str_radix(&part[i..i + 2], 16).unwrap()).collect()
}

/// `play_session()` in oracle.py: the whole program. Before the start `S` takes the settings away, and
/// `F=NAME=PARTS` adds a file, `T=N` sets the clock. Returns the last line, with the files it has written.
pub fn session(mut eggs: Eggs, settings: Vec<u8>, flips: usize, wide: bool, mut script: Vec<Step>, trace: Rc<RefCell<Trace>>) -> String {
    script.sort_by_key(|x| x.0);
    let first = script.iter().position(|x| x.0 > 0).unwrap_or(script.len());
    let before: Vec<Step> = script.drain(..first).collect();
    let words = Rc::new(RefCell::new(vec![]));
    let given = words.clone();
    let mut runner = Runner::new(|host: Shared| async move {
        let time = before.iter().find_map(|x| x.1.strip_prefix("T="));
        host.borrow_mut().seconds = time.map_or(1234, |t| t.parse().unwrap());
        if !before.iter().any(|x| x.1 == "S") {
            host.borrow_mut().files.insert("SETTINGS.DAT".into(), settings);
        }
        for (_, what) in before.iter().filter(|x| x.1.starts_with('F')) {
            let p: Vec<&str> = what.split('=').collect();
            let data = p[2].split('+').flat_map(|part| file_part(&eggs, part)).collect::<Vec<u8>>();
            match p[1].strip_prefix("EGGS\\") {
                Some(name) => eggs.0.push(Egg::new(name, data).unwrap()),
                None => drop(host.borrow_mut().files.insert(p[1].into(), data)),
            }
        }
        let mut g = Game::new(host, eggs, wide);
        *given.borrow_mut() = g.cheat_words.clone();
        g.read_settings();
        g.sound_on_card = true;
        g.options[crate::game::WIDE] = wide as u8;
        before.iter().filter(|x| x.1 != "S" && !x.1.starts_with(['F', 'T'])).for_each(|(_, what)| set(&mut g, what));
        g.start().await;
        g.trace = Some(trace);
        g.main().await;
    });
    runner.frame(); // the black picture before the first trace
    let mut script = script.into_iter().peekable();
    let mut end = "enough".to_string();
    for n in 1..=flips {
        if !runner.frame() {
            end = "exit".into();
            break;
        }
        let input = &mut runner.machine.borrow_mut().input;
        while let Some((_, what)) = script.next_if(|x| x.0 == n) {
            match what.strip_prefix('C') {
                Some(word) => input.keys.extend(words.borrow()[word.parse::<usize>().unwrap()].iter().map(|&c| c as u16)),
                None => feed(input, &what),
            }
        }
    }
    let machine = runner.machine.borrow();
    for (name, data) in &machine.files {
        if machine.written.contains(name) {
            end += &format!(" {name}:{:08x}", crate::trace::crc32(data));
        }
    }
    end
}
