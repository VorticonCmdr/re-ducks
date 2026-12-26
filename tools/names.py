#!/usr/bin/env python3
"""Give the names in src/ducks.cpp to the addresses in names/ducks.txt.

Functions stand in the source in the order of their addresses, so the n-th function of
the source is the n-th of the original's main file. Variables get their address from the
compiled OBJ: _DATA of the main file starts at DGROUP:0094. check.py then tests all of it.
"""
import os, re, sys
import image, omf
from build import B
P = os.path.join(image.ROOT, "names", "ducks.txt")
src = re.sub(r"/\*.*?\*/", "", open(os.path.join(image.ROOT, "src", "ducks.cpp"), encoding="cp437").read(), flags=re.S)
fs = [a or b for a, b in re.findall(r"^(?!inline)(?:STUB\((\w+)\)|[A-Za-z][\w \*&]*?\b(\w+)\([^;{}]*?\)\s*\n\{)", src, re.M)]
im = image.load("ducks"); lines = open(P).read().splitlines()
adr = [int(l.split("|")[0], 16) for l in open(os.path.join(image.BUILD, "funcs_ducks.txt"))]
adr = sorted(a for a in adr if im.frame_of(a) == 0x4CA)
if len(adr) != len(fs): sys.exit("%d functions in the source, %d in the original" % (len(fs), len(adr)))
new = ["F|%05x|%s" % x for x in zip(adr, fs)]
keep = [l for l in lines if not (l.startswith("F|") and int(l.split("|")[1], 16) in set(adr))]
p = os.path.join(B, "DUCKS.OBJ")
if os.path.exists(p) and "-f" not in sys.argv:
    o = omf.Obj(open(p, "rb").read()); k = next(i for i, s in enumerate(o.segs) if s["name"] == "_DATA")
    d = ["D|%04x|%s" % (0x94 + off, n[1:]) for n, s, off in sorted(o.pubs, key=lambda q: q[2]) if s == k]
    keep = [l for l in keep if not (l.startswith("D|") and 0x94 <= int(l.split("|")[1], 16) < 0x2900)] + d
open(P, "w").write("\n".join(keep[:1] + new + keep[1:]) + "\n")
