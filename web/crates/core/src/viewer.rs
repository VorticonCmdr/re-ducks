//! Shows single blocks of a data file (phase 2). Not part of the game.
use crate::egg::{self, fatal_error, Frame, ALL};
use crate::game::Game;
use crate::image::{Image, Solid};
use crate::palette::Table;

const TOP: i32 = 10;

/// Frames beside each other, with their numbers
fn sheet(g: &Game, frames: &[Frame]) -> Image {
    let cell = |f: &Frame| (f.width.max(16) + 4, f.height + TOP);
    let mut places = vec![];
    let (mut x, mut y, mut row) = (0, 0, 0);
    for f in frames {
        let (w, h) = cell(f);
        if x + w > 480 {
            (x, y, row) = (0, y + row, 0);
        }
        places.push((x, y));
        x += w;
        row = row.max(h);
    }
    let mut image = Image::new(480, y + row);
    image.fill(0);
    for (i, (f, (x, y))) in frames.iter().zip(places).enumerate() {
        g.font.draw_text(&mut image, i.to_string().as_bytes(), x, y);
        image.paste_frame(x + f.ox, y + TOP + f.oy, f);
    }
    image
}

/// The map of a level with its objects, without ducks and tools
fn level(g: &mut Game, number: u8) -> Image {
    let l = egg::level(&mut g.eggs.find(b'L', number, ALL).unwrap());
    let solids: Vec<Solid> = (l.solids.iter())
        .map(|&(id, x, y)| {
            let Some(image) = g.load_image(b'Q', id, 80, false, ALL) else { fatal_error("Can't load solid object image", "") };
            Solid { image, x: x as i32, y: y as i32, id }
        })
        .collect();
    let Some(tiles) = g.load_image(b'T', l.tile_set, 16, false, ALL) else { fatal_error("Can't load tiles", "") };
    g.load_background(l.background, ALL);
    let mut world = Image::new(l.width as i32 * 20, l.height as i32 * 20);
    for y in 0..world.height {
        for x in 0..world.width {
            let tile = l.map[(y / 20 * l.width as i32 + x / 20) as usize] as i32;
            world.set(x, y, tiles.get(x % 20, tile * 20 + y % 20));
        }
    }
    solids.iter().for_each(|s| world.paste_solid(s));
    for y in 0..world.height {
        for x in 0..world.width {
            if world.get(x, y) == 0 {
                world.set(x, y, g.background.get(x & g.scroll.mask_x as i32, y & g.scroll.mask_y as i32));
            }
        }
    }
    g.palette.tint(l.tint, l.flags[4] != 0, l.flags[5] != 0);
    world
}

/// The picture of a block, or None if it has none. The colours are in `g.palette.bright` afterwards.
pub fn show(g: &mut Game, kind: u8, number: u8) -> Option<Image> {
    let mut r = g.eggs.find(kind, number, ALL)?;
    g.font.colors = [0, 111, 0];
    let image = match kind {
        b'A' | b'J' | b'M' | b'W' => {
            g.palette.choose(Table::Own);
            g.load_image(kind, number, 0, true, ALL)?
        }
        b'B' => g.load_image(kind, number, 64, true, ALL)?,
        b'Q' => g.load_image(kind, number, 80, false, ALL)?,
        b'T' => g.load_image(kind, number, 16, false, ALL)?,
        b'S' | b'C' => {
            if number >= 50 {
                g.palette.choose(Table::Own); // sprites of a scene, with its picture's colours
                g.load_image(b'M', number, 0, true, ALL);
            }
            let frames = g.load_anim(number, kind, ALL);
            sheet(g, &frames)
        }
        b'F' => {
            let shapes = egg::font(&mut r);
            let mut image = Image::new(320, 10 * (shapes.len() as i32 / 30 + 1));
            image.fill(0);
            g.font.colors = [0, 0x5b, 0x6f];
            for (i, s) in shapes.iter().enumerate() {
                g.font.draw_text(&mut image, &s.letters[..1], i as i32 % 30 * 10 + 4, i as i32 / 30 * 10 + 1);
            }
            image
        }
        b'D' | b'E' | b'H' | b'Y' => {
            g.palette.choose(Table::Own);
            let mut image = g.load_image(b'M', 7, 0, true, ALL)?;
            g.font.draw_text_block(&mut image, &egg::texts(&mut r), 1, 270);
            image
        }
        b'L' => level(g, number),
        _ => return None,
    };
    g.palette.adjust(13); // 13 leaves the colours as they are stored
    g.palette.choose(Table::Base);
    Some(image)
}
