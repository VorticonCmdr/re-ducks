# Map of the original programs

All addresses are offsets into the load image (segments counted from 0), as in `build/`.
Measured with `tools/`; the segment borders are exact, the purposes are first readings.

## Ducks.exe, unpacked (0x1ba9c bytes, entry 0:0, stack 1c72:0080)

| Image | Frame | What | Source |
|---|---|---|---|
| 00000-04ca0 | 0000 | Startup and `CL.LIB` | library |
| 04ca0-14628 | 04ca | Main game, 194 functions, 63,880 bytes | `src/ducks.cpp` |
| 14628-149ea | 1462 | Sound front end, 10 functions, 962 bytes | `src/sound.c` |
| 149ea-159ae | 149e | Sound Blaster, 38 functions, 4,036 bytes | `src/sb.c` |
| 159ae-15a49 | 159a | XMS memory, 8 functions, 155 bytes | `src/xms.c` |
| 15a49-15bef | 15a4 | BLASTER settings, 2 functions, 422 bytes, one padding byte after it | `src/blaster.c` |
| 15bf0-18938 | 15bf, 1837 | 8087 emulator | library |
| 18940-18950 | 1894 | `far` variables of the main game: two pointers to text tables at 0 and 4 | `src/ducks.cpp` |
| 18950- | 1895 | DGROUP | |

The far segment holds the menu texts (150 lines) and the extended texts (152 lines).

### DGROUP

| Offset | What |
|---|---|
| 0000-0093 | Borland's startup data |
| 0094-2b98 | Initialised data of the five game modules, in link order |
| 2b9a-314c | Library data |
| 314c-3dc4 | Uninitialised data (cleared at start) |
| 3dc4- | Stack |

The game keeps large zero-filled variables in *initialised* data. They were written with an
explicit initialiser, or are static with one; the pilot will show which.

## PickEggs.exe (22,516 bytes of code, stamp 0x61)

| Image | Frame | What | Source |
|---|---|---|---|
| 00000-042e7 | 0000 | Startup and `CL.LIB` | library |
| 042e7-057e5 | 042e | The program, 24 functions, 5,374 bytes, then 11 zero bytes | `src/pickeggs.cpp` |
| 057f0- | 057f | DGROUP: startup to 0093, program, library from 0a3a, uninitialised 0ba8-0ce1 | |

## Things the code shows

- No module was compiled with `-O`: jumps to the next instruction and unreachable jumps
  after `jmp` are in all five.
- One `interrupt` function, `sb_handler`: 1589c, the Sound Blaster IRQ handler.
- Never called directly: 05761, 057a1, 0638f, 06c29, 144cd, 144d7, 14883, 1599a, 159d9 and
  1589c. Some are reached through a function pointer (6 places store one), 144d7 looks
  like `main`; the others are probably dead code. They are in the file, so they must be in
  the source.
- Switches exist as jump tables and as value tables.
