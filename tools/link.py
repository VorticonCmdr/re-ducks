#!/usr/bin/env python3
"""Link a program from the OBJs in toolchain/B and compare it with the shipped EXE.

    link.py pickeggs|ducks [LINKER OPTIONS]      e.g. link.py pickeggs /c

Ducks is compared with the unpacked image first, then packed with DIET 1.45f and
compared with the shipped file (toolchain/B/PACKED.EXE).

Compares the whole file: size, header, relocation table (order too) and image.
The new file is toolchain/B/NAME.EXE. Compile first (build.py).
"""
import os, shutil, struct, sys
import build, image
# objects, libraries, file to compare with. The header of DUCKSU.EXE is ours (unpack.py):
# only its image, set of relocations and stack come from the shipped file.
PROGRAMS = {"pickeggs": (["PICKEGGS"], "T:\\TC3\\LIB\\CL", os.path.join(image.ROOT, "game", "PickEggs.exe")),
            "ducks": (["DUCKS", "SOUND", "SB", "XMS", "BLASTER"], "T:\\TC3\\LIB\\EMU+T:\\TC3\\LIB\\MATHL+T:\\TC3\\LIB\\CL",
                      os.path.join(image.BUILD, "DUCKSU.EXE"))}


def parts(d):
    h = struct.unpack_from("<14H", d); at = h[12]
    rel = [struct.unpack_from("<2H", d, at + 4 * i) for i in range(h[3])]
    return h, rel, d[h[4] * 16:]


def pack(exe):
    """compress a copy with DIET, compare with the shipped Ducks.exe"""
    out = os.path.join(build.B, "PACKED.EXE"); shutil.copy(exe, out)
    build.run([r"T:\DIET\DIET.EXE PACKED.EXE > DIET.LOG"], 60)
    a, b = open(out, "rb").read(), open(os.path.join(image.ROOT, "game", "Ducks.exe"), "rb").read()
    print("IDENTICAL after DIET: Ducks.exe, %d bytes" % len(a) if a == b else "packed file DIFFERS: %d bytes, shipped %d" % (len(a), len(b)))
    return 0 if a == b else 1


def link(name, opts=""):
    """returns the path of the new EXE"""
    objs, libs, shipped = PROGRAMS[name]
    N = name.upper(); exe = os.path.join(build.B, N + ".EXE"); log = os.path.join(build.B, "LINK.LOG")
    for f in (exe, os.path.join(build.B, N + ".MAP")):
        if os.path.exists(f): os.remove(f)
    build.run([r"T:\TLINK7\TLINK.EXE %s T:\TC3\LIB\C0L+%s,%s,%s,%s > LINK.LOG" % (opts, "+".join(objs), N, N, libs)])
    print(open(log, encoding="cp437").read().strip())
    if not os.path.exists(exe): sys.exit("NO EXE")
    return exe


def main():
    name = sys.argv[1]; shipped = PROGRAMS[name][2]; exe = link(name, " ".join(sys.argv[2:]))
    a, b = open(exe, "rb").read(), open(shipped, "rb").read()
    if a == b: print("IDENTICAL: %s, %d bytes" % (os.path.basename(shipped), len(a))); return 0
    (ha, ra, ia), (hb, rb, ib) = parts(a), parts(b)
    print("size %d, shipped %d" % (len(a), len(b)))
    print("header  ", " ".join("%x" % x for x in ha)); print("shipped ", " ".join("%x" % x for x in hb))
    print("stamp   ", a[28:62].hex(" ")); print("shipped ", b[28:62].hex(" "))
    print("relocations: %s" % ("equal" if ra == rb else "same set, other order" if sorted(s * 16 + o for o, s in ra) == sorted(s * 16 + o for o, s in rb) else "differ"))
    d = [i for i in range(max(len(ia), len(ib))) if ia[i:i + 1] != ib[i:i + 1]]
    print("image: %d bytes differ%s" % (len(d), "" if not d else ", first at " + " ".join("%05x" % i for i in d[:12])))
    return pack(exe) if name == "ducks" else 1


if __name__ == "__main__": sys.exit(main())
