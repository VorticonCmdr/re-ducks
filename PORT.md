# Plan: Ducks in the browser (Rust, WebAssembly, npm, Vite)

**Goal:** the complete game, from the title screens to the end sequence, in a web page. It behaves
like the DOS version tick for tick, and this is proven against the original program, not judged by eye.

**Source of truth:** `src/ducks.cpp`. It compiles to the original bytes, so what it says is what
the game does, mistakes included.

Status: approved 2026-12-26; all phases built and compared by 2026-12-27. Open: listening next to DOSBox, Safari, mouse capture and full screen in Firefox, and playing it.

## What the source tells us

| Finding | Consequence |
|---|---|
| The game is one blocking program. In play it waits in one place, `flip_page()`, with 30 calls outside `wait_frames()`. Only the start, the error screen and the palette cheat wait for a key by themselves | Translate to `async` Rust: `flip_page().await`. The code keeps its shape; no threads, no hand-made state machines |
| `flip_page()` is `delay(31 - speed)` plus waiting for the screen: 70 Hz at 320 x 200, 60 Hz at 360 x 240 | The page needs its own clock. One animation frame per game frame would be wrong on nearly every monitor |
| Colours are changed after the page flip and during the picture before the next one | A picture is shown when the game reaches the *next* wait, with the colours of that moment |
| All chance comes from Borland's `rand()`: `seed = seed * 0x015A4E35 + 1`, result `(seed >> 16) & 0x7fff` (read from the library code in the EXE) | Three lines of Rust. The order of the calls must stay, also in functions that only draw or play sound |
| `Main.egg` has 6 rolling demos with seed and inputs, for levels 11, 26, 36, 49, 53, 63 | Ready-made regression tests, but for 6 of 84 levels only |
| `int` has 16 bits, `char` is unsigned (`-K`), `long` has 32 | `i16`, `u8`, `i32` stay. `usize` only at the moment of indexing |
| Drawing goes plane by plane, and `draw_list()` changes actions while it draws the first plane | Keep the four passes at first; simplify only where the comparison stays equal |
| Pointers into lists (`leader`, `near_thing`) point at places, not at ducks | List and index instead of references |
| Mouse input is relative (`int 33h`, function 11) | Pointer Lock, with a fallback |

### Places where the original leaves its own memory

Rust would stop there, so each needs a decision. Known so far:

- `load_level()`: without a leading duck `ducks.current` is 255, and `ducks.items[255].dx` is written,
  outside the list. The port leaves the write out. The same test, `if (ducks.current)`, also skips
  the starting direction when the leader is duck 0; that behaviour stays.
- `text_colors` has two entries, but `[2]` is used everywhere. It lands in the unused letter 0 of
  the font. In the port the array has three entries.
- `play_level()` reads `demo_moves[demo_move]` also without a demo (null pointer, value unused), and in
  a demo one entry **past the end** once the last move is over. Then the leader's direction comes from
  whatever is in memory. This happens in
  demos 0, 2 and 3, in the last ticks, when the level is already decided. Only in demo 2 is there still a leader;
  the original reads a 0 there, which gives the direction -5. The port reads 0 past the end.
- `draw_text_block()` looks for the next space behind the end of a string when the last word does not fit. Any
  byte 32 in memory ends the search, without an effect on the result. The port stops at the end of the string.
- Beside and above the world the program reads its memory manager: every row is a block of its own, with a
  header of 4 bytes, one behind the other. Ducks and explosions at the edge do look there, some ways of
  a level depend on it, so the port computes what is there (`Image::outside`). Three rows
  above the world the original takes an address from free memory. Nearly always it is 0, the PC's
  interrupt table, whose content differs between computers; the port uses that of the emulator. Rarely
  something else was left there. Then a duck at the upper edge can turn round in one version and leave
  the world in the other: seen in 1 of 343 recorded games (level 202), which is compared up to that moment.
