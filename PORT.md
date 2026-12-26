# Plan: Ducks in the browser (Rust, WebAssembly, npm, Vite)

**Goal:** the complete game, from the title screens to the end sequence, in a web page. It behaves
like the DOS version tick for tick, and this is proven against the original program, not judged by eye.

**Source of truth:** `src/ducks.cpp`. It compiles to the original bytes, so what it says is what
the game does, mistakes included.

Status: proposed 2026-12-26. Nothing below has been started.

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
  whatever is in memory. Phase 1 shows whether any demo runs that long.
- `egg_files` is a null pointer. The port has a real list.

## Structure

    web/
      package.json, vite.config.ts, index.html
      src/                 TypeScript: canvas, clock, mouse and keys, sound, storage
      crates/
        core/              the game. No dependencies, no browser, no clock of its own
        wasm/              thin layer for the browser (wasm-bindgen)
        trace/             runs the core natively and writes traces for the comparison
    tools/oracle.py        runs the original program and writes the same traces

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

### 0. Frame
Folders, Vite page, wasm module, `flip_page().await` with a test picture; clock with 70 and 60 Hz.
**Done when** `npm run dev` and `npm run build` work, and the measured speed is right on a 60 Hz and
a simulated 120 Hz display.

### 1. Oracle
The original runs in the emulator, from the start to a running demo, and writes traces.
**Done when** two runs give the same trace, all 6 demos run to their end, a screenshot equals DOSBox, and the
memory questions above are answered.
**Risk:** this is the least certain part. If the emulator fails or is too slow, use DOSBox with
its debugger bridge: slower, and harder to repeat exactly.

### 2. Data and pictures
EGG reader, images, palette, fonts, text, sprites. A temporary page shows any block.
**Done when** all 303 blocks are read exactly, equal to `tools/egg.py`, and the drawing functions pass comparison.

### 3. One level
`load_level`, movement, tools, contacts, sparks, `play_level`; mouse and keys in the browser.
**Done when** all 6 demos equal the original in every tick and picture, and a level can be played with the mouse.

### 4. All levels
Random play against the oracle in all 84 levels, both screen sizes, every tool and level flag.
**Done when** there is no difference, and every function of the level code was reached or is listed with a reason.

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

## Decisions for you

1. **Game data on a public page.** `Main.egg` stays out of the repository, and `npm run dev` takes it from `game/`.
   Proposal: the published page contains no game data and asks for the file, until the author has agreed to
   more. For your own use a build option includes it.
2. **Original mistakes.** Proposal: keep everything that can be noticed in play, and repair only access to foreign memory.
