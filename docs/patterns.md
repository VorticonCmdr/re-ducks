# Source shapes and flags (Turbo C++ 3.0)

Each entry was seen in a byte-exact build, unless marked otherwise.

## Flags

| Sign in the code | Meaning |
|---|---|
| Stack cleaned with `add sp, 2/4` after calls, never `pop cx` | `-G` (optimise for speed). PickEggs and all Ducks modules |
| `jmp` to the next instruction, dead jumps | no `-O` |
| `mov ah, 0` after loading a char | `unsigned char`; PickEggs uses `-K`, which makes plain `char` unsigned. Spelling out `unsigned char` might give the same code (not tested) |
| `mov al, 0` after `outp()` | compiled as C; C++ leaves nothing |
| Calls to `@$bnew$qui`, `@$bdele$qnv` | C++. PickEggs and the Ducks main file |

## Shapes

- `delete` of a pointer copied to its own stack slot at every place: a call of an **inline
  function** (`inline void free_string(char *s) { delete s; }`). `{ char *s = p; delete s; }`
  does not work, because blocks share their slots. `delete` and `delete[]` give the same
  code for `char *`.
- `ptr == 0 ? 1 : 0` as `mov ax,1 / xor ax,ax`: a comparison used as a value.
- `!strcmp(...)` as a value: `neg ax / sbb ax,ax / inc ax`.
- `if (a) { ... } else error();` and early-exit forms put the blocks in different order;
  the error block at the end means it was the `else`.
- Local arrays with an initialiser (`char s[60] = ""`) are copied from DGROUP with
  `F_SCOPY@`; a one-byte array is copied through `al`.
- Local pointer tables to other locals are built in DGROUP first, then copied to the stack.
- `buffer = memory = malloc(n);` stores `dx:ax` twice; two statements reload it first.
- `table[current = n]` keeps the index in `ax`, without a register variable.
- Pointer to a two-dimensional array (`int (*b)[256]`): one shift by 9. `&b[i * 256]` gives two
  shifts (8, then 1).
- `length -= (int)x` with a `long x` gives `sub si, [x]`; without the cast it goes through `ax`.
- A leaf function can keep a local variable in `dx`.
- `if (..) { .. return 0; } else ..` leaves an unreachable `jmp` after the `return`.
- Inline `asm { }` works in TCC without TASM; labels stand outside the block. `si`/`di` are
  saved automatically when the block uses them.

## Data

- Order in DGROUP: initialised variables in definition order (static locals included), then
  literals in source order. Literals are not merged, so an address between two known
  literals shows where in the source an unused variable was defined.

- Uninitialised globals of a C module lie in `_BSS` in **reverse order of first declaration**.
  An `extern` in a header counts as a declaration, so header order matters.
- `check.py` requires one start address per module and segment, so swapped variables show up.

## Linking

`TLINK 7.00`, no options: `C0L+PICKEGGS,PICKEGGS,PICKEGGS,CL`. Gives the shipped file exactly,
header stamp and relocation order included.