- An explosion above the world has the height 65534. In 360 x 240 it is drawn too low, because one
  comparison there has 32 bits; the port repeats that.
- After `free_level()` the program still draws with freed lists while the picture fades. Nothing of it is seen.
- A page with more than 30 lines overwrites the stack. The port leaves out the lines behind the 30th.
- `egg_files` is a null pointer. The port has a real list.

## Structure

    web/
      package.json, vite.config.ts, index.html
      src/                 TypeScript: canvas, clock, mouse and keys, sound, storage
      crates/
        core/              the game. No dependencies, no browser, no clock of its own; tests/ compares it with traces/
        wasm/              thin layer for the browser (wasm-bindgen)
      traces/              what the original does
    tools/oracle.py        runs the original program and writes the traces
    tools/drawtest.py      calls single functions of the original

**Core and page.** The core is one future that owns the whole game state. The page calls
`frame(input)`, which runs it to the next wait. Then the page collects:

- the picture (one byte per pixel) and the 256 colours,
- how long this picture lasts, in screen periods,
- sounds to start and stop,
- files to write.

The executor is a few lines, since only one future exists and it only ever waits for the page.

**Modules of the core**, along the order of `ducks.cpp`: `rng`, `egg` (files), `image`, `video`
(pages, planes, palette), `text`, `things` (lists, movement, contacts), `level`, `play`, `menu`,
`scenes` (title, episode, help, level choice), `shell` (settings, saved games, main loop), `finale` (end
sequence), and for the tests `replay` and `trace`. Function names
stay as in `src/`, so both versions can be read side by side.

**Picture.** A canvas of 320 x 200 or 360 x 240, coloured from the palette in software and scaled to
4:3 without smoothing. WebGL is not needed for 64,000 pixels.

