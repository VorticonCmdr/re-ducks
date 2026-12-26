# Ducks toolchain

Turbo C++ 3.0 for DOS, plus TLINK 7.00. This is the closest match found for the
tools that built `game/Ducks.exe` and `game/PickEggs.exe`.

| Folder | Contents | Source |
|---|---|---|
| `TC3/` | Complete Turbo C++ 3.0 (`TCC`, `TC` IDE, `TLINK` 5.0, headers, libraries, BGI, docs, examples) | `private/Borland Turbo C++ 3.0 (3.5)` |
| `TLINK7/` | `TLINK` 7.00 with `RTM.EXE` and `DPMI16BI.OVL` | `../scorched/toolchain/dos/BC45/BIN` |
| `DIET/` | DIET 1.45f, the packer of `Ducks.exe` | `../unp4-src/diet.exe` |
| `TEST/` | Smoke test: compile, link with both linkers, run | written for this project |

## Use

Mount this folder as drive **T:** in DOSBox. The config files (`TURBOC.CFG`,
`TLINK.CFG`) contain T: paths, so edit them if you use another letter.

    MOUNT T /Users/valentin/projects/dosgames/ducks/toolchain
    T:\SETENV.BAT
    TCC -ml -c FOO.C
    T:\TLINK7\TLINK.EXE C0L+FOO,FOO,FOO,CL

With floating point, use `EMU+MATHL+CL` as the library list.
Run `T:\TEST\TEST.BAT` to test the install; results go to `TEST\TEST.LOG`.

`emu2` is not suitable: TLINK 7.00 needs DPMI.

## Settings for the game

- Memory model: large (`-ml`), both programs.
- `Ducks.exe`: contains many 80186/286 instructions, built with `-ml -2 -G`.
- `PickEggs.exe`: `-ml -K -G` as C++, linked with TLINK 7.00. Reproduces the shipped file.
- `Ducks.exe`: linked with TLINK 7.00 (`EMU+MATHL+CL`, no options), then packed with DIET 1.45f
  (no options). Reproduces the shipped file.
- The Ducks main file is C++, the Sound Blaster module is C; the other two give the same bytes either way.
