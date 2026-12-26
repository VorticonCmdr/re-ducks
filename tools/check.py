#!/usr/bin/env python3
"""Compare compiled modules with the original programs, byte for byte.

    check.py [-v] [-d FUNCTION] [MODULE...]

A function's place comes from names/<program>.txt. It must have exactly the length of
the original. What the linker fills in is checked, not ignored:
  * a call must go to the function that the source names
  * jump tables must point to the same places in the function
  * a name of a variable must stand for one address in the whole program, and for the
    one in the names file if it is there
  * segment words must be relocations in the original too
The contents of the module's data (variables, texts, constants) are compared at the
place that the code uses, and the pointers in them. _BSS has no contents: the startup
code clears it, and what the unpacked image holds there is left over from the packer.
Stubs (`STUB(name)` in the source) are counted as open. -d shows a function's
differences side by side.
"""
import os, re, struct, sys
import image, map as M, omf
from build import B
# module -> (program, code frame)
MODULES = {"pickeggs": ("pickeggs", 0x42E), "ducks": ("ducks", 0x4CA), "sound": ("ducks", 0x1462),
           "sb": ("ducks", 0x149E), "xms": ("ducks", 0x159A), "blaster": ("ducks", 0x15A4)}
EMPTY = b"\x55\x8b\xec\x5d\xcb"


class Program:
    def __init__(self, name):
        self.im = image.load(name); self.F, self.G, self.R = M.names(name)
        self.at = {}
        for a, n in self.F.items(): self.at[n] = a
        for l in open(os.path.join(image.BUILD, "rtl_%s.txt" % name)):
            a, n = l.split("|")[:2]; self.at.setdefault(plain(n) if n.startswith("_") else n, int(a, 16)); self.at.setdefault("~" + n, int(a, 16))
        self.end = {}
        for l in open(os.path.join(image.BUILD, "funcs_%s.txt" % name)):
            q = l.split("|"); self.end[int(q[0], 16)] = int(q[1], 16)
        self.data = {n: o for o, n in self.G.items()}; self.seen = {}


def plain(n):
    """the name in the source of a public name: _name, or C++ @name$q..."""
    m = re.match(r"@(\w+)\$q", n)
    return m[1] if m else n[1:] if n.startswith("_") else n


def sym(pr, n):
    """address of a function by its public name"""
    if "~" + n in pr.at: return pr.at["~" + n]
    return pr.at.get(plain(n))