**Sound.** The core tells which function of `sound.c` the original would call. The page has the rules for voices and
the mixer (`mixer.ts`, 8 voices, blocks of 256 samples) in the browser's thread for sound, at
11,000 Hz (22,000 when the game's fast mode, key D, is on). The page's first click or key, which
browsers demand before sound, takes the place of the game's "press any key" screen.

**Files.** `SETTINGS.DAT` and `GAME1.SG` to `GAME5.SG` keep their exact format, stored in the browser, with
import and export. Files can be moved between the DOS game and the web version.

**Tools.** `wasm-pack build --target web`, called from npm scripts; Vite can load the result without a plugin.

    npm run dev      build the wasm, start Vite, rebuild when Rust files change
    npm run build    static files in web/dist
    npm test         Rust tests, comparison with stored traces, TypeScript checks

Already installed: Rust 1.100 with the wasm32 target, wasm-pack 0.15.1, Node 25, npm 11. `npm install`
would add Vite (now 8.4.6), TypeScript and Vitest.

## Proof: the original as the judge

`tools/oracle.py` runs the unpacked original in the Unicorn emulator, which `tools/unpack.py` already
uses. It supplies the few things the game asks of the machine: DOS files, mouse, keyboard, timer,
VGA ports and memory. Sound is skipped as with ESC at the start, but the calls are written down. We know the address of every function and
variable, so at each `flip_page()` it can write down:

- tick, `rand` seed, score, lives, time left,
- every entry of the six lists,
- a checksum of the picture and of the colours.

The Rust version writes the same from the same inputs. The first line that differs points at the mistake.
Inputs are the 6 demos, scripts for menus and scenes, and random play in all 84 levels with fixed seeds.
Random play need not solve a level; it has to reach as much code as possible, and we measure which functions it reached.

The traces hold only numbers and checksums, no pictures or texts of the game, so they can be committed.

What this does **not** prove: speed, sound, and the feel of the mouse. Those need a person playing.

## Phases

### 0. Frame (done 2026-12-26)
Folders, Vite page, wasm module, `flip_page().await` with a test picture; clock with 70 and 60 Hz.
**Done when** `npm run dev` and `npm run build` work, and the measured speed is right on a 60 Hz and
a simulated 120 Hz display.
**Result:** 70.27 and 60.04 pictures a second in Chrome on a 60 Hz display (wanted: 70.09 and 59.98). The
clock is tested for displays from 30 to 240 Hz. The page shows a test picture.

### 1. Oracle (done 2026-12-26)
The original runs in the emulator, from the start to a running demo, and writes traces.
**Done when** two runs give the same trace, all 6 demos run to their end, a screenshot equals DOSBox, and the
memory questions above are answered.
**Result:** `tools/oracle.py` runs the untouched program, also from `main()` through titles and menu into a
demo. Every demo's level ends within 4 ticks of its last recorded move. 15 different screenshots of titles and menu and 4
of a demo, taken from DOSBox, appear in the emulator pixel for pixel, fades included. The traces are in `web/traces`:
the 6 demos in both screen sizes, and the titles.

### 2. Data and pictures (done 2026-12-26)
EGG reader, images, palette, fonts, text, sprites. A temporary page shows any block.
**Done when** all 303 blocks are read exactly, equal to `tools/egg.py`, and the drawing functions pass comparison.
**Result:** all 303 blocks equal. `tools/drawtest.py` calls the original's functions in the emulator with random
arguments, and the port repeats the calls: 2,539 steps of drawing in both screen sizes, all 65 pictures and
43 text pages in three widths each give the same checksums. Small deliberate mistakes in the port are noticed.
Not compared yet, because they belong to later phases: the overview map of a level, the bouncing title, the boxes of the level choice.

### 3. One level (done 2026-12-26)

`load_level`, movement, tools, contacts, sparks and `play_level` (`things.rs`, `level.rs`, `play.rs`),
and a page that plays level after level with mouse and keys, still without menus and sound.

- Equal to the original at every `flip_page()` (all things, chance, score, sounds started, colours,
  picture), in both screen sizes: the 6 demos, 7 levels played with random input (`oracle.py play`),
  and level 1 won with the mouse. 28 runs in all.
- In headless Chrome, with real mouse and key events: level 1 won, level 2 follows; giving up starts
  the level again; the mouse is captured, Esc pauses. Without a captured mouse the game goes on, and
  the pointer follows while it is over the picture.
- Counter-check with 6 planted mistakes: 4 are noticed. **Not** noticed: another deadly height of a
  fall (`fall > 50`) and another depth of digging (`depth > 28`), because no run gets there. Both
  numbers were compared with the source. Phase 4 needs runs that reach them.
- `/blocks.html` still shows the blocks of the data file, on the development server only.

### 4. All levels (done 2026-12-27)
Play against the oracle in all 84 levels, both screen sizes, every tool and level flag.
**Done when** there is no difference, and every function of the level code was reached or is listed with a reason.

**Result:** 343 games in all 84 levels, each in both screen sizes, are equal at every `flip_page()`: 686 runs,
about half a million pictures. Random play alone left gaps, so `examples/explore.rs` searches in the port, which
is much faster than the emulator, for input that reaches new branches, and for ducks that walk
through the door of a bonus level. `tools/explore.py` chooses the games and records them with the original.
The search ran with overflow checks and found no crash.

- Mistakes found this way: what ducks and explosions at the edge of the world find outside of it (see above).
- One of the games (level 202) is only compared up to picture 732, for the reason above. Accepted as an
  exception on 2026-12-27.
- Counter-check: planted mistakes are noticed, now also the two that phase 3 missed (`fall > 50`: 6 runs differ,
  `depth > 28`: 8), and a world that is not solid outside (18).
- Every function of the level code was reached. Not reached are only (`tools/explore.py missed`):
  the error messages for missing memory and damaged files, jumps that cannot happen,
  `center_axis()` for worlds smaller than the screen (reached in 360 x 240, where the count is not taken), and a few
  instructions in `move_thing()`, `game_keys()`, `play_level()` and `move_sparks()`, which were compared by reading.

### 5. The game around it (done 2026-12-27)
Menus, episodes, help, high scores, demos, saved games, registration, cheats, bonus levels, title and end sequence.
**Done when** scripts through every menu and scene equal the original, and settings and saved games are
byte-identical to those the original writes.

**Result:** 43 scripts (`tools/sessions.py`), each in both screen sizes, are equal at every picture: random
number, score, menus, all options, what is drawn and what is seen in red, green and blue, every sound, and the checksums of the
written files. They cover all menus, the end sequence, a bonus level, the high scores, registration,
the cheats, 12 random players, files of version 1.1, the log of a demo, and a second data file
made for the test (its levels are taken from `Main.egg` when the test runs).

- Counter-check: a wrong number of extra lives and a wrong kind of menu button are noticed.
- Colours are compared as seen, because the scenes leave unused palette entries undefined.
- Not reached: error messages, `put_pixel_wide()` and other branches for 360 x 240 (equal, but the count is
  only taken in 320 x 200), and an episode without a title picture.

### 6. Sound (done 2026-12-27, but for a listener)
Effects, loops, ambience, volume, fast mode.
**Done when** the same sounds start at the same ticks as `play_sample` and `loop_sample` in the oracle
(their calls are recorded there even without a sound card), and it sounds right next to DOSBox.

**Result:** all calls of `play_sample`, `loop_sample`, `stop_loop`, `load_ambient`, `play_ambient`, `free_samples`
and `set_sampling_rate` in the 86 sessions are the same, with volume and order. `tools/soundtest.py` lets the
original's `sound.c` and `sb.c` mix 2,338 random commands in the emulator; `mixer.ts` gives the same 2,160
blocks, sample for sample. In headless Chrome sound arrives at the output and stops with the pause.
**Open:** nobody has listened to it next to DOSBox yet.

### 7. For the web (done 2026-12-27, but for Safari, the captured mouse in Firefox, and a player)
Full screen, pause when the tab is hidden, import and export of files, choice of other EGG files (the
job of `PickEggs`), error page, test in Chrome, Firefox and Safari.
**Done when** the built page runs from a plain static server, and you have played it.

**Result:** the built page asks for `Main.egg`, keeps it in the browser (IndexedDB), refuses other files, plays, stores settings and
saved games (localStorage) and has them after a reload. Pause, full screen, leaving, quitting through the menu
and the error page work. Tested in headless Chrome with real mouse and key events, served by `vite preview`.
In headless Firefox 162 the same steps work: files, sound, keys, mouse, pause, reload, error page. Mouse capture and
full screen could not be tested there, since a headless Firefox refuses both to any page ("not focused");
the game went on without them, as intended.
**Open:** Safari; mouse capture, Esc while the mouse is captured, and full screen in Firefox; and a person who plays it.
**Played** on 2026-12-27 from `npm run lan`: works, but the animations may be a bit too fast (see README.md, Speed).

## Where the web version must differ

| Original | Web version |
|---|---|
| ESC gives up the level, which costs a life | Browsers use ESC to free the mouse. In a level it pauses the game; Q gives up, as it already did in the original. In menus and scenes ESC works as before |
| Sound card, XMS and BLASTER checks | Left out |
| Settings and scores are written when the game is quit | Also at every menu, since web pages are often just closed |
| `PickEggs` writes the list of data files to `EGGS.INI` | The start page has the list |
| "Quit" returns to DOS | Shows the last pictures, then the start page |
| Speed also depended on the computer | A fast computer is assumed, so it can feel faster than it did then (see README.md, Speed); the speed setting works as before |

Not included: touch control, better graphics, new levels, network high scores. They can come
later, since the core knows nothing about the browser.

## Decisions (2026-12-26)

1. **Game data.** The public page is published without `Main.egg` and asks visitors for the file.
   `npm run dev` takes it from `game/`.
2. **Original mistakes stay.** Only accesses outside the game's own memory are repaired.
3. **Level 202** (2026-12-27): the one game that depends on leftover memory stays a documented exception.
