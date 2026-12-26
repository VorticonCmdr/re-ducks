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

### From the main file (C++)

Tests and values:

- On a `char`, `x == 0` gives `cmp byte,0` (or `or al,al`), `!x` gives `mov al / mov ah,0 / or ax,ax`.
- As a value of an `int`, `!x` gives `neg / sbb / inc`, `x == 0` gives `mov ax,1 / jmp / xor ax,ax`.
- `if (!--x)`: `dec; jne` if signed, `dec; mov ax; or ax,ax` if unsigned.
- `i < count - 2` compiles as `count - 2 > i`. `jb/ja` or `jl/jg` shows unsigned or signed.
- `cond ? a : b` when both branches meet at one store; `if/else` stores twice.

Arithmetic:

- `x * 3` differs from `x + (x << 1)`. Row offsets are written as shifts:
  `(y << 6) + (y << 4)`. Structure sizes use `imul dx`.
- `a = a % 10` loads `ax` first, `a %= 10` and `a /= 10` load `bx` first.
- In `A + B` a complex second operand is evaluated first and pushed.
- Mixing signed and unsigned makes the compiler evaluate the value before it loads the
  pointer of the destination.
- `outpw(port, w)` and `outportb()` are inline, `outport()` is a call.

Jumps:

- A `break;` at the end of the last case gives an extra `jmp` to the next instruction.
  So does an inline function that contains an `if`.
- `if (a) x; else if (b) break;` and `case` order follow the source exactly.

Parameters:

- `push ax` without `mov ah,0`: the parameter is a `char`.
- A `const int &` parameter gets its own temporary for every constant or converted argument.
- Parameters of inline functions leave temporaries in the caller's frame. That is how to
  recognise them (`add_egg_file` in `read_ini` and `start_up`).
- A 20-byte structure passed by value goes through `F_SPUSH@`.

Local variables:

- Scalars and small arrays (8 bytes or less) first, in declaration order; then temporaries
  and scalars of inner blocks; big ones (12 bytes or more) last, in declaration order.
- Variables of an inner block are allocated with their block.
- `si` and `di` go to the first suitable `int`s; change the declaration order to swap them.

## Data

- Order in DGROUP: initialised variables in definition order (static locals included), then
  literals in source order. Literals are not merged, so an address between two known
  literals shows where in the source an unused variable was defined.

- Uninitialised globals of a C module lie in `_BSS` in **reverse order of first declaration**.
  An `extern` in a header counts as a declaration, so header order matters.
- `check.py` requires one start address per module and segment, so swapped variables show up.

- Matching code does not prove constants: a wrong `double` or a wrong table passes until the
  data is compared. `check.py` does that too (it found two such mistakes in the main file).
- The initialiser of a local array takes its place among the globals, in source order.
- `char far` variables lie in a segment of their own (`text`, `text2` in 1894).

## Mistakes of the original, kept

- `egg_files` is never allocated. `read_ini` and `start_up` write the names of up to five
  data files through a null pointer, over the first interrupt vectors at 0000:0000.

## Linking

`TLINK 7.00`, no options: `C0L+PICKEGGS,PICKEGGS,PICKEGGS,CL`. Gives the shipped file exactly,
header stamp and relocation order included.

Ducks: `C0L+DUCKS+SOUND+SB+XMS+BLASTER`, libraries `EMU+MATHL+CL`, also without options.

- The segment word of a far call shows the module border: the same address through another
  segment means another source file. That is how `blaster.c` was found.