def compare(pr, o, si, name, a, b, x, frame, private):
    """differences of OBJ bytes a..b with the original at x: [(offset, text)]"""
    s = o.segs[si]; d = s["data"]; im = pr.im; g = im.data; err = []; i = a; y = x
    refs = {r["at"]: r for r in o.refs if r["seg"] == si}
    pubs = {off: n for n, k, off in o.pubs if k == si}
    word = lambda p: struct.unpack_from("<H", d, p)[0]
    end = pr.end[x]
    while i < b and y < end:
        if d[i] == 0x9A and i + 1 in refs:                          # far call
            r = refs[i + 1]; tgt = r["target"] if r["kind"] == 2 else pubs.get(word(i + 1) + r["disp"], "?")
            if g[y] == 0x9A: got = im.w(y + 3) * 16 + im.w(y + 1)
            elif g[y:y + 3] == b"\x90\x0e\xe8": got = frame * 16 + ((y + 5 - frame * 16 + im.w(y + 3)) & 0xFFFF)
            else: return err + [(i - a, "call %s here, original %s" % (tgt, g[y:y + 5].hex(" ")))]
            want = sym(pr, tgt)
            if want is not None and want >= 0x4CA0 and g[y] == 0x9A and im.frame_of(want) and im.w(y + 3) != im.frame_of(want):
                err.append((i - a, "call of %s in segment %04x, original %04x" % (tgt, im.frame_of(want), im.w(y + 3))))
            if want != got: err.append((i - a, "calls %s, original calls %s" % (tgt, pr.F.get(got) or pr.R.get(got) or hex(got))))
            i += 5; y += 5; continue
        if d[i:i + 2] == b"\x0e\xe8":                                # call to a function above
            t = (i + 4 + word(i + 2)) & 0xFFFF; tgt = pubs.get(t, "?")
            if g[y:y + 2] != b"\x0e\xe8": return err + [(i - a, "near call %s here, original %s" % (tgt, g[y:y + 5].hex(" ")))]
            got = frame * 16 + ((y + 4 - frame * 16 + im.w(y + 2)) & 0xFFFF)
            if sym(pr, tgt) != got: err.append((i - a, "calls %s, original calls %s" % (tgt, pr.F.get(got) or hex(got))))
            i += 4; y += 4; continue
        if i in s["fpfix"]:
            k = s["fpfix"][i]
            want = b"\xcd\x3d" if k == "FIWRQQ" else bytes([0xCD, 0x34 + d[i + 1] - 0xD8]) if k == "FIDRQQ" else b"\xcd\x3c"
            if g[y:y + 2] != want: return err + [(i - a, "8087 op %s, original %s" % (want.hex(" "), g[y:y + 2].hex(" ")))]
            n = 2 if want != b"\xcd\x3c" else 3; i += n; y += n; continue
        if i in refs:
            r = refs[i]; loc = r["loc"]
            if loc in (2, 3):                                       # segment word, or far pointer
                q = y + (2 if loc == 3 else 0)
                if q not in im.rel: return err + [(i - a, "segment word here, original has none: %s" % g[y:y + 4].hex(" "))]
            if loc == 2:
                t = r["target"]
                pr.seen.setdefault(("seg", t if r["kind"] == 2 else o.segs[t]["name"] if r["kind"] == 0 else "DGROUP", private), {}).setdefault(im.w(y), []).append("%s+%x" % (name, i - a))
            else:
                v = (word(i) + r["disp"]) & 0xFFFF; got = im.w(y)
                if r["kind"] == 2: key, base = (r["target"], ""), (got - v) & 0xFFFF
                elif r["kind"] == 0:
                    sn = o.segs[r["target"]]["name"]
                    if r["target"] == si:                           # jump table, or a function's address
                        if v in pubs and sym(pr, pubs[v]) is not None: base = sym(pr, pubs[v]) - frame * 16; v = 0; key = None; good = got == base & 0xFFFF
                        else: key = None; good = got - (x - frame * 16) == v - a
                        if not good: err.append((i - a, "code address %04x, original %04x" % (v - a, got - (x - frame * 16))))
                    else: key, base = (sn, private), (got - v) & 0xFFFF
                else: key, base = ("group", private), (got - v) & 0xFFFF
                if key: pr.seen.setdefault(key, {}).setdefault(base, []).append("%s+%x" % (name, i - a))
            n = {0: 1, 1: 2, 2: 2, 3: 4, 5: 2}[loc]; i += n; y += n; continue
        if d[i] != g[y]:
            err.append((i - a, "%s, original %s" % (bytes(d[i:i + 6]).hex(" "), g[y:y + 6].hex(" "))))
            if len(err) > 40: break
        i += 1; y += 1
    if b - a != end - x and not (end - x > b - a and not any(g[x + b - a:end]) and end in (0x57F0, 0x15BF0)):
        err.append((min(b - a, end - x), "length %d, original %d" % (b - a, end - x)))
    return err


