//! Every block of Main.egg, compared with tools/egg.py: where it ends and what is in it.
mod common;
use common::{crc, main_egg, trace};
use ducks_core::egg::*;

/// Like `flat()` in tools/drawtest.py
#[derive(Default)]
struct Flat(Vec<u8>);

impl Flat {
    fn n(&mut self, v: impl Into<i64>) -> &mut Self {
        self.0.extend((v.into() as u32).to_le_bytes());
        self
    }
    fn b(&mut self, v: &[u8]) -> &mut Self {
        self.n(v.len() as u32).0.extend(v);
        self
    }
    fn list(&mut self, v: &[u8]) {
        self.n(v.len() as u32);
        v.iter().for_each(|&x| {
            self.n(x);
        });
    }
}

fn contents(kind: u8, number: u16, r: &mut Reader) -> Vec<u8> {
    let mut f = Flat::default();
    match kind {
        b'A' | b'B' | b'J' | b'M' | b'Q' | b'T' | b'W' => {
            let p = picture(r);
            f.n(p.width).n(p.height).b(&p.palette).b(&p.pixels);
        }
        b'S' | b'C' => {
            let a = animation(r);
            f.n(a.frames.len() as u32);
            for x in &a.frames {
                f.n(x.width).n(x.height).n(x.ox).n(x.oy).n(crc(&x.data));
            }
            f.n(a.palette.len() as u32 / 3).n(a.first_color).b(&a.palette);
        }
        b'F' => {
            let shapes = font(r);
            f.n(shapes.len() as u32);
            for s in &shapes {
                assert!(s.data.iter().all(|&c| c < 3), "the font has only colours 0 to 2");
                f.n(s.width).n(s.height).b(&s.letters).n(crc(&s.data));
            }
        }
        b'D' | b'E' | b'H' | b'Y' => {
            let t = texts(r);
            f.n(t.len() as u32);
            t.iter().for_each(|s| {
                f.b(s);
            });
        }
        b'X' => {
            let s = sound(r);
            f.n(s.len() as u32).n(crc(&s));
        }
        b'G' => {
            let a = actions(r);
            f.n(a.len() as u32);
            for x in &a {
                f.n(x.frames.len() as u32);
                x.frames.iter().for_each(|&n| {
                    f.n(n);
                });
                f.n(x.reach).n(x.fall_kind).n(x.tool_name).n(x.traits).n(x.next);
            }
        }
        b'L' => {
            let l = level(r);
            f.n(l.tile_set).n(l.hole_anim).n(l.height);
            l.map.chunks(l.width as usize).for_each(|row| f.list(row));
            f.n(l.background).list(&l.tools);
            f.n(l.things.len() as u32);
            l.things.iter().for_each(|t| {
                f.n(t.0).n(t.1).n(t.2);
            });
            f.n(l.ducks.len() as u32);
            l.ducks.iter().for_each(|t| {
                f.n(t.0).n(t.1);
            });
            f.n(l.leader).b(&l.name).list(&l.flags);
            f.n(l.back_speed).n(l.time_unit).n(l.direction as i32 - 1).n(l.music).list(&l.ambient);
            f.n(l.solids.len() as u32);
            l.solids.iter().for_each(|t| {
                f.n(t.0).n(t.1).n(t.2);
            });
            f.n(l.bonus_level).list(&l.tint);
        }
        b'R' => {
            let d = demo(r);
            f.b(&d.egg_id).b(&d.egg_name).n(d.seed).n(d.level).n(d.drops.len() as u32);
            d.drops.iter().for_each(|t| {
                f.n(t.0).n(t.1).n(t.2);
            });
            for list in [&d.tools, &d.moves] {
                f.n(list.len() as u32);
                list.iter().for_each(|t| {
                    f.n(t.0).n(t.1);
                });
            }
        }
        b'Z' if number == 255 => {
            f.n(r.byte() as i32 - 48);
        }
        b'Z' => {
            let i = info(r);
            f.n(i.version).n(i.free_levels);
            for (n, list) in [&i.episodes, &i.help].into_iter().enumerate() {
                if n == 1 {
                    f.b(&i.title).b(&i.author).n(i.primary).b(&i.id);
                }
                f.n(list.len() as u32);
                list.iter().for_each(|p| {
                    f.b(&p.0).n(p.1).n(p.2);
                });
            }
            f.n(i.demos);
        }
        _ => panic!("unknown kind"),
    }
    f.0
}

#[test]
fn all_blocks() {
    let egg = Egg::new("MAIN.EGG", main_egg()).unwrap();
    let expected = trace("blocks");
    assert_eq!((egg.blocks.len(), expected.len()), (303, 303));
    for (b, line) in egg.blocks.iter().zip(&expected) {
        let mut r = egg.open(b);
        let c = crc(&contents(b.kind, b.number, &mut r));
        let end: usize = line.split(' ').nth(3).unwrap().parse().unwrap();
        // four pictures have the header of one more run, which the game never reads
        let picture = b"ABJMQTW".contains(&b.kind);
        let spare = if picture && end - r.at == 18 { end } else { r.at };
        assert_eq!(&format!("{} {} {} {} {:08x}", b.kind as char, b.number, b.offset, spare, c), line);
    }
}

#[test]
fn damaged_files_are_refused() {
    assert!(Egg::new("X", vec![]).is_err());
    assert!(Egg::new("X", b"<!doctype html><html>".to_vec()).is_err());
    assert!(Egg::new("X", main_egg()[..100_000].to_vec()).is_err());
}

#[test]
fn the_viewer_shows_every_block() {
    let egg = Egg::new("MAIN.EGG", main_egg()).unwrap();
    let blocks = egg.blocks.clone();
    let mut g = ducks_core::game::Game::new(Default::default(), Eggs(vec![egg]), false);
    for b in blocks {
        let drawn = ducks_core::viewer::show(&mut g, b.kind, b.number as u8);
        assert_eq!(drawn.is_none(), b"GRXZ".contains(&b.kind), "{} {}", b.kind as char, b.number);
    }
}
