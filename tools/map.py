#!/usr/bin/env python3
"""Find every function of the game's own code and write an annotated disassembly.

    map.py ducks|pickeggs

Writes build/funcs_<program>.txt (start, end, end of code, frame, callers) and
build/asm/<program>/<address>.asm. Names come from names/<program>.txt (F|address|name,
D|DGROUP offset|name), which is ours and may be edited.
"""
import collections, os, re, struct, sys
from capstone import Cs, CS_ARCH_X86, CS_MODE_16
import image
md = Cs(CS_ARCH_X86, CS_MODE_16)
AREAS = {"ducks": [(0x4CA0, 0x15BF0)], "pickeggs": [(0x42E7, 0x57F0)]}


class Ins:
    __slots__ = ("a", "n", "raw", "m", "op", "fp")


def decode(im, a):
    d = im.data; i = Ins(); i.a = a; i.fp = False; seg = None; p = a
    if d[a] == 0xCD and 0x34 <= d[a + 1] <= 0x3D:       # 8087 emulator calls
        k = d[a + 1]; i.fp = True
        if k == 0x3D: i.n, i.m, i.op = 2, "fwait", ""
        else:
            if k == 0x3C:       # segment override: the top bits of the ESC byte say which
                b = d[a + 2]; esc = b | 0xC0; seg = ("es:", "cs:", "ss:", "ds:")[(~b >> 6) & 3]; body = d[a + 3:a + 14]; pre = 3
            else: esc = 0xD8 + k - 0x34; body = d[a + 2:a + 13]; pre = 2
            x = next(md.disasm(bytes([esc]) + body, 0), None)
            if x is None: return None
            i.n, i.m, i.op = x.size - 1 + pre, x.mnemonic, (seg or "") + x.op_str
        i.raw = d[a:a + i.n]; return i
    x = next(md.disasm(d[a:a + 15], a), None)
    if x is None: return None
    i.n, i.raw, i.m, i.op = x.size, bytes(x.bytes), x.mnemonic, x.op_str
    return i


def target(im, i):
    """(kind, address) for a direct transfer of control"""
    d = im.data; a = i.a; b = d[a]; fr = im.frame_of(a) * 16
    if b == 0x9A or b == 0xEA:
        return ("call" if b == 0x9A else "jmp"), im.w(a + 3) * 16 + im.w(a + 1)
    if b in (0xE8, 0xE9): return ("call" if b == 0xE8 else "jmp"), fr + ((a + 3 - fr + im.w(a + 1)) & 0xFFFF)
    if b == 0xEB: return "jmp", a + 2 + struct.unpack_from("b", d, a + 1)[0]
    if 0x70 <= b <= 0x7F or 0xE0 <= b <= 0xE3: return "jcc", a + 2 + struct.unpack_from("b", d, a + 1)[0]
    return None, None


def walk(im, start, limit):
    """follow the control flow of one function: {address: instruction}, tables, calls"""
    ins = {}; tables = {}; calls = []; todo = [start]; bad = []
    fr = im.frame_of(start) * 16
    while todo:
        a = todo.pop()
        while start <= a < limit and a not in ins:
            i = decode(im, a)
            if i is None: bad.append(a); break
            ins[a] = i; k, t = target(im, i)
            if k == "call": calls.append((a, t))
            elif k == "jcc": todo.append(t)
            elif k == "jmp":
                if start <= t < limit: todo.append(t)
                else: calls.append((a, t))
                break
            if i.raw[:2] == b"\x2e\xff" and i.raw[2] in (0xA7, 0xA4, 0xA5):      # jmp cs:[bx+table]
                tb = fr + struct.unpack_from("<H", i.raw, 3)[0]
                tables[a] = tb; break
            if i.m in ("ret", "retf", "iret") or i.m.startswith("jmp") or i.raw[:2] == b"\x2e\xff": break
            a += i.n
        # jump tables: their entries lie in the function; read up to the table's natural end
        for j, tb in list(tables.items()):
            n = 0
            while tb + 2 * n < limit and n < 512:
                t = fr + im.w(tb + 2 * n)
                if not start <= t < tb or (tb + 2 * n) in ins: break
                if t not in ins: todo.append(t)
                n += 1
            tables[j] = tb
    return ins, tables, calls, bad