def compare_data(pr, m, o, frame):
    """the module's data segments against the original: [text], bytes compared"""
    im = pr.im; g = im.data; out = []; count = 0; bases = {}
    for (n, priv), b in ((k, v) for k, v in pr.seen.items() if len(k) == 2 and k[1] == m):
        if len(b) == 1: bases[n] = im.dgbase + next(iter(b))
    for (_, n, priv), b in ((k, v) for k, v in pr.seen.items() if len(k) == 3 and k[2] == m):
        if len(b) == 1 and n not in ("DGROUP", "_DATA", "_BSS") and not n.endswith("_TEXT"):      # far variables
            bases[n] = next(iter(b)) * 16 + (bases[n] - im.dgbase if n in bases else 0)
    pubs = {off: n for n, k, off in o.pubs if o.segs[k]["name"].endswith("_TEXT")}
    for si, s in enumerate(o.segs):
        if s["name"].endswith(("_TEXT", "_BSS")) or not s["length"]: continue   # _BSS has no contents in the EXE
        if s["name"] not in bases: out.append("%s (%d bytes): place unknown, not compared" % (s["name"], s["length"])); continue
        base = bases[s["name"]]; d = bytes(s["data"]).ljust(s["length"], b"\0"); skip = set(); mine = set()
        for r in (r for r in o.refs if r["seg"] == si):
            at = r["at"]; v = (struct.unpack_from("<H", d, at)[0] + r["disp"]) & 0xFFFF if r["loc"] in (1, 3, 5) else 0
            n = {0: 1, 1: 2, 2: 2, 3: 4, 5: 2}[r["loc"]]; skip.update(range(at, at + n)); q = base + at
            if r["loc"] in (2, 3): mine.add(q + n - 2)
            tn = o.segs[r["target"]]["name"] if r["kind"] == 0 else None
            if tn and tn.endswith("_TEXT"): want = (sym(pr, pubs[v]) - frame * 16) & 0xFFFF if v in pubs and sym(pr, pubs[v]) else None; ws = frame
            elif tn in bases and bases[tn] >= im.dgbase: want = (bases[tn] - im.dgbase + v) & 0xFFFF; ws = im.dgbase // 16
            elif tn in bases: want = v; ws = bases[tn] // 16
            else: want = ws = None
            if want is None: out.append("%s+%x: pointer to %s not checked" % (s["name"], at, r["target"])); continue
            if r["loc"] in (1, 3, 5) and im.w(q) != want: out.append("%s+%x (%04x): pointer %04x, original %04x" % (s["name"], at, q - im.dgbase & 0xFFFF, want, im.w(q)))
            if r["loc"] in (2, 3) and im.w(q + n - 2) != ws: out.append("%s+%x: segment %04x, original %04x" % (s["name"], at, ws, im.w(q + n - 2)))
        rel = {q for q in im.rel if base - 1 <= q < base + len(d)}
        if rel != mine: out.append("%s: relocations differ at %s" % (s["name"], [hex(q - base) for q in sorted(rel ^ mine)][:8]))
        k = 0
        while k < len(d):
            if k not in skip and d[k] != (g[base + k] if base + k < len(g) else 0):
                out.append("%s+%x (%04x): %r, original %r" % (s["name"], k, (base + k - im.dgbase) & 0xFFFF, d[k:k + 24], bytes(g[base + k:base + k + 24]))); k += 24; continue
            k += 1
        count += len(d)
    return out, count


def listing(o, si, a, b):
    from capstone import Cs, CS_ARCH_X86, CS_MODE_16
    s = o.segs[si]; d = bytes(s["data"]); out = []; p = a; refs = {r["at"]: r for r in o.refs if r["seg"] == si}
    md = Cs(CS_ARCH_X86, CS_MODE_16)
    pubs = {off: n for n, k, off in o.pubs if k == si}
    while p < b:
        q = 1 if p in s["fpfix"] and s["fpfix"][p] == "FIDRQQ" else 0
        x = next(md.disasm(d[p + q:p + 15], p + q - a), None)
        if x is None: out.append((p - a, "db %02x" % d[p])); p += 1; continue
        t = "%s %s" % (x.mnemonic, x.op_str)
        rs = [str(refs[k]["target"]) for k in range(p, p + q + x.size) if k in refs]
        if d[p] == 0xE8: t = "call " + pubs.get((p + 3 + struct.unpack_from("<H", d, p + 1)[0]) & 0xFFFF, "?")
        elif d[p] == 0x9A and rs: t = "call " + rs[0]; rs = []
        out.append((p - a, t + ("   {%s}" % " ".join(rs) if rs else ""))); p += q + x.size
    return out


def diff(pr, o, si, name, a, b, x):
    import difflib
    im = pr.im; ins, *_ = M.walk(im, x, pr.end[x]); mine = listing(o, si, a, b); orig = []
    for p in sorted(ins):
        i = ins[p]; k, t = M.target(im, i)
        s = "call " + str(pr.F.get(t) or pr.R.get(t) or hex(t)) if k == "call" else "%s %s" % (i.m, "0x%x" % (t - x) if k else i.op)
        orig.append((p - x, s))
    norm = lambda s: re.sub(r"\s*\{.*", "", re.sub(r"\[0x[0-9a-f]+\]", "[M]", re.sub(r"^(j\w+|loop) .*", r"\1", s.replace("call _", "call "))))
    A = [norm(t) for _, t in mine]; Bn = [norm(t) for _, t in orig]
    for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, A, Bn, False).get_opcodes():
        if tag == "equal":
            if i2 - i1 > 6: print("      ... %d equal" % (i2 - i1)); continue
            for k in range(i2 - i1): print("      %04x %-46s %04x %s" % (*mine[i1 + k], *orig[j1 + k]))
        else:
            for k in range(max(i2 - i1, j2 - j1)):
                l = "%04x %-46s" % mine[i1 + k] if i1 + k < i2 else " " * 51
                r = "%04x %s" % orig[j1 + k] if j1 + k < j2 else ""
                print("  >>  %s %s" % (l, r))


