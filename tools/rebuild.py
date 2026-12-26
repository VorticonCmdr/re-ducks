#!/usr/bin/env python3
"""Build both programs from the source in an empty folder and compare them with the game.

    rebuild.py

Needs the running DOSBox (bridge on 8386), toolchain/ and the two shipped EXEs, nothing
from earlier builds. Works in toolchain/REBUILD, which it empties first; the results are
DUCKS.EXE (before packing), PACKED.EXE (= Ducks.exe) and PICKEGGS.EXE. Exit code 0 only
if both are identical to the shipped files.
"""
import hashlib, os, shutil, sys
import build, image, link
MODULES = [m for objs, _, _ in link.PROGRAMS.values() for m in objs]


def main():
    build.use("REBUILD")
    if os.path.exists(build.B): shutil.rmtree(build.B)
    os.makedirs(build.B)
    if not build.compile([m.lower() for m in MODULES]): return 1
    new = {"PickEggs.exe": link.link("pickeggs")}
    exe = link.link("ducks"); link.pack(exe); new["Ducks.exe"] = os.path.join(build.B, "PACKED.EXE")
    bad = 0
    for name, path in sorted(new.items()):
        a, b = (open(p, "rb").read() for p in (path, os.path.join(image.ROOT, "game", name)))
        bad += a != b
        print("%-10s %-13s %6d bytes  %s" % ("IDENTICAL" if a == b else "DIFFERENT", name, len(a), hashlib.sha256(a).hexdigest()))
        if a != b: print("%24s %6d bytes  %s" % ("shipped", len(b), hashlib.sha256(b).hexdigest()))
    return bad != 0


if __name__ == "__main__": sys.exit(main())
