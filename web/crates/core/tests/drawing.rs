//! The calls that tools/drawtest.py made in the original, made again here.
mod common;
use common::{crc, main_egg, trace};
use ducks_core::egg::{Egg, Eggs, ALL};
use ducks_core::game::{Game, BRIGHTNESS};
use ducks_core::image::Image;
use ducks_core::palette::Table;
use ducks_core::text::draw_big_text;
use ducks_core::video::View;

fn game(wide: bool) -> Game {
    let mut g = Game::new(Default::default(), Eggs(vec![Egg::new("MAIN.EGG", main_egg()).unwrap()]), wide);
    g.options[0] = 0;
    g
}

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect()
}

#[test]
fn pictures() {
    let mut g = game(false);
    let lines = trace("pictures");
    for line in &lines {
        let (call, result) = line.split_once(" = ").unwrap();
        let a: Vec<&str> = call.split(' ').collect();
        let n = |i: usize| a[i].parse::<u8>().unwrap();
        g.palette.base = [0; 768];
        let i = g.load_image(a[1].as_bytes()[0], n(2), n(3), n(4) != 0, ALL).unwrap();
        let ours = format!("{} {} {:08x} {:08x}", i.width, i.height, crc(&i.pixels()), crc(&g.palette.base));
        assert_eq!(ours, result, "{call}");
    }
    assert_eq!(lines.len(), 65);
}

#[test]
fn text_pages() {
    let mut g = game(false);
    let mut image = Image::new(320, 200);
    let lines = trace("texts");
    for line in &lines {
        let (call, result) = line.split_once(" = ").unwrap();
        let a: Vec<&str> = call.split(' ').collect();
        let texts = ducks_core::egg::texts(&mut g.eggs.find(a[1].as_bytes()[0], a[2].parse().unwrap(), ALL).unwrap());
        image.fill(32);
        g.font.draw_text_block(&mut image, &texts, a[3].parse().unwrap(), a[4].parse().unwrap());
        assert_eq!(format!("{:08x} {}", crc(&image.pixels()), g.font.colors[1]), result, "{call}");
    }
    assert!(lines.len() > 100);
}

