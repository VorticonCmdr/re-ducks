#!/usr/bin/env python3
"""Unpack game/Ducks.exe, which is compressed with DIET.

    .venv/bin/python tools/unpack.py

Runs the DIET stub in an emulator at two load addresses, up to the first instruction of
the program. The words that differ between the two are the relocations.
Writes build/ducks.bin (image, segments from 0), build/ducks.rel (relocation offsets)
and build/DUCKSU.EXE (a runnable unpacked EXE). The relocation table and the header
of that EXE are ours: DIET does not keep the original ones.
"""
import os, struct
from unicorn import Uc, UC_ARCH_X86, UC_MODE_16, UC_HOOK_INTR, UC_HOOK_CODE
from unicorn.x86_const import *

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ENTRY = bytes.fromhex("2e891660 02b430cd21".replace(" ", ""))   # Borland's startup, after mov dx


def run(d, base):
    h = struct.unpack("<14H", d[:28])
    u = Uc(UC_ARCH_X86, UC_MODE_16)
    u.mem_map(0, 0x110000)
    psp = base - 0x10
    u.mem_write(base * 16, d[h[4] * 16:])
    u.mem_write(psp * 16, b"\xcd\x20\x00\xa0")
    assert h[3] == 0, "packed file has relocations"
    for r, v in ((UC_X86_REG_CS, base + h[11]), (UC_X86_REG_SS, base + h[7]), (UC_X86_REG_DS, psp),
                 (UC_X86_REG_ES, psp), (UC_X86_REG_SP, h[8]), (UC_X86_REG_IP, h[10])):
        u.reg_write(r, v)
    state = {}

    def start(u, at, size, _):          # the stub itself starts at the same address
        if bytes(u.mem_read(base * 16 + 3, len(ENTRY))) != ENTRY: return
        state["entry"] = (u.reg_read(UC_X86_REG_CS) - base, u.reg_read(UC_X86_REG_IP))
        state["ss"] = u.reg_read(UC_X86_REG_SS) - base
        state["sp"] = u.reg_read(UC_X86_REG_SP)
        u.emu_stop()
    u.hook_add(UC_HOOK_CODE, start, begin=base * 16, end=base * 16)
    u.emu_start((base + h[11]) * 16 + h[10], 0x10FFFF, timeout=60 * 10**6)
    assert state["entry"] == (0, 0), state
    return bytes(u.mem_read(base * 16, 0x20000)), state


def main():
    d = open(os.path.join(ROOT, "game", "Ducks.exe"), "rb").read()
    a, st = run(d, 0x1010)
    b, st2 = run(d, 0x1110)
    assert st == st2
    print("entry %04x:%04x, stack %04x:%04x" % (*st["entry"], st["ss"], st["sp"]))
    assert a[3:12] == ENTRY
    # the original stack segment follows the image; the packer's leftovers lie behind it
    rel, i = [], 0
    while i < len(a):
        if a[i] == b[i]:
            i += 1; continue
        u, v = (struct.unpack_from("<H", x, i - 1)[0] for x in (a, b))
        assert (v - u) & 0xFFFF == 0x100, hex(i)
        rel.append(i - 1); i += 1
    img = bytearray(a)
    bad = [r for r in rel if struct.unpack_from("<H", a, r)[0] < 0x1010]
    print("words that hold the PSP segment (left by the stub, not part of the image):", [hex(r) for r in bad])
    end = min(bad) if bad else len(a)
    rel = [r for r in rel if r < end]
    for r in rel:
        struct.pack_into("<H", img, r, struct.unpack_from("<H", a, r)[0] - 0x1010)
    dg = struct.unpack_from("<H", img, 1)[0]
    print("DGROUP %04x; %d relocations; tail before the leftovers: %s" % (dg, len(rel), img[end - 32:end + 8].hex(" ")))
    # the startup clears _BSS: mov di, end of data / mov cx, end of _BSS / sub cx, di
    k = next(k for k in range(0x200) if img[k] == 0xBF and img[k + 3] == 0xB9 and img[k + 6:k + 8] == b"\x2b\xcf")
    end = dg * 16 + struct.unpack_from("<H", img, k + 1)[0]; rel = [r for r in rel if r < end]
    print("image ends at %x, where the startup begins to clear; %d relocations" % (end, len(rel)))
    return img, rel, st, dg, end


def write(img, rel, st, end):
    out = os.path.join(ROOT, "build"); os.makedirs(out, exist_ok=True)
    img = bytes(img[:end])
    open(os.path.join(out, "ducks.bin"), "wb").write(img)
    open(os.path.join(out, "ducks.rel"), "w").write("".join("%05x\n" % r for r in rel))
    hdr = (0x1C + 4 * len(rel) + 15) // 16
    size = hdr * 16 + len(img)
    need = st["ss"] * 16 + st["sp"] + 2
    minalloc = max(0, (need - len(img) + 15) // 16)
    h = struct.pack("<14H", 0x5A4D, size % 512, (size + 511) // 512, len(rel), hdr, minalloc, 0xFFFF,
                    st["ss"], st["sp"], 0, 0, 0, 0x1C, 0)
    t = b"".join(struct.pack("<HH", r & 15, r >> 4) for r in rel)
    open(os.path.join(out, "DUCKSU.EXE"), "wb").write((h + t).ljust(hdr * 16, b"\0") + img)
    print("image %x bytes, EXE %d bytes" % (len(img), size))


if __name__ == "__main__":
    img, rel, st, dg, end = main()
    write(img, rel, st, end)
