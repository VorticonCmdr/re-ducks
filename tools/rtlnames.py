#!/usr/bin/env python3
"""Find Turbo C++ 3.0's library functions in an image: build/rtl_<program>.txt

    rtlnames.py ducks|pickeggs

One line per public name: address|name|module|end of the module's code.
Relocated bytes are masked; a far call may have become `nop; push cs; call`.
"""
import os, re, struct, sys
import image, omf
LIB = os.path.join(image.ROOT, "toolchain", "TC3", "LIB")
LIBS = ("CL.LIB", "EMU.LIB", "MATHL.LIB", "GRAPHICS.LIB", "OVERLAY.LIB", "FP87.LIB")


# modules with the same code: the library's modules lie in alphabetical order, and the
# far (F...) versions, used by the memory model independent code, come last
ORDER = dict(DOSVECT=0, GETVECT=1, MEMCPY=0, FMEMCPY=1, MEMSET=0, FMEMSET=1, STRCMP=0, FSTRCMP=1,
             STRCPY=0, FSTRCPY=1, STRLEN=0, FSTRLEN=1)
NEARLY = ("SETARGV", "SETENVP", "SPLITPTH")


def members(d):
    page = struct.unpack_from("<H", d, 1)[0] + 3; end = struct.unpack_from("<I", d, 3)[0]; p = page
    while p < end and d[p] in (0x80, 0x82):
        q = p
        while True:
            t = d[q]; q += 3 + struct.unpack_from("<H", d, q + 1)[0]
            if t in (0x8A, 0x8B): break
        yield d[p + 4:p + 4 + d[p + 3]].decode("latin1"), d[p:q]
        p = (q + page - 1) // page * page


def pattern(s):
    out = []; i = 0; d = s["data"]
    while i < len(d):
        k = s["fpfix"].get(i)
        if k: n = 2 if k in ("FIDRQQ", "FIWRQQ") else 3; out.append(b"." * n); i += n
        elif d[i] == 0x9A and i + 1 in s["fixups"]: out.append(b"(?:\x9a....|\x90\x0e\xe8..)"); i += 5
        else: out.append(b"." if i in s["fixups"] else re.escape(bytes([d[i]]))); i += 1
    return b"".join(out)


def scan(im):
    res = {}; mods = [("C0L", open(os.path.join(LIB, "C0L.OBJ"), "rb").read())]
    for l in LIBS: mods += [(n, d) for n, d in members(open(os.path.join(LIB, l), "rb").read())]
    ambiguous = []
    for name, d in mods:
        if name == "FTOUPPER": continue         # same code as TOUPPER; the place, between TELL and UNLINK, tells
        try: o = omf.Obj(d)
        except Exception as e: print("cannot read", name, repr(e), file=sys.stderr); continue
        for si, s in enumerate(o.segs):
            pubs = [(n, off) for n, i, off in o.pubs if i == si]
            if "DATA" in s["name"] or "BSS" in s["name"] or not s["length"]: continue
            fixed = s["length"] - len(s["fixups"])
            if fixed < 5: continue
            hit = [m.start() for m in re.finditer(b"(?=" + pattern(s) + b")", im.data[:im.dgbase], re.S)]
            if len(hit) == 1:
                for n, off in pubs or [("%s_%s" % (name, s["name"]), 0)]:
                    res.setdefault((hit[0] + off, n), (name, hit[0], hit[0] + s["length"]))
            elif hit and name in ORDER and len(hit) > ORDER[name]:
                h = hit[ORDER[name]]
                for n, off in pubs: res.setdefault((h + off, n), (name, h, h + s["length"]))
            elif not hit and name in NEARLY:
                # jumps to C0L or calls inside the module that the linker has filled in
                d = s["data"]; ks = [k for k in range(len(d)) if k not in s["fixups"]]
                for a in range(im.dgbase - len(d)):
                    if im.data[a] == d[0] and im.data[a + 1] == d[1] and \
                            sum(im.data[a + k] == d[k] for k in ks) >= len(ks) * 0.96:
                        for n, off in pubs or [(name.lower(), 0)]: res[(a + off, n)] = (name, a, a + len(d))
            elif hit: ambiguous.append((name, [hex(h) for h in hit][:6], [n for n, _ in pubs][:3]))
    return res, ambiguous


if __name__ == "__main__":
    im = image.load(sys.argv[1]); res, amb = scan(im)
    with open(os.path.join(image.BUILD, "rtl_%s.txt" % im.name), "w") as f:
        for (a, n), (m, st, en) in sorted(res.items()): f.write("%05x|%s|%s|%05x|%05x\n" % (a, n, m, st, en))
    print(im.name, len(res), "names,", len({v[1] for v in res.values()}), "module pieces; ambiguous:", amb)
    cov = bytearray(im.dgbase)
    for m, st, en in res.values(): cov[st:en] = b"\1" * (en - st)
    runs = []; i = 0
    while i < len(cov):
        j = i
        while j < len(cov) and cov[j] == cov[i]: j += 1
        if not cov[i] and j - i > 1: runs.append("%05x-%05x" % (i, j))
        i = j
    print("not covered:", " ".join(runs))
