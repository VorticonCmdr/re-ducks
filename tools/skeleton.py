#!/usr/bin/env python3
"""Write src/<module>.c with a stub for every function, and names/<program>.txt.
Refuses to overwrite: both are edited by hand from then on."""
import os, sys
import check, image, map as M
os.makedirs(os.path.join(image.ROOT, "names"), exist_ok=True)
for prog in ("ducks", "pickeggs"):
    p = os.path.join(image.ROOT, "names", prog + ".txt")
    if os.path.exists(p): print("exists:", p)
    else:
        with open(p, "w") as f:
            f.write("# F|image offset|function    D|DGROUP offset|variable\n")
            for l in open(os.path.join(image.BUILD, "funcs_%s.txt" % prog)): q = l.split("|"); f.write("F|%s|%s\n" % (q[0], q[3]))
for m, (prog, frame) in check.MODULES.items():
    p = os.path.join(image.ROOT, "src", m + ".c")
    if os.path.exists(p + "pp"): p += "pp"
    im = image.load(prog); F = M.names(prog)[0]
    if os.path.exists(p): print("exists:", p); continue
    fs = [n for a, n in sorted(F.items()) if im.frame_of(a) == frame]
    fl = "-ml" if m == "pickeggs" else "-ml -2"
    open(p, "w").write("/* TCC: %s */\n#include \"stub.h\"\n\n%s\n" % (fl, "\n".join("STUB(%s)" % n for n in fs)))
    print(m, len(fs), "stubs")