def functions(im):
    fs = {}
    for lo, hi in AREAS[im.name]:
        starts = set()
        # targets of calls anywhere in the area with a plausible form
        d = im.data
        for m in re.finditer(b"\x0e\xe8", d[lo:hi]):
            a = lo + m.start() + 1; fr = im.frame_of(a) * 16
            t = fr + ((a + 3 - fr + im.w(a + 1)) & 0xFFFF)
            if lo <= t < hi: starts.add(t)
        for r in im.rel:
            if im.w(r) in im.frames:
                b = im.w(r) * 16
                if r >= 2 and d[r - 3] == 0x9A: starts.add(b + im.w(r - 2))
        starts.add(lo); a = lo; seen = {}
        # contiguous: each function ends where the next begins
        while a < hi:
            ins, tb, calls, bad = walk(im, a, hi)
            end = max(x + i.n for x, i in ins.items())
            seen[a] = (ins, tb, calls, bad, end)
            b = max([end] + list(tb.values()))
            # skip table words and find the next start
            t = b
            if tb:
                last = max(tb.values()); n = 0; fr = im.frame_of(a) * 16
                while a <= fr + im.w(last + 2 * n) < end and last + 2 * n + 1 < hi: n += 1
                t = last + 2 * n
            while t < hi and t not in starts and im.data[t:t + 3] != b"\x55\x8b\xec" and im.data[t] != 0xC8 and t - b < 64 and not plausible(im, t): t += 1
            a = t
        fs.update(seen)
    return fs


def plausible(im, t):
    """start of an `interrupt` function: push ax, bx, cx, dx, es, ds, si, di, bp"""
    return im.data[t:t + 9] == b"\x50\x53\x51\x52\x06\x1e\x56\x57\x55"


def names(prog):
    f = {}; g = {}; p = os.path.join(image.ROOT, "names", prog + ".txt")
    if os.path.exists(p):
        for l in open(p):
            q = l.rstrip("\n").split("|")
            if q[0] == "F": f[int(q[1], 16)] = q[2]
            elif q[0] == "D": g[int(q[1], 16)] = q[2]
    r = {}
    for l in open(os.path.join(image.BUILD, "rtl_%s.txt" % prog)):
        q = l.split("|"); r.setdefault(int(q[0], 16), q[1])
    return f, g, r


def text(im, o):
    a = im.dgbase + o; e = im.data.find(b"\0", a)
    s = im.data[a:e] if 0 <= a < len(im.data) else b""
    return s.decode("cp437") if len(s) >= 3 and all(32 <= c < 127 or c in (9, 10, 13) for c in s) else None


