# Ducks: byte-exact source

Reconstruction of the C/C++ source of *Ducks* v1.21 (Hungry Software, 1998-2000) and its egg
selector `PickEggs`, so that Turbo C++ 3.0 produces the original bytes. See
[PLAN.md](PLAN.md) for the method and [docs/toolchain.md](docs/toolchain.md) for the compiler.

The game, the compiler and everything generated from them are not in the repository.

**Play it in the browser: <https://vorticoncmdr.github.io/re-ducks/>.** The page has no game data: it asks for
`Main.egg` from the folder `Eggs` of your copy of Ducks, and the file stays in your browser. You need a mouse.

## Registration

Hungry Software stopped selling Ducks and published a registration code for everyone:

    Name: EVERYONE
    Key:  004893

Enter it in the game under OPTIONS, REGISTER DUCKS. Sources, both from the Internet Archive: the
[Ducks page](https://web.archive.org/web/20100916182553/http://www.hungrysoftware.com/games/ducks/)
("now it's yours for free") and the
[download page](https://web.archive.org/web/20110515105251/http://www.hungrysoftware.com/games/ducks/download.html)
with the code. The game is free of charge; the pages do not mention a licence for its source.

## Setup

    python3 -m venv .venv && .venv/bin/pip install capstone unicorn
    .venv/bin/python tools/unpack.py            # game/Ducks.exe -> build/
    .venv/bin/python tools/rtlnames.py ducks    # library functions; also: pickeggs
    .venv/bin/python tools/map.py ducks         # functions, disassembly, data; also: pickeggs

## Build both programs

    .venv/bin/python tools/rebuild.py

Compiles, links and packs everything in an empty folder and compares the results with the
shipped files. It needs `toolchain/` (see [docs/toolchain.md](docs/toolchain.md)) and DOSBox at
its shell prompt with the bridge on port 8386. The steps above are only needed for the working loop.

The formats of the data files are in [docs/formats.md](docs/formats.md); `tools/egg.py` reads them.

## Working loop

    .venv/bin/python tools/build.py sb          # compile src/sb.c in DOSBox (bridge on 8386)
    .venv/bin/python tools/check.py -v sb       # compare with the original
    .venv/bin/python tools/check.py -d dsp_read sb      # one function side by side

    .venv/bin/python tools/build.py -all        # compile everything
    .venv/bin/python tools/link.py pickeggs     # link, compare the whole EXE
    .venv/bin/python tools/link.py ducks        # link, compare, pack, compare

Both programs are done: `link.py pickeggs` and `link.py ducks` give files identical to the shipped
`PickEggs.exe` and `Ducks.exe` (Ducks is packed with DIET 1.45f after linking).
Source shapes and flags learned so far are in [docs/patterns.md](docs/patterns.md).

Helpers: `tools/try.py FILE` compiles a small test and lists its code, `tools/lift.py` drafts C from
the disassembly, `tools/names.py` updates `names/ducks.txt` from the source order.

Read a function in `build/asm/<program>/<address>.asm`, change the source in `src/`, and
name functions and variables in `names/`. Run `map.py` again to see new names.
DOSBox must be at its shell prompt; the build mounts `toolchain/` as T:.

## Web version

A port to Rust and WebAssembly is in `web/`; [PORT.md](PORT.md) has the plan, the results and what differs.
It needs Rust with the `wasm32-unknown-unknown` target, `wasm-pack` and Node.

    cd web && npm install
    npm run dev                                 # play; takes Main.egg from game/. /blocks.html shows its contents
    npm run lan                                 # the same for other devices in the network; accept the certificate warning
    npm run build                               # static files in web/dist, without Main.egg: visitors choose their own
    npm test                                    # compares the port with what the original did

    .venv/bin/python tools/oracle.py demo 3     # the original, in an emulator, step by step
    .venv/bin/python tools/oracle.py traces -check
    .venv/bin/python tools/drawtest.py -check   # single functions
    .venv/bin/python tools/soundtest.py -check  # its mixer
    .venv/bin/python tools/sessions.py check    # menus and scenes, 10 minutes; one of them: check NAME
    .venv/bin/python tools/explore.py check     # all levels, half an hour
    .venv/bin/python tools/explore.py missed    # code of the original that no recording reached

The tests need the game's data file, `game/Eggs/Main.egg`. The page has to come from a web server (`npm run preview`
is one), not from a file on the disk. Settings and saved games of the DOS version can be brought in and taken out.

### GitHub Pages

`.github/workflows/pages.yml` runs the page's tests, builds it and publishes `web/dist` at every push to `main` that changes `web/`.
It stops if an EGG file is in the result. The comparison with the original does not run there, because it
needs `Main.egg`: run `npm test` before a push.

### Playing

- Left button: use the tool, choose in menus. Right button, held: the leading duck walks to the pointer. Middle
  button, arrow keys left and right, 1 to 9: another tool. Q gives up a level, D is double speed, Esc pauses. It needs a mouse.
- `npm run lan` serves `https://<address of this computer>:5443/`. HTTPS is needed because browsers allow this kind of sound
  only there or on `localhost`. The certificate is made at the first start and stays in `build/lan/`; delete that
  folder when the address has changed. Everyone in the network can load the page, `Main.egg` included.

### Speed

The port runs like the original on a very fast computer: 70 pictures a second in 320 x 200, 60 in 360 x 240. The game
moves one step per picture, so a slower computer slowed down everything. The original executes about 1.6 million
instructions for each picture of a level, which gives by calculation (not timed in DOSBox or on a real computer):

| DOSBox cycles | Pictures per second, 320 x 200 |
|---|---|
| 25,000 | 14 |
| 60,000 | 32 to 35 |
| 100,000 | 35 |
| 200,000 and more | 70 |

If it feels too fast: OPTIONS, GAME SPEED, to the middle or slightly below. At 3 to 16 of 31 the port shows 35
pictures a second.