def check(mods, verbose=False, show=None):
    progs = {}; good = {}; bad = 0; stubs = 0; total = {}; objs = {}
    for m in mods:
        p, frame = MODULES[m]; pr = progs.setdefault(p, Program(p) if p not in progs else progs[p])
        path = os.path.join(B, m.upper() + ".OBJ")
        if not os.path.exists(path): print("NO OBJ", m); bad += 1; continue
        o = omf.Obj(open(path, "rb").read())
        objs[m] = (pr, o, frame)
        si = next(k for k, s in enumerate(o.segs) if s["name"].endswith("_TEXT"))
        ps = sorted((off, n) for n, k, off in o.pubs if k == si); last = -1
        L = o.segs[si]["length"]
        for k, (a, n) in enumerate(ps):
            b = ps[k + 1][0] if k + 1 < len(ps) else L; x = sym(pr, n); c = plain(n)
            if x is None or x not in pr.end: print("BAD %-10s %-28s no such function in names/%s.txt" % (m, c, p)); bad += 1; continue
            if x <= last: print("BAD %-10s %-28s out of order" % (m, c)); bad += 1
            last = x
            if bytes(o.segs[si]["data"][a:b]) == EMPTY and pr.end[x] - x != 5: stubs += 1; continue
            e = compare(pr, o, si, c, a, b, x, frame, m)
            if show == c: diff(pr, o, si, c, a, b, x)
            if show == c: print("\n".join("   #  +%x: %s" % q for q in e[:12]))
            if e: bad += 1; print("BAD %-10s %-28s %d places, first at +%x: %s" % (m, c, len(e), *e[0]))
            else:
                good[(p, x)] = pr.end[x] - x
                if verbose: print("ok  %-10s %-28s %05x %5d" % (m, c, x, pr.end[x] - x))
        want = [x for x in pr.end if pr.im.frame_of(x) == frame]
        if len(want) != len(ps): print("BAD %-10s defines %d functions, original has %d" % (m, len(ps), len(want))); bad += 1
        total[m] = (len(want), sum(pr.end[x] - x for x in want))
    places = names = 0
    for pn, pr in progs.items():
        used = {}
        for (n, priv), bases in ((k, v) for k, v in pr.seen.items() if len(k) == 2):
            if priv:                     # a module's own data: every use must agree on where it starts
                if len(bases) > 1: places += 1; print("ADR %s: %s of %s starts at %s" % (pn, n, priv, {"%04x" % b: u[:4] for b, u in bases.items()}))
                elif verbose: print("%s of %s starts at %04x" % (n, priv, next(iter(bases))))
                continue
            names += 1
            if len(bases) > 1: places += 1; print("ADR %s: %s stands for %s" % (pn, n, {"%04x" % b: u[:4] for b, u in bases.items()})); continue
            base = next(iter(bases)); c = plain(n)
            if c in pr.data and pr.data[c] != base: places += 1; print("ADR %s: %s is at %04x, original uses %04x (%s)" % (pn, c, pr.data[c], base, bases[base][:3]))
            fa = sym(pr, n)
            if c not in pr.data and fa is None and verbose: print("new %s: D|%04x|%s" % (pn, base, c))
            used.setdefault(base, set()).add(c)
        for b, ns in used.items():
            if len(ns) > 1: places += 1; print("ADR %s: address %04x has names %s" % (pn, b, sorted(ns)))
    db = 0; bd = 0
    for m, (pr, o, frame) in objs.items():
        e, n = compare_data(pr, m, o, frame); db += n; bd += len(e)
        for t in e: print("DAT %s: %s" % (m, t))
    tf = sum(v[0] for v in total.values()); tb = sum(v[1] for v in total.values())
    print("%d of %d functions byte-exact, %d of %d bytes; %d bad, %d stubs; %d external names, %d address faults; data: %d bytes, %d faults" %
          (len(good), tf, sum(good.values()), tb, bad, stubs, names, places, db, bd))
    return not bad and not places and not bd


if __name__ == "__main__":
    a = sys.argv[1:]; show = None
    if "-d" in a: k = a.index("-d"); show = a[k + 1]; del a[k:k + 2]
    v = "-v" in a; a = [x for x in a if x != "-v"]
    sys.exit(0 if check(a or [m for m in MODULES if any(os.path.exists(os.path.join(image.ROOT, "src", m + x)) for x in (".c", ".cpp"))], v, show) else 1)
