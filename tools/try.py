#!/usr/bin/env python3
"""Compile a piece of C++ with the flags of the main file and list the code: try.py FILE

The file is put behind the types and variables of src/ducks.cpp (everything up to its
first function), so that it can use them."""
import os, re, sys
import image, omf, build, check
src = open(os.path.join(image.ROOT, "src", "ducks.cpp"), encoding="cp437").read()
head = src[:src.index("void play_effect(")]
text = head + open(sys.argv[1]).read() if "-r" not in sys.argv else open(sys.argv[1]).read()
import glob, shutil
for h in glob.glob(os.path.join(build.SRC, "*.h")): shutil.copy(h, os.path.join(build.B, os.path.basename(h).upper()))
open(os.path.join(build.B, "TRY.CPP"), "wb").write(text.replace("\n", "\r\n").encode("cp437"))
if os.path.exists(os.path.join(build.B, "TRY.OBJ")): os.remove(os.path.join(build.B, "TRY.OBJ"))
build.run(["TCC.EXE -c -ml -2 -G -K TRY.CPP > TRY.LOG"])
log = open(os.path.join(build.B, "TRY.LOG"), encoding="cp437").read()
print("\n".join(l for l in log.splitlines() if l.startswith(("Error", "Fatal"))))
if os.path.exists(os.path.join(build.B, "TRY.OBJ")):
    o = omf.Obj(open(os.path.join(build.B, "TRY.OBJ"), "rb").read()); si = next(k for k, s in enumerate(o.segs) if s["name"].endswith("_TEXT"))
    ps = sorted((off, n) for n, k, off in o.pubs if k == si) + [(o.segs[si]["length"], "")]
    for (a, n), (b, _) in zip(ps, ps[1:]):
        print("== " + n); print("; ".join(t for _, t in check.listing(o, si, a, b)))
