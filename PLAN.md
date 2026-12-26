# Plan: byte-exact source for Ducks

**Goal:** C and C++ source that Turbo C++ 3.0 compiles and TLINK links into `game/PickEggs.exe`
and the unpacked `game/Ducks.exe`, byte for byte. Last step: pack Ducks with DIET and get
the shipped file.

Names, comments and file names are not in the binaries. Those will be ours.

## What we know (measured 2026-12-26)

| Finding | Evidence |
|---|---|
| Runtime is Turbo C++ 3.0, large model | `C0L.OBJ` and `CL.LIB` match; `EXEC` in PickEggs rules out BC++ 3.0 |
| The Sound Blaster module is **C** | `outp()` leaves a `mov al,0` when compiled as C, not as C++. The EXE has it 27 times |
| It was built **without `-O`** | `-ml -2 -G` gives two functions (`149ea`, `14a07`) with 0 differences; `-O` removes the `jmp $+2` that the EXE has |
| The main segment is also unoptimised | 61 `jmp $+2`; expected flags `-ml -2 -G`, still to be proven. It is **C++** (23 functions call `delete`) |
| Main game is **one source file** | One segment of 63,880 bytes. Of 1,138 near-form calls only 4 have the `nop` that TLINK adds for forward or cross-file calls |
| PickEggs is separate and small | One segment, no 286 code |

### Code to reconstruct (image offsets, Ducks unpacked)

| Part | Range | Bytes | Functions |
|---|---|---|---|
| PickEggs | `42e7-57e5` | 5,374 | 24 |
| Ducks: XMS | `159ae-15bef` | 577 | 10 |
| Ducks: sound front end | `14628-149ea` | 962 | 10 |
| Ducks: Sound Blaster | `149ea-159ae` | 4,036 | 38 |
| Ducks: main game | `4ca0-14628` | 63,880 | 194 |
| **Total** | | **74,829** | **276** |

Counted by control flow in phase 1; details are in [docs/map.md](docs/map.md). The rest is Borland's library: we link it
and do not reconstruct it. For scale, Scorched was 862 functions and 244,881 bytes.

## Rules taken from Scorched

1. **Work from disassembly, not Ghidra C.** Decompiled C hides block order, stack slots,
   register use and reloads, which are exactly what has to match. Ghidra may be used for
   cross-references and names only.
2. **A mismatch is a source-shape problem until proven otherwise.** Almost every supposed
   "compiler wall" in Scorched was one.
3. **Fix the first differing instruction only**, then compile again.
4. **Check the masked addresses too.** Masking hid swapped sin/cos and wrong globals.
5. **Compare the full function length**, up to the next function.
6. **Check that the OBJ is new** before believing a result; a stale one looks like "no change".
7. **Data has its own check**: order, size and owner of every variable and string.
8. `scorched/docs/PATTERNS.md` is a starting point, not a rule book: it describes BC++ 4.0
   with `-v`. Each pattern needs a TC++ 3.0 check before we rely on it.

## Phases

### 0. Set up (done 2026-12-26)
- `git init`; ignore `game/`, `private/`, `toolchain/`.
- `tools/unpack.py`: unpack Ducks at two load addresses and derive the relocations (707).
  Write an unpacked EXE and check that it runs. This is the reference for Ducks.
- Port `omf.py`, `exe.py`, `cmpfn.py`, `rebuild.py`, `diag.py`, `addresses.py`, `layout.py`
  from Scorched: TC++ 3.0, two programs, `rel16` calls checked by target.
- One build command: stage, compile in DOSBox (T:), wait for a fresh OBJ, compare.

**Done when** the two known sound functions pass and a deliberately wrong one fails.

### 1. Map (done 2026-12-26)
- Function list from call targets, function pointers and prologues, with exact lengths.
- Library map from the TC3 `.LIB` files, so calls show names such as `fopen`.
- Annotated disassembly (`asm/`), one file per function: callers, callees, strings, globals.
- Data map: every DGROUP address with its users and access width; far data segments
  (`1837`, `1894`, `1ba9`, `1c72`) explained.