fn draw(name: &str, wide: bool) {
    let mut g = game(wide);
    g.levels[BRIGHTNESS] = 16;
    let mut big_font = vec![];
    let (mut image, mut strip) = (Image::default(), Image::new(316, 15));
    let mut game_view = View::default();
    let lines = trace(name);
    assert!(lines.len() > 700);
    for (i, line) in lines.iter().enumerate() {
        let (call, expected) = line.split_once(" = ").unwrap();
        let (what, args) = call.split_once(' ').unwrap_or((call, ""));
        let words: Vec<&str> = args.split(' ').collect();
        let a: Vec<i32> = words.iter().map(|w| w.parse().unwrap_or(0)).collect();
        let last = bytes(if ["overlay", "text", "big"].contains(&what) { words[words.len() - 1] } else { "" });
        let view = match words.get(3).copied() {
            Some("p") => g.video.panel_view,
            Some("c") => g.video.center_view,
            Some("f") => g.video.full_view,
            _ => game_view,
        };
        let mut result = None;
        let mut planes = |g: &mut Game, f: &dyn Fn(&mut Game)| {
            for p in 0..4 {
                g.video.plane = p;
                f(g);
            }
            result = Some(format!("{:08x}", crc(&g.video.page(g.video.page_drawn))));
        };
        match what {
            "world" if a.len() == 2 => g.world = Image::with_border(a[0], a[1], 1, 1, 10),
            "part" => {
                let mut world = std::mem::take(&mut g.world);
                assert!(g.load_part(&mut world, b'M', a[0] as u8, a[1] as u8, a[2], ALL));
                g.world = world;
            },
            "picture" => {
                image = g.load_image(b'M', a[0] as u8, 0, true, ALL).unwrap();
                big_font = g.load_anim(1, b'S', ALL); // the same order as there: both bring colours
                result = Some(format!("{:08x}", crc(&image.pixels())));
            }
            "background" => {
                g.load_background(a[0] as u8, ALL);
                result = Some(format!("{:08x}", crc(&g.palette.flash)));
            }
            "frame" => planes(&mut g, &|g| {
                g.video.draw_frame(&g.sprites[a[0] as usize], a[1], a[2], &view, a[4] as u8)
            }),
            "outline" => planes(&mut g, &|g| g.video.draw_outline(&g.sprites[a[0] as usize], a[1], a[2], &view)),
            "world" => {
                let (w, h) = (g.video.width, g.video.height);
                game_view = View { x: a[2], y: a[3], ..View::new(a[0], h - 40 - a[0], a[1], w - a[1]) };
                (g.scroll.x, g.scroll.y) = (a[4] as u8, a[5] as u8);
                (g.scroll.wave_start, g.scroll.wave_speed) = (a[6] as u8, a[7] as u8);
                let waves = a[8] != 0;
                planes(&mut g, &|g| g.video.draw_world(&game_view, &g.world, &g.background, &g.scroll, waves));
            }
            "full" => planes(&mut g, &|g| g.video.draw_full(&g.world, &g.background, &g.scroll)),
            "image" => planes(&mut g, &|g| g.video.draw_image(&image, &g.video.center_view.clone(), a[0])),
            "overlay" => {
                strip.fill(0);
                g.font.draw_text(&mut strip, &last, 0, 0);
                let v = View::new(a[0], a[0] + 15, a[1], a[1] + a[2]);
                planes(&mut g, &|g| g.video.draw_overlay(&strip, &v, 0));
            }
            "pattern" => planes(&mut g, &|g| {
                g.video.draw_pattern(&image, &g.video.center_view.clone(), a[0] as u8, a[1] as u8)
            }),
            "number" => planes(&mut g, &|g| {
                g.video.draw_number(a[0], a[1], 34, &g.sprites, &g.video.panel_view.clone(), 144, 6)
            }),
            "counter" => planes(&mut g, &|g| g.video.draw_counter(a[0], 5, a[1], 34, &g.sprites)),
            "swap" => {
                g.video.swap_pages();
                planes(&mut g, &|_| ());
            }
            "clear" => {
                g.video.clear_screen();
                planes(&mut g, &|_| ());
            }
            "paste" => g.world.paste_frame(a[1], a[2], &g.sprites[a[0] as usize]),
            "shaded" => g.world.paste_shaded(a[1], a[2], &g.sprites[a[0] as usize], 16),
            "edge" => g.world.paste_outline(a[1], a[2], &g.sprites[a[0] as usize]),
            "cut" => g.world.cut_out(a[1], a[2], &g.sprites[a[0] as usize]),
            "text" => {
                (g.font.colors[1], g.font.colors[2]) = (a[0] as u8, a[1] as u8);
                g.font.draw_text(&mut g.world, &last, a[2], a[3]);
                result = Some(format!("{:08x} {}", crc(&g.world.pixels()), g.font.text_width(&last)));
            }
            "big" => draw_big_text(&mut g.world, &last, &big_font, a[0], a[1] as u8, a[2] as u8),
            "box" => g.world.fill_box(a[0], a[1], a[2], a[3], a[4] as u8),
            "merge" => g.world.merge(&image, a[0], wide),
            "tint" => {
                g.palette.tint([0, 1, 2, 3].map(|i| a[i] as u8), a[4] != 0, a[5] != 0);
                g.palette.choose(Table::Base);
                result = Some(format!("{:08x}", crc(&g.palette.tinted)));
            }
            "fade" => {
                g.palette.choose(if a[0] != 0 { Table::Tinted } else { Table::Base });
                g.levels[BRIGHTNESS] = a[1] as u8;
                g.palette.adjust(g.levels[BRIGHTNESS]);
                g.palette.init_flash(g.levels[BRIGHTNESS]);
                g.rng.srand(a[8] as u16);
                (g.fade, g.fade_dir, g.fade_from) = (a[2], a[3], a[4]);
                (g.blinking, g.flash_time, g.flashing) = (a[5] != 0, a[6], a[7] != 0);
                (g.scroll.dx, g.scroll.dy) = (3, 255);
                let steps: Vec<String> = (0..4)
                    .map(|_| {
                        g.update_colors(false);
                        let s = g.scroll;
                        format!(
                            "{:08x}{},{},{},{},{},{},{}",
                            crc(&g.video.dac), g.fade, g.fade_dir, g.flash_time, s.x, s.y, s.wave_start, g.walk_frame
                        )
                    })
                    .collect();
                result = Some(steps.join("/"));
                g.palette.choose(Table::Base);
                g.levels[BRIGHTNESS] = 16;
            }
            _ => panic!("unknown call {what}"),
        }
        let result = result.unwrap_or_else(|| format!("{:08x}", crc(&g.world.pixels())));
        assert_eq!(result, expected, "{name} line {}: {call}", i + 1);
    }
}

#[test]
fn drawing() {
    draw("draw", false);
}

#[test]
fn drawing_wide() {
    draw("drawwide", true);
}