def main(prog):
    im = image.load(prog); fs = functions(im); F, G, R = names(prog); order = sorted(fs)
    label = lambda t: F.get(t) or R.get(t) or ("sub_%05x" % t if t in fs else "?%05x" % t)
    callers = collections.defaultdict(set); unknown = collections.Counter()
    for a, (ins, tb, calls, bad, end) in fs.items():
        for s, t in calls:
            callers[t].add(a)
            if t not in fs and t not in R: unknown[t] += 1
    out = os.path.join(image.BUILD, "asm", prog); os.makedirs(out, exist_ok=True)
    for f in os.listdir(out): os.remove(os.path.join(out, f))
    data = collections.defaultdict(set); lst = open(os.path.join(image.BUILD, "funcs_%s.txt" % prog), "w")
    hi = AREAS[prog][0][1]; tail = []
    for k, a in enumerate(order):
        ins, tb, calls, bad, end = fs[a]; nx = order[k + 1] if k + 1 < len(order) else hi; fr = im.frame_of(a)
        targets = {target(im, i)[1] for i in ins.values() if target(im, i)[0] in ("jcc", "jmp")}
        L = ["; %s  %05x-%05x (%d bytes)  segment %04x:%04x" % (label(a), a, nx, nx - a, fr, a - fr * 16),
             "; called by: " + ", ".join(sorted(label(c) for c in callers[a]))]
        p = a
        while p < nx:
            i = ins.get(p)
            if i is None:
                q = p
                while q < nx and q not in ins: q += 1
                if p >= end or tb: L.append("%05x  table/data %s" % (p, im.data[p:q].hex(" ")))
                else:
                    L.append("%05x  UNREACHED:" % p); r = p
                    while r < q:
                        z = decode(im, r)
                        if z is None or r + z.n > q: L.append("%05x  db %s" % (r, im.data[r:q].hex(" "))); break
                        L.append("%05x    %-16s %s %s" % (r, z.raw.hex(), z.m, z.op)); r += z.n
                tail.append((p, q)); p = q; continue
            c = []; kk, t = target(im, i); op = i.op.replace("word ptr ", "w ").replace("byte ptr ", "b ")
            if kk == "call": op = label(t)
            elif kk: op = "%05x" % t
            for m in re.finditer(r"(?<![\w])(\w\w:)?\[(0x[0-9a-f]+)\]|\[(?:bx|si|di|bx \+ si|bx \+ di) \+ (0x[0-9a-f]{3,4})\]", i.op):
                if m[1] and m[1] != "ds:": continue
                o = int(m[2] or m[3], 16)
                if m[3] and "es:" in i.op: continue
                data[o].add((a, i.m, "b" if "byte" in i.op else "w")); c.append(G.get(o, ""))
            if i.raw[0] == 0x68 or i.m == "mov":        # immediate that may be a string
                m = re.search(r"(?:^|, )(0x[0-9a-f]+)$", i.op)
                if m and not any(r in im.rel for r in range(p, p + i.n)):
                    s = text(im, int(m[1], 16))
                    prev = im.data[p - 1] == 0x1E or b"\x8c\x5e" in im.data[p - 4:p + 12] or im.data[p + i.n - 1 + 1] == 0x1E
                    if s and prev: c.append(repr(s))
            if any(r in im.rel for r in range(p, p + i.n)) and kk is None: c.append("seg-reloc")
            L.append("%05x%s %-16s %-6s %s%s" % (p, ":" if p in targets else " ", i.raw.hex(), i.m, op, "   ; " + " ".join(x for x in c if x) if any(c) else ""))
            p += i.n
        open(os.path.join(out, "%05x.asm" % a), "w").write("\n".join(L) + "\n")
        pro = im.data[a:a + 3] == b"\x55\x8b\xec" or im.data[a] == 0xC8
        lst.write("%05x|%05x|%05x|%s|%s|%d|%s\n" % (a, nx, end, label(a), "frame" if pro else "noframe", len(callers[a]), "tables" if tb else ""))
    # data: every DGROUP address the game's code uses directly
    edge = {"ducks": (0x314C, 0x3DC4), "pickeggs": (0xBA8, 0xCE1)}[prog]
    with open(os.path.join(image.BUILD, "data_%s.txt" % prog), "w") as f:
        for o in sorted(data):
            u = sorted({a for a, _, _ in data[o]}); wd = "".join(sorted({x[2] for x in data[o]}))
            init = im.data[im.dgbase + o:im.dgbase + o + 8].hex(" ") if o < edge[0] else "bss"
            f.write("%04x|%s|%s|%s|%d: %s\n" % (o, G.get(o, ""), wd, init, len(u), " ".join("%05x" % x for x in u[:12])))
    ptr = [(r, im.w(r - 5) if im.data[r - 2] == 0xC7 else im.w(r - 2)) for r in sorted(im.rel) if im.w(r) in im.frames and im.data[r - 3] != 0x9A]
    print("function pointers:", [("%05x" % r, im.data[r - 8:r + 2].hex()) for r, _ in ptr])
    print("%s: %d functions, %d without frame, %d never called directly; %d bytes" %
          (prog, len(fs), sum(im.data[a:a + 3] != b"\x55\x8b\xec" and im.data[a] != 0xC8 for a in fs), sum(not callers[a] for a in fs), hi - order[0]))
    print("undecodable:", [hex(x) for v in fs.values() for x in v[3]]); print("unknown call targets:", {hex(k): v for k, v in unknown.items()})
    print("bytes outside the control flow:", sum(q - p for p, q in tail), "in", len(tail), "pieces", [("%05x" % p, q - p) for p, q in tail if q - p > 40])
    print("DGROUP addresses used:", len(data))
    return im, fs, data


if __name__ == "__main__":
    main(sys.argv[1])