**Done when** every byte of both images is library, game code, game data or padding.

### 2. Pilot: PickEggs (done 2026-12-26)
Small, not packed, contains its linker stamp, and shares file formats with Ducks. Carry it
through **to the finished link**, not only to matching functions. Scorched left the link
until last, and it was still open after all code and data matched.

**Done when** the built `PickEggs.exe` is identical to the shipped one.

**Result:** identical, 26,518 bytes. C++, `-ml -K -G`, TLINK 7.00 without options. Ducks is
built with `-G` too, and its main file is C++. See [docs/patterns.md](docs/patterns.md).
Whether debug options (`-v`, `-y`) were used stays unknown; they are not needed.

### 3. The three small Ducks modules (done 2026-12-26)
XMS, sound front end, Sound Blaster. They fix the flags and the hardware idioms.

**Done when** all three match completely, addresses and data included.

**Result:** 58 functions, 5,576 bytes, and all their data. A trial link with a small `main`
gives the original code, apart from the addresses the linker fills in. The Sound Blaster
module is C; XMS and sound effects give the same bytes as C and as C++, kept as C. The mixer looks like SMIX by Ethan Brodsky
(recognised from memory, not compared with its source).

### 4. Main game (done 2026-12-26)
One file means order matters: a backward call is 4 bytes (`push cs; call`), an external one
5. So the working file always holds **all functions in original order**, with an empty stub
for each one not yet written. Calls then have the right form from day one.

- Fix structs and globals first (for example the 41-byte and 14-byte records).
- Go through the segment in address order, in batches of neighbouring functions.
- Park a function after about 5 failed attempts, note the first difference, return later.
- Inline assembly (VGA and timer code) is written as `asm` or register pseudo-variables,
  decided by the bytes.
- Commit after every verified batch, and re-run the check over everything.

**Done when** all functions, addresses and data match with no stubs left.

**Result:** 194 functions, 63,880 bytes, and 10,348 bytes of data, in `src/ducks.cpp`
(C++, `-ml -2 -G -K`, no `-O`). With the small modules: 276 of 276 functions of both programs.
Names are ours.

### 5. Link and pack (done 2026-12-26)
- Link Ducks and compare with the unpacked reference: code, data, relocations, stack size.
- Pack with DIET and compare with the shipped `Ducks.exe`.

**Result:** identical, 63,362 bytes. TLINK 7.00 without options, then DIET 1.45f without options.
Link order `DUCKS SOUND SB XMS BLASTER`, libraries `EMU MATHL CL`. The link showed that the
BLASTER settings are a source file of their own.

### 6. Prove and document (done 2026-12-26)
- Clean rebuild of both programs from an empty folder with one command; compare hashes.
- Play a bundled rolling demo in both versions and compare the screens.
- Notes on file formats (EGG, saved games, `settings.dat`) and on patterns new to TC++ 3.0.

**Result:** `tools/rebuild.py` builds both programs in an empty folder in a few seconds, and
both are identical. Changing one letter in the source makes it fail, as it should. The notes are in
`docs/formats.md`; `tools/egg.py` tests them on all 303 blocks of `Main.egg`. The comparison of a
played demo was dropped: identical files behave identically.

## Risks

| Risk | What we do |
|---|---|
| The main file may be too big for `TCC` in DOSBox | Tested: 65 KB of generated code compiles in 4 s |
| DIET version and options unknown | Solved: `unp4-src/diet.exe` is 1.45f; default options give the shipped file |
| Unpacking loses the original EXE header of Ducks (linker stamp, relocation order) | Header fields are proven only by packing, or by analogy with PickEggs |
| Original inline assembly has several spellings with the same bytes | Accept any that matches and mark it |
| `emu2` cannot run `TCC` or TLINK 7.00 | DOSBox bridge, batch compiles |
