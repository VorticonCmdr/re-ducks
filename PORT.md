# Plan: Ducks in the browser (Rust, WebAssembly, npm, Vite)

**Goal:** the complete game, from the title screens to the end sequence, in a web page. It behaves
like the DOS version tick for tick, and this is proven against the original program, not judged by eye.

**Source of truth:** `src/ducks.cpp`. It compiles to the original bytes, so what it says is what
the game does, mistakes included.

Status: approved 2026-12-26; phases 0 to 3 done, phase 4 next.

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
`scenes` (title, episode, end sequence), `store` (settings, saved games), `sound`. Function names
stay as in `src/`, so both versions can be read side by side.

**Picture.** A canvas of 320 x 200 or 360 x 240, coloured from the palette in software and scaled to
4:3 without smoothing. WebGL is not needed for 64,000 pixels.

**Sound.** The core keeps the original's rules for voices. The page plays each sample with Web Audio
at its 11,000 Hz (22,000 when the game's fast mode, key D, is on). The page's first click or key, which
browsers demand before sound, takes the place of the game's "press any key" screen.

**Files.** `SETTINGS.DAT` and `GAME-1.SG` to `GAME-5.SG` keep their exact format, stored in the browser, with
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
VGA ports and memory. Sound is skipped as with ESC at the start. We know the address of every function and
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

### 4. All levels
Random play against the oracle in all 84 levels, both screen sizes, every tool and level flag.
**Done when** there is no difference, and every function of the level code was reached or is listed with a reason.

Random play alone leaves gaps (see phase 3), so this also counts which actions, sounds and branches
the runs reach, and adds runs with chosen input for the rest.

### 5. The game around it
Menus, episodes, help, high scores, demos, saved games, registration, cheats, bonus levels, title and end sequence.
**Done when** scripts through every menu and scene equal the original, and settings and saved games are
byte-identical to those the original writes.

### 6. Sound
Effects, loops, ambience, volume, fast mode.
**Done when** the same sounds start at the same ticks as `play_sample` and `loop_sample` in the oracle
(their calls are recorded there even without a sound card), and it sounds right next to DOSBox.

### 7. For the web
Full screen, pause when the tab is hidden, import and export of files, choice of other EGG files (the
job of `PickEggs`), error page, test in Chrome, Firefox and Safari.
**Done when** the built page runs from a plain static server, and you have played it.

## Where the web version must differ

| Original | Web version |
|---|---|
| ESC gives up the level, which costs a life | Browsers use ESC to free the mouse. It pauses the game instead; Q gives up, as it already did in the original |
| Sound card, XMS and BLASTER checks | Left out |
| "Quit" returns to DOS | Shows the last pictures, then the start page |
| Speed also depended on the computer | A fast computer is assumed; the speed setting works as before |

Not included: touch control, better graphics, new levels, network high scores. They can come
later, since the core knows nothing about the browser.

## Decisions (2026-12-26)

1. **Game data.** The public page is published without `Main.egg` and asks visitors for the file.
   `npm run dev` takes it from `game/`.
2. **Original mistakes stay.** Only accesses outside the game's own memory are repaired.
