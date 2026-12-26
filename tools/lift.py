#!/usr/bin/env python3
"""Draft C from the disassembly of code made by unoptimised Turbo C.

    lift.py [-a] [ADDRESS|NAME...]     -a: all functions of the main file

This is a reading aid: it knows the compiler's habits (statement by statement, no values
kept in registers between statements) and undoes them. Types come from src/ducks.h and
names/locals.txt when they exist; everything else gets a raw name:
  v4 = local at bp-4    a6 = parameter at bp+6    g_1234 = global
  p->w8 / b8 / d8 = word / byte / dword at offset 8 behind a pointer
check.py decides what is right.
"""
import collections, os, re, struct, sys
import image, map as M
import ctypes16 as T
from ctypes16 import CH, SC, IN, UN, LO, UL, Ty

NEG = {"je": "jne", "jne": "je", "jl": "jge", "jge": "jl", "jg": "jle", "jle": "jg", "jb": "jae", "jae": "jb", "ja": "jbe", "jbe": "ja", "js": "jns", "jns": "js"}
OPS = {"je": "==", "jne": "!=", "jl": "<", "jge": ">=", "jg": ">", "jle": "<=", "jb": "<", "jae": ">=", "ja": ">", "jbe": "<="}
PREC = {"*": 13, "/": 13, "%": 13, "+": 12, "-": 12, "<<": 11, ">>": 11, "<": 10, "<=": 10, ">": 10, ">=": 10, "==": 9, "!=": 9, "&": 8, "^": 7, "|": 6, "&&": 5, "||": 4, "?": 3, "=": 2}
W = ("ax", "bx", "cx", "dx", "si", "di", "es", "bp", "sp", "ds", "ss", "cs")


class E:
    __slots__ = ("k", "a", "t", "st")

    def __init__(self, k, *a, t=IN, st=None): self.k, self.a, self.t, self.st = k, a, t, st
    def key(self): return (self.k,) + tuple(x.key() if isinstance(x, E) else x for x in self.a if not isinstance(x, Ty))
    def __eq__(self, o): return isinstance(o, E) and self.key() == o.key()
    def __hash__(self): return hash(self.key())


def num(n, t=IN): return E("num", n, t=t)
def isnum(e, n=None): return e is not None and e.k == "num" and (n is None or e.a[0] == n)


class St:       # a statement
    def __init__(self, e): self.e = e; self.used = False


class Fn:
    def __init__(self, L, a):
        self.L = L; self.im = L.im; self.a = a; self.end = L.pr_end[a]; self.name = L.F[a]
        self.ins, self.tables, *_ = M.walk(self.im, a, self.end)
        # code that the control flow does not reach, but that stands between instructions
        ks = sorted(self.ins); p = a
        tb = min(self.tables.values()) if self.tables else self.end
        tb = min([tb] + self.search_tables())
        while p < min(self.end, tb):
            if p not in self.ins:
                i = M.decode(self.im, p)
                if i is None: break
                self.ins[p] = i
            p += self.ins[p].n
        self.order = sorted(self.ins)
        self.proto = L.protos.get(self.name)
        self.loc = L.locals.setdefault(self.name, {})
        self.notes = L.notes.setdefault(a, {})
        self.frame()

    def search_tables(self):
        r = []
        for i in self.ins.values():
            if i.raw[:3] == b"\x2e\xff\xa7": r.append(self.im.frame_of(self.a) * 16 + struct.unpack_from("<H", i.raw, 3)[0])
        o = sorted(self.ins)
        for k in o:                                    # mov bx, table; mov ax, cs:[bx]
            i = self.ins[k]
            if i.raw[:3] == b"\x2e\x8b\x07":
                q = max(x for x in o if x < k); r.append(self.im.frame_of(self.a) * 16 + struct.unpack_from("<H", self.ins[q].raw, 1)[0])
        return r

    def frame(self):
        o = [self.ins[p] for p in self.order]; k = 0; self.size = 0; self.saved = []
        if o[0].raw[0] == 0xC8: self.size = struct.unpack_from("<H", o[0].raw, 1)[0]; k = 1
        else:
            k = 2
            if o[k].m == "sub" and o[k].op.startswith("sp"): self.size = int(o[k].op.split(",")[1], 0); k += 1
        while o[k].m == "push" and o[k].op in ("si", "di"): self.saved.append(o[k].op); k += 1
        self.first = o[k].a if k < len(o) else self.end
        # epilogue
        j = len(o) - 1
        if o[j].m != "retf":
            while j and o[j].m != "retf": j -= 1
        j -= 1
        while j > 0 and (o[j].m == "leave" or (o[j].m == "pop" and o[j].op in ("bp", "si", "di")) or (o[j].m == "mov" and o[j].op == "sp, bp")): j -= 1
        self.ep = o[j + 1].a if j + 1 < len(o) else self.end
        # which registers hold variables
        body = [x for x in o if self.first <= x.a < self.ep]
        self.regvar = {}
        calls = any(x.m == "lcall" or x.m == "call" for x in body)
        for r in ("si", "di"):
            if r not in self.saved: continue
            rd = [x for x in body if re.search(r"\b%s\b" % r, x.op)]
            tmp = all((x.m in ("mov", "les") and x.op.startswith(r + ",")) or (x.m in ("shl", "add") and x.op.startswith(r + ",")) or
                      ("[" in x.op and re.search(r"\[[^\]]*\b%s\b" % r, x.op)) for x in rd)
            if not tmp or not any(x.m == "les" and x.op.startswith(r + ",") or x.m == "shl" and x.op.startswith(r + ",") for x in rd): self.regvar[r] = r
        for r, v in self.loc.items():
            if r in ("cx", "dx", "bx", "cl", "dl", "bl", "si", "di"): self.regvar[r] = r
        if not calls:
            for r in ("cx", "dx", "bx"):
                if any((x.m in ("inc", "dec") and x.op == r) or (r == "cx" and x.op.startswith(("cx, ax", "ax, cx")) or (r == "cx" and x.m == "cmp" and x.op.startswith("cx,"))) for x in body): self.regvar[r] = r

    # ---- blocks ----------------------------------------------------------------
    def blocks(self):
        ins = {p: i for p, i in self.ins.items() if self.first <= p < self.ep}
        order = sorted(ins); nxt = {p: (order[k + 1] if k + 1 < len(order) else self.ep) for k, p in enumerate(order)}
        tgt = {}
        for p, i in ins.items():
            k, t = M.target(self.im, i)
            if k in ("jcc", "jmp"): tgt[p] = t
        # jcc over a jmp: one inverted long jump
        self.fold = {}
        heads = set(t for p, t in tgt.items())
        for p, i in ins.items():
            q = nxt[p]
            if p in tgt and i.m != "jmp" and i.m in NEG and q in ins and ins[q].m == "jmp" and tgt[p] == nxt[q] and q in tgt and ins[q].n == 3 and q not in heads:
                self.fold[p] = (NEG[i.m], tgt[q]); self.fold[q] = None
        leaders = {self.first}
        for p, t in tgt.items():
            if p in self.fold:
                if self.fold[p]: leaders |= {self.fold[p][1], nxt[nxt[p]]}
            else: leaders |= {t, nxt[p]}
        for p, i in ins.items():
            if i.raw[:2] == b"\x2e\xff": leaders.add(nxt[p])
        for tb in self.tables.values():
            n = 0
            while tb + 2 * n < self.end:
                t = self.im.frame_of(self.a) * 16 + self.im.w(tb + 2 * n)
                if not self.first <= t < tb: break
                leaders.add(t); n += 1
        for a in self.scan_targets(): leaders.add(a)
        B = []; cur = None
        for p in order:
            if p in leaders or cur is None: cur = Bl(p); B.append(cur)
            i = ins[p]
            if p in self.fold:
                if self.fold[p]: cur.cc, cur.to = self.fold[p]; cur.next = nxt[nxt[p]]
                continue
            if p in tgt:
                cur.to = tgt[p]; cur.next = nxt[p]
                cur.cc = "jmp" if i.m == "jmp" else i.m
                cur = cur if False else None; continue
            cur.code.append(i); cur.next = nxt[p]
            if i.raw[:2] == b"\x2e\xff": cur.cc = "ijmp"; cur = None
        self.nxt = nxt
        for b in B:
            if b.cc is None: b.cc = "fall"; b.to = b.next
        return B

    def scan_targets(self):
        """targets of `switch` search tables: values, then addresses"""
        self.scans = {}; r = []; fr = self.im.frame_of(self.a) * 16
        for k in self.order:
            i = self.ins[k]
            if i.raw[:3] == b"\x2e\x8b\x07":
                o = self.order; j = o.index(k); mv = self.ins[o[j - 1]]; cn = self.ins[o[j - 2]]
                n = struct.unpack_from("<H", cn.raw, 1)[0]; tb = fr + struct.unpack_from("<H", mv.raw, 1)[0]
                cs = [(self.im.w(tb + 2 * x), fr + self.im.w(tb + 2 * n + 2 * x)) for x in range(n)]
                self.scans[k] = cs; r += [t for _, t in cs]
        return r

    # ---- expressions -------------------------------------------------------------
    def note(self, key, t):
        old = self.notes.get(key)
        if old is None or (old.size < t.size): self.notes[key] = t; self.L.changed = True

    def slot(self, off):
        """(base offset, name, type) of the stack variable that covers bp+off"""
        for o, (n, t) in self.decl.items():
            if o <= off < o + max(t.size, 2 if o > 0 else 1): return o, n, t
        return None

    def mem(self, op, size, st):
        """value (an lvalue) of a memory operand"""
        m = re.search(r"(?:(\w\w):)?\[(.*?)\]", op); seg, inner = m[1], m[2]
        c = 0; regs = []
        for s, x in re.findall(r"([+-]?)\s*(0x[0-9a-f]+|\d+|[a-z]{2})", inner):
            if x in W: regs.append(x)
            else: c += -int(x, 0) if s == "-" else int(x, 0)
        if "bp" in regs and seg is None:
            terms = []
            for r in regs:
                if r != "bp": c2, t2 = self.lin(self.get(st, r)); c += c2; terms += t2
            return self.stack(self.s16(c), terms, size)
        lc = c; terms = []
        for r in regs: c2, t2 = self.lin(self.get(st, r)); lc += c2; terms += t2
        if seg == "es":
            es = st.r.get("es")
            ps = [(k, x) for k, x in terms if k == 1 and x.k == "lo"]
            if es is not None and es.k == "hi":
                for k, x in ps:
                    if x.a[0] == es.a[0]:
                        terms.remove((k, x)); return self.deref(x.a[0], self.s16(lc), terms, size)
            if es is not None and es.k == "fseg":
                a = es.a[0] * 16 + (lc & 0xFFFF)
                f = next((f for f in self.L.fars if f[0] <= a < f[0] + f[2].size), None)
                if f:
                    x = self.path(E("glb", f[1], t=f[2]), f[2], a - f[0], terms, size)
                    if x is not None: return x
            if es is not None and es.k == "ds": return self.glob(lc & 0xFFFF, terms, size)
            if es is not None and es.k == "ss": return E("raw", "ss:[%s]" % self.linstr(lc, terms), t=self.sz(size))
            return E("raw", "%s:[%s]" % (self.s(es) if es else "es", self.linstr(self.s16(lc), terms)), t=self.sz(size))
        if seg in ("cs", "ss"): return E("raw", "%s:[%s]" % (seg, self.linstr(lc, terms)), t=self.sz(size))
        return self.glob(lc & 0xFFFF, terms, size)

    def s16(self, c): c &= 0xFFFF; return c - 0x10000 if c >= 0x8000 else c
    def sz(self, n): return {1: CH, 2: IN, 4: LO}.get(n, IN)

    def lin(self, e):
        """linear form: constant, [(coefficient, expression)]"""
        if e.k == "num": return e.a[0], []
        if e.k == "bin" and e.t.size == 2:
            o, a, b = e.a
            if o == "+": c1, t1 = self.lin(a); c2, t2 = self.lin(b); return c1 + c2, t1 + t2
            if o == "-" and b.k == "num": c1, t1 = self.lin(a); return c1 - b.a[0], t1
            if o in ("*", "<<") and b.k == "num":
                f = b.a[0] if o == "*" else 1 << b.a[0]; c1, t1 = self.lin(a)
                return c1 * f, [(k * f, x) for k, x in t1]
        if e.k == "addr": return 0, [(1, e)]
        return 0, [(1, e)]

    def linstr(self, c, terms):
        r = " + ".join(("%s*%#x" % (self.s(x, 13), k) if k != 1 else self.s(x, 12)) for k, x in terms)
        if c or not r: r += (" + " if r else "") + "%#x" % c if c >= 0 else " - %#x" % -c
        return r

    def index(self, terms, k):
        """terms with coefficients divisible by k -> (index expression, others)"""
        e = None; rest = []
        for c, x in terms:
            if c % k == 0:
                y = x if c == k else E("bin", "*", x, num(c // k)); e = y if e is None else E("bin", "+", e, y)
            else: rest.append((c, x))
        return e, rest

    def path(self, base, t, c, terms, size, arrow=False):
        """field access: base is an lvalue of type t; c + terms bytes into it"""
        while True:
            if t.k == "arr":
                el = t.to; i, rest = self.index(terms, el.size) if el.size else (None, terms)
                q, c2 = divmod(c, el.size)
                if rest and el.k not in ("arr", "struct"): return None
                if i is not None and i.k == "bin" and i.a[0] == "+" and False: pass
                ix = num(q) if i is None else i if q == 0 else E("bin", "+" if q > 0 else "-", i, num(abs(q)))
                base = E("idx", base, ix, t=el); t = el; c = c2; terms = rest; continue
            if t.k == "struct":
                f = next((f for f in t.fields if f[0] <= c < f[0] + f[2].size), None)
                if f is None: return None
                base = E("fld", base, f[1], t=f[2]); t = f[2]; c -= f[0]; continue
            break
        if terms: return None
        if t.size == size and c == 0: return base
        if t.size == 4 and size == 2 and c in (0, 2): return E("lo" if c == 0 else "hi", base, t=UN)
        if t.size == 8 and size == 8: return base
        if c == 0 and size == 1 and t.size == 2: return E("cast", CH, base, t=CH)
        return None

    def deref(self, p, c, terms, size):
        """memory behind a far pointer"""
        t = p.t
        if p.k == "addr":                         # &x: use x itself
            r = self.path(p.a[0], p.a[0].t, c, terms, size)
            if r is not None: return r
        if t.k == "ptr" and t.to.k != "void" and t.to.size:
            el = t.to; i, rest = self.index(terms, el.size); q, c2 = divmod(c, el.size)
            if i is None and q == 0: b = E("star", p, t=el)
            else:
                ix = num(q) if i is None else i if q == 0 else E("bin", "+" if q > 0 else "-", i, num(abs(q)))
                b = E("idx", p, ix, t=el)
            r = self.path(b, el, c2, rest, size)
            if r is not None: return r
        if p.k in ("loc", "glb") and t.k != "ptr": self.L.want_ptr(self, p)
        return E("rawp", p, c, tuple((k, x) for k, x in terms), "?bw?d???q"[size] if size < 9 else "t", t=self.sz(size))

    def glob(self, off, terms, size):
        r = self.L.global_at(off)
        if r:
            o, n, t = r; b = E("glb", n, t=t)
            x = self.path(b, t, off - o, terms, size)
            if x is not None: return x
            if not terms: return E("raw", "%s%s@%d" % ("?" if size == 2 else "??", n, off - o), t=self.sz(size))
        elif off < 0x40 and terms:        # base pointer arithmetic on an unknown segment
            pass
        if not terms and not r:
            t = self.L.gnotes.get(off) or self.sz(size)
            if t.size == 4 and size == 2: return E("lo", E("glb", "g_%04x" % off, t=t), t=UN)
            if size == 2 and off - 2 in self.L.gnotes and self.L.gnotes[off - 2].size == 4: return E("hi", E("glb", "g_%04x" % (off - 2), t=self.L.gnotes[off - 2]), t=UN)
            if t.size != size: t = self.sz(size)
            return E("glb", "g_%04x" % off, t=t)
        return E("rawg", off, tuple(terms), "?bw?d???q"[size], t=self.sz(size))

    def stack(self, off, terms, size):
        s = self.slot(off)
        if s:
            o, n, t = s; x = self.path(E("loc", n, o, t=t), t, off - o, terms, size)
            if x is not None: return x
        if terms: return E("raw", "%s[%s]%s" % ("a%x" % off if off > 0 else "v%x" % -off, self.linstr(0, terms), "?bw?d"[size]), t=self.sz(size))
        for o in (off, off - 2):
            t = self.notes.get(o)
            if t is not None and t.size == 4: b = E("loc", ("a%x" % o if o > 0 else "v%x" % -o), o, t=t); break
        else:
            t = self.notes.get(off)
            if t is None or t.size != size: t = self.sz(size)
            if off > 0 and size == 1 and any(k == off and v.size == 2 for k, v in self.notes.items()): return E("cast", CH, E("loc", "a%x" % off, off, t=IN), t=CH)
            if off > 0: self.note(off, IN if size == 2 else CH)
            return E("loc", ("a%x" % off if off > 0 else "v%x" % -off), off, t=t)
        if size == 4: return b
        return E("lo" if off == o else "hi", b, t=UN)

    def lea(self, op, st):
        m = re.search(r"\[(.*?)\]", op); c = 0; terms = []
        for s, x in re.findall(r"([+-]?)\s*(0x[0-9a-f]+|\d+|[a-z]{2})", m[1]):
            if x == "bp": continue
            if x in W: c2, t2 = self.lin(self.get(st, x)); c += c2; terms += t2
            else: c += -int(x, 0) if s == "-" else int(x, 0)
        return self.s16(c), terms

    def addr_stack(self, c, terms=()):
        s = self.slot(c)
        if s:
            o, n, t = s; e = E("loc", n, o, t=t); return self.addrof(e, t, c - o, list(terms))
        e = E("loc", ("a%x" % c if c > 0 else "v%x" % -c), c, t=self.notes.get(c, IN))
        if terms: return E("raw", "&%s[%s]" % (e.a[0], self.linstr(0, terms)), t=Ty.ptr(CH))
        return E("addr", e, t=Ty.ptr(e.t))

    def addrof(self, e, t, c, terms):
        while True:
            if t.k == "arr":
                el = t.to; i, rest = self.index(terms, el.size); q, c2 = divmod(c, el.size)
                if i is None and q == 0 and c2 == 0 and not rest: return E("dec", e, t=Ty.ptr(el))        # the array itself
                ix = num(q) if i is None else i if q == 0 else E("bin", "+", i, num(q))
                e = E("idx", e, ix, t=el); t = el; c = c2; terms = rest; continue
            if t.k == "struct" and (c or terms):
                f = next((f for f in t.fields if f[0] <= c < f[0] + f[2].size), None)
                if f is None: break
                e = E("fld", e, f[1], t=f[2]); t = f[2]; c -= f[0]; continue
            break
        if c or terms: return E("raw", "(char *)&%s + %s" % (self.s(e, 15), self.linstr(c, terms)), t=Ty.ptr(CH))
        return E("addr", e, t=Ty.ptr(t))

    def farptr(self, lo, hi, want=None):
        """a far pointer from its halves"""
        if lo.k == "lo" and hi.k == "hi" and lo.a[0] == hi.a[0]: return lo.a[0]
        if isnum(lo) and isnum(hi):
            v = (hi.a[0] & 0xFFFF) << 16 | (lo.a[0] & 0xFFFF)
            if want is not None and want.k == "ptr" and v == 0: return E("null", t=want)
            return num(v - (1 << 32) if v >= 1 << 31 else v, t=LO)
        if hi.k == "ds" or (hi.k == "seg" and hi.a[0] == self.im.dg):
            c, terms = self.lin(lo); c &= 0xFFFF
            if not terms:
                s = self.L.string(c)
                if s is not None: return E("str", s, t=Ty.ptr(CH))
            r = self.L.global_at(c)
            if r: return self.addrof(E("glb", r[1], t=r[2]), r[2], c - r[0], terms)
            return E("raw", "&g[%s]" % self.linstr(c, terms), t=Ty.ptr(CH))
        if hi.k == "ss":
            if lo.k == "sa": return self.addr_stack(lo.a[0], lo.a[1])
        if hi.k == "hi":                          # pointer + offset
            c, terms = self.lin(lo); p = hi.a[0]
            for k, x in terms:
                if k == 1 and x.k == "lo" and x.a[0] == p:
                    terms.remove((k, x)); return self.ptradd(p, self.s16(c), terms)
        if hi.k == "hi" and hi.a[0].k == "sext" and hi.a[0].a[0] == lo: return E("cast", LO, lo, t=LO)
        if isnum(hi, 0): return E("cast", UL, lo, t=UL)
        if hi.k == "fseg" and isnum(lo):
            a = hi.a[0] * 16 + lo.a[0]
            for o, n, t in self.L.fars:
                if o == a: return E("addr", E("glb", n, t=t), t=Ty.ptr(t))
            return E("fn", self.L.F.get(a, self.L.R.get(a, "%05x" % a)), t=Ty.ptr(CH))
        if lo.k in ("loc", "glb") and hi.k == lo.k:
            if lo.k == "loc" and hi.a[1] == lo.a[1] + 2: self.note(lo.a[1], Ty.ptr(CH) if want is None or want.k != "ptr" else want); return E("loc", lo.a[0], lo.a[1], t=Ty.ptr(CH))
            if lo.k == "glb" and lo.a[0].startswith("g_") and hi.a[0] == "g_%04x" % (int(lo.a[0][2:], 16) + 2): self.L.gnote(int(lo.a[0][2:], 16), want if want is not None and want.size == 4 else Ty.ptr(CH)); return lo
        if lo.k == "rawp" and hi.k == "rawp" and lo.a[0] == hi.a[0] and hi.a[1] == lo.a[1] + 2 and lo.a[2] == hi.a[2]: return E("rawp", lo.a[0], lo.a[1], lo.a[2], "d", t=Ty.ptr(CH))
        if lo.k == "rawg" and hi.k == "rawg" and hi.a[0] == lo.a[0] + 2 and lo.a[1] == hi.a[1]: return E("rawg", lo.a[0], lo.a[1], "d", t=Ty.ptr(CH))
        if lo.k == "tern" and hi.k == "tern" and lo.a[0] == hi.a[0]:
            x = self.farptr(lo.a[1], hi.a[1], want); return E("tern", lo.a[0], x, self.farptr(lo.a[2], hi.a[2], want), t=x.t)
        return E("pair", hi, lo, t=want or LO)

    def ptradd(self, p, c, terms):
        t = p.t
        if not c and not terms: return p
        if p.k == "addr": return self.addrof(p.a[0], p.a[0].t, c, terms)
        if p.k == "dec": return self.addrof(p.a[0], p.a[0].t, c, terms)
        if t.k == "ptr" and t.to.size:
            el = t.to; i, rest = self.index(terms, el.size); q, c2 = divmod(c, el.size)
            ix = num(q) if i is None else i if q == 0 else E("bin", "+", i, num(q)) if q > 0 else E("bin", "-", i, num(-q))
            if not c2 and not rest:
                if isnum(ix) and ix.a[0] < 0: return E("bin", "-", p, num(-ix.a[0]), t=t)
                return E("bin", "+", p, ix, t=t)
            b = E("star", p, t=el) if isnum(ix, 0) else E("idx", p, ix, t=el)
            if el.k in ("struct", "arr"): return self.addrof(b, el, c2, rest)
        return E("raw", "(char *)%s + %s" % (self.s(p, 14), self.linstr(c, terms)), t=t if t.k == "ptr" else Ty.ptr(CH))

    # ---- machine state -----------------------------------------------------------
    def use(self, e):
        if e is not None and e.st is not None and not e.st.used and e.k in ("call", "asg", "asgop", "post"): e.st.used = True
        elif e is not None and e.k in ("lo", "hi") and e.a[0].k in ("call", "asg", "asgop", "post"): self.use(e.a[0])
        return e

    def get(self, st, r):
        if r == "ds": return E("ds")
        if r == "ss": return E("ss")
        if r == "cs": return E("fseg", self.im.frame_of(self.a))
        if r in self.regvar and r in ("si", "di", "cx", "dx", "bx"): return self.rv(r)
        if r in W:
            e = st.r.get(r)
            if e is None and r[1] == "x" and st.r.get(r[0] + "l") is not None: e = st.r[r[0] + "l"]
            if e is None: e = E("reg", r)
            return self.use(e)
        x = r[0] + "x"
        if r[1] == "l":
            if r in self.regvar: return self.rv(r)
            e = st.r.get(r)
            if e is None:
                e = self.rv(x) if x in self.regvar else st.r.get(x) or E("reg", x)
                self.use(e)
                if e.t.size == 1: return e
                if e.k == "num": return num(e.a[0] & 0xFF, CH)
                return E("cast", CH, e, t=CH)
            return self.use(e)
        e = st.r.get(r)
        if e is None:
            e = st.r.get(x) or E("reg", x); self.use(e); return E("cast", CH, E("bin", ">>", e, num(8), t=e.t), t=CH)
        return self.use(e)

    def rv(self, r):
        n, t = self.loc.get(r, (r, IN)) if not isinstance(self.loc.get(r), str) else (r, IN)
        return E("loc", n, r, t=t)

    def put(self, st, r, e, src=None):
        if r in self.regvar: self.assign(st, self.rv(r), e); return
        if r in W:
            st.r[r] = e
            if r[1] == "x": st.r.pop(r[0] + "l", None); st.r.pop(r[0] + "h", None)
        else:
            x = r[0] + "x"
            if r[1] == "h" and isnum(e, 0):
                lo = st.r.get(r[0] + "l")
                if lo is None: lo = st.r.get(x) or E("reg", x); lo = lo if lo.t.size == 1 else E("cast", CH, lo, t=CH, st=lo.st)
                st.r[x] = lo; st.r.pop(r[0] + "l", None); return
            old = st.r.pop(x, None)
            st.r[r] = e
            if old is not None and r[1] == "l" and False: st.r[r[0] + "h"] = old

    def emit(self, st, e): s = St(e); st.out.append(s); return s

    def assign(self, st, l, v, reg=None):
        """store v in lvalue l"""
        if l.k in ("lo", "hi"):
            h = st.half
            if h and h[0] == l.a[0] and h[1] != l.k:
                lo, hi = (v, h[2]) if l.k == "lo" else (h[2], v)
                st.half = None; full = self.farptr(lo, hi, l.a[0].t); regs = [r for r in (reg, h[3]) if r]
                self.use(full); s = self.emit(st, E("asg", l.a[0], full, t=l.a[0].t))
                e = E("asg", l.a[0], full, t=l.a[0].t, st=s)
                if len(regs) == 2:
                    a, b = (reg, h[3]) if l.k == "lo" else (h[3], reg)
                    st.r[a] = E("lo", e, t=UN); st.r[b] = E("hi", e, t=UN)
                return
            if h: self.flush_half(st)
            st.half = (l.a[0], l.k, v, reg); return
        if st.half: self.flush_half(st)
        # two words that belong together
        if v.k == "lo" and l.k in ("loc", "glb", "rawp", "rawg") and st.lasthi and st.lasthi[1].k == "hi" and st.lasthi[1].a[0] == v.a[0]:
            hl = st.lasthi[0]
            if l.k == "loc" and hl.k == "loc" and isinstance(l.a[1], int) and hl.a[1] == l.a[1] + 2: self.note(l.a[1], v.a[0].t if v.a[0].t.size == 4 else LO)
            if l.k == "glb" and hl.k == "glb" and l.a[0].startswith("g_") and hl.a[0] == "g_%04x" % (int(l.a[0][2:], 16) + 2): self.L.gnote(int(l.a[0][2:], 16), v.a[0].t if v.a[0].t.size == 4 else LO)
            if (l.k == "rawp" and hl.k == "rawp" and hl.a[0] == l.a[0] and hl.a[1] == l.a[1] + 2 and hl.a[2] == l.a[2]) or (l.k == "rawg" and hl.k == "rawg" and hl.a[0] == l.a[0] + 2 and hl.a[1] == l.a[1]):
                st.out.pop(); l = E(l.k, *l.a[:-1], "d", t=LO); v = v.a[0]
        if st.lasthi and st.lasthi[1].k in ("ds", "ss") and l.k == "loc" and st.lasthi[0].k == "loc" and st.lasthi[0].a[1] == (l.a[1] + 2 if isinstance(l.a[1], int) else None): self.note(l.a[1], Ty.ptr(CH))
        if st.lasthi and st.lasthi[1].k in ("ds", "ss") and l.k == "glb" and st.lasthi[0].k == "glb" and l.a[0].startswith("g_") and st.lasthi[0].a[0] == "g_%04x" % (int(l.a[0][2:], 16) + 2): self.L.gnote(int(l.a[0][2:], 16), Ty.ptr(CH))
        st.lasthi = (l, v) if v.k in ("hi", "ds", "ss") else None
        s = self.emit(st, E("asg", l, v, t=l.t))
        if reg and reg not in self.regvar:
            e = E("asg", l, v, t=l.t, st=s)
            if reg in W or reg[1] == "l": st.r[reg] = e

    def flush_half(self, st):
        l, k, v, reg = st.half; st.half = None
        self.emit(st, E("asg", E(k, l), v))

    def val(self, st, op, size=None):
        op = op.strip()
        if re.fullmatch(r"-?(0x[0-9a-f]+|\d+)", op): return num(int(op, 0))
        if "[" in op: return self.mem(op, size or (1 if op.startswith("byte") else 2), st)
        return self.get(st, op)

    def arith(self, o, a, b):
        if isnum(a) and isnum(b):
            v = {"+": lambda x, y: x + y, "-": lambda x, y: x - y, "<<": lambda x, y: x << y, "*": lambda x, y: x * y, "|": lambda x, y: x | y, "&": lambda x, y: x & y}.get(o)
            if v: return num(v(a.a[0], b.a[0]))
        t = IN
        if a.t.size == 4 or b.t.size == 4: t = UL if UL in (a.t, b.t) else a.t if a.t.k == "ptr" else LO
        elif UN in (a.t, b.t) and a.k != "lo": t = UN
        if o == "+" and b.k == "num":
            n = b.a[0]
            if a.t.size == 1 and 0x80 <= n < 0x100: n -= 0x100
            if a.t.size == 2: n = self.s16(n)
            if n < 0: return E("bin", "-", a, num(-n), t=t)
            b = num(n)
        return E("bin", o, a, b, t=t)

    def run(self, code, st):
        k = 0
        while k < len(code):
            k += self.step(code, k, st)
        return st

    def step(self, code, k, st):
        i = code[k]
        if isinstance(i, tuple):
            if i[0] == "flag": st.conds.append(self.cond(st, i[1])); return 1
            if i[0] == "lcmp":                      # comparison of two longs in three jumps
                lo = st.flags; hi = st.hold.pop(); st.conds.append(self.lcond(lo, hi, i[1], i[2])); return 1
            if i[0] == "hold": st.hold.append(st.flags); return 1
            if i[0] == "tern":
                c = self.tree(i[1], st.conds); r1 = self.run(i[2], st.clone()); r2 = self.run(i[3], st.clone()); st.out = r1.out if len(r1.out) > len(st.out) else st.out
                for r in ("ax", "dx", "al", "bx"):
                    x, y = r1.r.get(r), r2.r.get(r)
                    if x is not None and y is not None and (x is not st.r.get(r) or y is not st.r.get(r)):
                        self.use(x); self.use(y)
                        if isnum(x, 1) and isnum(y, 0): st.r[r] = E("bool", c)
                        elif isnum(x, 0) and isnum(y, 1): st.r[r] = E("bool", self.neg(c))
                        else: st.r[r] = E("tern", c, x, y, t=x.t if x.t.size >= y.t.size else y.t)
                    elif r in ("ax", "al", "dx") and (x is None) != (y is None): st.r.pop(r, None)
                if "ax" in st.r and "al" in st.r and (r1.r.get("al") is None or r2.r.get("al") is None): st.r.pop("al")
                return 1
        m, op = i.m, i.op; a = [x.strip() for x in op.split(",")]; nx = code[k + 1] if k + 1 < len(code) else None
        nm = nx.m if nx is not None and not isinstance(nx, tuple) else ""
        size = 1 if (len(a) and (a[0] in ("al", "bl", "cl", "dl", "ah", "bh", "ch", "dh") or a[0].startswith("byte"))) else 2
        ismem = "[" in a[0] if a else False
        if i.fp or m[0] == "f": return self.fpu(code, k, st)
        if m == "nop": return 1
        if m == "mov":
            if a[0] == "es": st.r["es"] = self.val(st, a[1], 2); return 1
            if i.raw[0] in (0xB8, 0xBA) and (i.a + 1) in self.im.rel: self.put(st, a[0], E("fseg", self.im.w(i.a + 1))); return 1
            if ismem:
                l = self.mem(a[0], size, st); v = self.val(st, a[1], size); reg = a[1] if a[1] in W or a[1] in ("al",) else None
                self.assign(st, l, v, reg if reg not in ("ds", "ss", "es", "cs") else None); return 1
            v = self.val(st, a[1], size)
            if a[0] in self.regvar and a[1] in ("ax", "dx", "bx") : self.assign(st, self.rv(a[0]), v, a[1]); return 1
            self.put(st, a[0], v); return 1
        if m in ("les", "lds"):
            p = self.mem(a[1], 4, st)
            if p.k == "loc" and p.a[1] not in self.decl and isinstance(p.a[1], int) and p.t.k != "ptr": self.note(p.a[1], Ty.ptr(CH)); p.t = Ty.ptr(CH); self.notes[p.a[1]] = p.t
            if p.k == "loc" and p.t.size != 4: self.note(p.a[1], Ty.ptr(CH)); p.t = Ty.ptr(CH)
            if p.k == "glb" and p.t.size != 4: self.L.gnote(int(p.a[0][2:], 16) if p.a[0].startswith("g_") else 0, Ty.ptr(CH)); p.t = Ty.ptr(CH)
            if p.k == "lo": p = p.a[0]
            st.r[a[0]] = E("lo", p, t=UN); st.r["es"] = E("hi", p, t=UN); return 1
        if m == "lea":
            c, terms = self.lea(a[1], st)
            st.r[a[0]] = E("sa", c, tuple(terms)); return 1
        if m == "push":
            if i.raw[0] == 0x68 and (i.a + 1) in self.im.rel: st.s.append(E("fseg", self.im.w(i.a + 1))); return 1
            v = self.val(st, a[0]) if a[0] not in ("ds", "ss", "cs", "es") else E(a[0]) if a[0] in ("ds", "ss") else E("fseg", self.im.frame_of(self.a)) if a[0] == "cs" else (st.r.get("es") or E("reg", "es"))
            if a[0] == "cs" and nm == "call": return 1
            st.s.append(v); return 1
        if m == "pop":
            v = st.s.pop() if st.s else E("reg", "popped")
            if a[0] == "es": st.r["es"] = v
            else: self.put(st, a[0], v)
            return 1
        if m in ("lcall", "call"):
            kd, t = M.target(self.im, i)
            if t is None:
                n = nx is not None and nm == "add" and nx.op.startswith("sp") and int(nx.op.split(",")[1], 0) or 0
                e = E("call", E("raw", "(*%s)" % op), tuple(self.args(st, n, None)), t=IN); return self.did_call(st, e, 2 if n else 1)
            name = self.L.F.get(t) or self.L.R.get(t) or "%05x" % t
            return self.call(code, k, st, name, nx, nm)
        if m == "add" and a[0] == "sp":
            for _ in range(int(a[1], 0) // 2):
                if st.s: st.s.pop()
            return 1
        if m == "cwde": v = self.get(st, "al"); self.put(st, "ax", E("cast", SC, v, t=SC) if v.t != SC else v); return 1
        if m == "cdq": v = self.get(st, "ax"); st.r["dx"] = E("hi", E("sext", v, t=LO), t=UN); return 1
        if m in ("inc", "dec"):
            l = self.val(st, a[0], size)
            if not ismem and a[0] not in self.regvar:
                self.put(st, a[0], self.arith("+" if m == "inc" else "-", l, num(1))); return 1
            if l.k == "lo": l = l.a[0]
            s = self.emit(st, E("post", l, "++" if m == "inc" else "--", t=l.t))
            for r, v in list(st.r.items()):
                if v == l or (v.k in ("lo", "hi") and v.a[0] == l):
                    e = E("post", l, "++" if m == "inc" else "--", t=l.t, st=s); st.r[r] = e if v == l else E(v.k, e, t=UN)
            return 1
        if m == "neg" and nm == "sbb":
            n2 = code[k + 2].m if k + 2 < len(code) and not isinstance(code[k + 2], tuple) else ""
            v = self.get(st, a[0])
            if n2 == "inc": self.put(st, a[0], self.neg(v)); return 3
            if n2 == "neg": self.put(st, a[0], E("bin", "!=", v, num(0))); return 3
        if m == "neg" and not ismem: self.put(st, a[0], E("un", "-", self.get(st, a[0]))); return 1
        if m == "not" and not ismem: self.put(st, a[0], E("un", "~", self.get(st, a[0]))); return 1
        if m == "xor" and a[0] == a[1]: self.put(st, a[0], num(0)); return 1
        if m in ("add", "sub") and ismem and k + 3 < len(code) and nm == "mov" and not isinstance(code[k + 2], tuple) and code[k + 2].m in ("adc", "sbb") and not isinstance(code[k + 3], tuple) and code[k + 3].m == "mov":
            j = code[k + 2]; b = [x.strip() for x in j.op.split(",")]; l = self.mem(a[0], 2, st); h = self.mem(b[0], 2, st)
            if l.k == "lo" and h.k == "hi":
                e = E("asgop", "+" if m == "add" else "-", l.a[0], self.farptr(self.val(st, a[1], 2), self.val(st, b[1], 2)), t=l.a[0].t); e.st = self.emit(st, e)
                st.r[nx.op.split(",")[0]] = E("lo", e, t=UN); st.r[code[k + 3].op.split(",")[0]] = E("hi", e, t=UN); return 4
        if m in ("add", "sub") and nm in ("adc", "sbb"):
            b = [x.strip() for x in nx.op.split(",")]
            B = self.farptr(self.val(st, a[1], 2), self.val(st, b[1], 2)); o = "+" if m == "add" else "-"
            if o == "+" and isnum(B) and B.a[0] < 0: B = num(-B.a[0], LO); o = "-"
            if ismem:
                l = self.mem(a[0], 2, st); h = self.mem(b[0], 2, st); A = self.farptr(l, h, LO); self.emit(st, E("asgop", o, A, B, t=A.t)); return 2
            A = self.farptr(self.get(st, a[0]), self.get(st, b[0])); R = self.arith(o, A, B)
            self.use(A); self.use(B); st.r[a[0]] = E("lo", R, t=UN); st.r[b[0]] = E("hi", R, t=UN)
            st.flags = None; return 2
        if m in ("shr", "sar", "shl") and nm in ("rcr", "rcl"):
            hi, lo = (a[0], nx.op.split(",")[0]) if nm == "rcr" else (nx.op.split(",")[0], a[0])
            if not ismem:
                A = self.farptr(self.get(st, lo), self.get(st, hi)); o = "<<" if nm == "rcl" else ">>"
                R = E("bin", o, A, num(1), t=UL if m == "shr" else A.t); st.r[lo] = E("lo", R, t=UN); st.r[hi] = E("hi", R, t=UN); return 2
        if m in ("add", "sub", "and", "or", "xor", "shl", "shr", "sar"):
            o = {"add": "+", "sub": "-", "and": "&", "or": "|", "xor": "^", "shl": "<<", "shr": ">>", "sar": ">>"}[m]
            b = self.val(st, a[1], size) if len(a) > 1 else num(1)
            if ismem or a[0] in self.regvar:
                l = self.mem(a[0], size, st) if ismem else self.rv(a[0])
                if m == "or" and a[0] == a[1]: st.flags = (l, num(0)); return 1
                if m == "add" and isnum(b) and b.a[0] >= (0x8000 if size == 2 else 0x80): b = num((0x10000 if size == 2 else 0x100) - b.a[0]); o = "-"
                self.use(b); self.emit(st, E("asgop", o, l, b, t=l.t)); st.flags = (l, num(0)); return 1
            v = self.get(st, a[0])
            if m == "or" and a[0] == a[1]: st.flags = (v, num(0)); return 1
            if m == "or" and v.k in ("lo", "hi") and b.k in ("lo", "hi") and v.a[0] == b.a[0]: st.flags = (v.a[0], num(0, LO)); self.use(v.a[0]); return 1
            if m == "or" and nx is not None and isinstance(nx, tuple) and nx[0] == "flag" and nx[1] in ("je", "jne"):
                p = None
                if v.k == b.k: p = self.farptr(v, b, None); p = p if p.k != "pair" else self.farptr(b, v, None)
                if p is not None and p.k != "pair": st.flags = (p, num(0, LO)); return 1
            r = self.arith(o, v, b); self.use(b)
            if m == "shr" and v.t in (IN, CH) and v.k not in ("cast",): r = E("bin", ">>", v, b, t=UN)
            if v.k == "sa" and m == "add" and isnum(b): r = E("sa", v.a[0] + b.a[0], v.a[1])
            if size == 1: r.t = CH
            self.put(st, a[0], r); st.flags = (r, num(0)); return 1
        if m in ("imul", "mul"):
            if len(a) > 1:
                self.put(st, a[0], self.arith("*", self.val(st, a[-2] if len(a) > 2 else a[0]), self.val(st, a[-1]))); return 1
            b = self.val(st, a[0]); r = self.arith("*", self.get(st, "ax"), b)
            if m == "mul": r.t = UN
            st.r.pop("dx", None); self.put(st, "ax", r); return 1
        if m in ("idiv", "div"):
            b = self.val(st, a[0]); v = self.get(st, "ax"); t = IN if m == "idiv" else UN
            st.r["ax"] = E("bin", "/", v, b, t=t); st.r["dx"] = E("bin", "%", v, b, t=t); st.r.pop("al", None); return 1
        if m == "cmp":
            x = self.val(st, a[0], size); y = self.val(st, a[1], size)
            if isnum(y) and x.t in (IN, LO): y = num(self.s16(y.a[0]) if size == 2 else y.a[0])
            st.flags = (x, y); return 1
        if m == "test": st.flags = (E("bin", "&", self.val(st, a[0], size), self.val(st, a[1], size)), num(0)); return 1
        if m == "in":
            x = self.get(st, "dx"); self.put(st, a[0], E("call", E("raw", "inportb" if a[0] == "al" else "inport"), (x,), t=CH if a[0] == "al" else UN, st=self.emit(st, E("call", E("raw", "inportb"), (x,))))); return 1
        if m == "out":
            self.emit(st, E("call", E("raw", "outportb" if a[1] == "al" else "outport"), (self.get(st, "dx") if a[0] == "dx" else self.val(st, a[0]), self.get(st, a[1])))); return 1
        self.emit(st, E("raw", "asm %s %s" % (m, op))); return 1

    def fpu(self, code, k, st):
        i = code[k]; m = i.m; op = i.op
        self.emit(st, E("raw", "FPU %s %s" % (m, self.s(self.mem(op, {"d": 4, "q": 8, "w": 2, "t": 10}[op[op.index("s:") + 2 if False else 0]] if op[0] in "dqwt" else 2, st)) if "[" in op else op))); return 1

    def did_call(self, st, e, n):
        s = self.emit(st, e); e = E(e.k, *e.a, t=e.t, st=s)
        for r in ("ax", "bx", "cx", "dx", "es", "al", "cl", "dl"): st.r.pop(r, None)
        if e.t.size == 4: st.r["ax"] = E("lo", e, t=UN); st.r["dx"] = E("hi", e, t=UN)
        elif e.t.size == 1: st.r["al"] = e
        else: st.r["ax"] = e
        st.lasthi = None
        return n

    def call(self, code, k, st, name, nx, nm):
        def long2():
            b, a = [self.farptr(*(st.s.pop(), st.s.pop())) for _ in range(2)][::-1]; return a, b
        if name in ("F_LDIV@", "F_LMOD@", "F_LUDIV@", "F_LUMOD@", "LDIV@", "LMOD@", "LUDIV@", "LUMOD@"):
            a = self.farptr(st.s.pop(), st.s.pop()); b = self.farptr(st.s.pop(), st.s.pop()) if len(st.s) > 1 else num(0)
            R = E("bin", "/" if "DIV" in name else "%", a, b, t=UL if "LU" in name else LO); self.use(a); self.use(b)
        elif name in ("F_LXMUL@", "LXMUL@"):
            R = self.arith("*", self.farptr(self.get(st, "ax"), self.get(st, "dx")), self.farptr(self.get(st, "bx"), self.get(st, "cx")))
        elif name in ("F_LXLSH@", "F_LXRSH@", "F_LXURSH@", "LXLSH@", "LXRSH@", "LXURSH@"):
            R = E("bin", "<<" if "LSH" in name else ">>", self.farptr(self.get(st, "ax"), self.get(st, "dx")), self.get(st, "cl"), t=UL if "U" in name else LO)
        elif name in ("F_SCOPY@", "SCOPY@"):
            src = self.farptr(st.s.pop(), st.s.pop()); dst = self.farptr(st.s.pop(), st.s.pop()); self.emit(st, E("call", E("raw", "COPY"), (dst, src, self.get(st, "cx")))); return 1
        elif name in ("F_SPUSH@", "SPUSH@"):
            e = self.farptr(self.get(st, "ax"), self.get(st, "dx")); n = self.get(st, "cx").a[0]
            e = e.a[0] if e.k == "addr" else E("star", e, t=IN); st.s += [E("fill")] * (n // 2 - 1) + [E("sval", e, n)]
            for q in ("ax", "bx", "cx", "dx", "es", "al"): st.r.pop(q, None)
            return 1
        elif name in ("F_FTOL@", "FTOL@"):
            R = E("raw", "(long)FPU", t=LO)
        else:
            n = nx is not None and nm == "add" and nx.op.startswith("sp") and int(nx.op.split(",")[1], 0) or 0
            key = {"@$bnew$qui": "new", "@$bdele$qnv": "delete"}.get(name, name)
            pr = self.L.proto(key); args = self.args(st, n, pr)
            if key == "new": e = E("new", args[0], t=Ty.ptr(CH))
            elif key == "delete": e = E("un", "delete ", args[0]); self.emit(st, e); return 2
            else:
                t = pr.ret if pr else IN
                shown = {"_fstrlen": "strlen", "_fstrcpy": "strcpy", "_fstrcat": "strcat", "_fstrcmp": "strcmp", "_ftoupper": "toupper"}.get(key.lstrip("_") if key.startswith("__") else key, key)
                shown = re.sub(r"^__?f(str|mem|toupper|tolower)", r"\1", key); shown = shown[1:] if shown.startswith("_") else shown
                e = E("call", E("raw", shown), tuple(args), t=t)
            if key == "new": e = E("call", E("raw", "new char"), (args[0],), t=Ty.ptr(CH))
            return self.did_call(st, e, 2 if n else 1)
        for r in ("ax", "bx", "cx", "dx", "es", "al"): st.r.pop(r, None)
        st.r["ax"] = E("lo", R, t=UN); st.r["dx"] = E("hi", R, t=UN); return 1

    def args(self, st, n, pr):
        w = [st.s.pop() if st.s else E("raw", "?") for _ in range(n // 2)]; r = []; k = 0; ps = list(pr.params) if pr else []
        while k < len(w):
            want = ps[len(r)] if len(r) < len(ps) else None
            if w[k].k == "sval": r.append(w[k].a[0]); k += w[k].a[1] // 2; continue
            if k + 1 < len(w):
                lo, hi = w[k], w[k + 1]
                if want is not None and want.size == 4: r.append(self.farptr(lo, hi, want)); k += 2; continue
                if want is None and (hi.k in ("ds", "ss", "hi") or hi.k == "fseg"):
                    x = self.farptr(lo, hi)
                    if x.k != "pair": r.append(x); k += 2; continue
            x = w[k]; k += 1
            if want is not None and want.size == 1 and x.k == "cast" and x.a[0] == CH: x = x.a[1]
            r.append(x)
        for x in r: self.use(x)
        return r

    # ---- conditions --------------------------------------------------------------
    def neg(self, c):
        if c.k == "bin" and c.a[0] in ("==", "!=", "<", ">", "<=", ">="):
            return E("bin", {"==": "!=", "!=": "==", "<": ">=", ">=": "<", ">": "<=", "<=": ">"}[c.a[0]], c.a[1], c.a[2])
        if c.k == "bin" and c.a[0] in ("&&", "||"): return E("bin", "||" if c.a[0] == "&&" else "&&", self.neg(c.a[1]), self.neg(c.a[2]))
        if c.k == "un" and c.a[0] == "!": return c.a[1]
        if c.k == "bool": return self.neg(c.a[0])
        return E("un", "!", c)

    def cond(self, st, cc):
        if st.flags is None: return E("raw", "FLAGS_" + cc)
        x, y = st.flags; self.use(x); self.use(y); o = OPS.get(cc)
        if o is None: return E("raw", "%s(%s)" % (cc, self.s(x)))
        if isnum(y, 0) and o in ("==", "!=") and (x.k in ("bool", "un", "call", "bin", "asg") or True):
            if x.k == "bool": return x.a[0] if o == "!=" else self.neg(x.a[0])
            return x if o == "!=" else E("un", "!", x) if not (x.k == "bin" and x.a[0] in ("==", "!=", "<", ">", "<=", ">=")) else self.neg(x)
        u = cc in ("jb", "jae", "ja", "jbe")
        e = E("bin", o, x, y)
        if u and x.t in (IN, SC) and (y.k == "num" or y.t in (IN, SC)): self.L.unsigned(self, x)
        return e

    def lcond(self, lo, hi, cc1, cc3):
        A = self.farptr(lo[0], hi[0], LO); B = self.farptr(lo[1], hi[1], LO); self.use(A); self.use(B)
        return E("bin", OPS[cc3], A, B)

    def tree(self, t, conds):
        if isinstance(t, int): return conds[t]
        if t[0] == "not": return self.neg(self.tree(t[1], conds))
        return E("bin", t[0], self.tree(t[1], conds), self.tree(t[2], conds))

    # ---- text --------------------------------------------------------------------
    def s(self, e, p=0):
        if e is None: return "?"
        k = e.k; a = e.a
        def par(x, q): return "(" + x + ")" if q < p else x
        if k == "num":
            n = a[0]
            if e.t.size == 2 and n >= 0x8000: n -= 0x10000
            r = str(n) if abs(n) < 10 or n % 10 == 0 or abs(n) < 100 else "%#x" % n if n >= 0 else str(n)
            return r + ("L" if e.t.size == 4 and n else "")
        if k == "chr": return a[0]
        if k in ("loc", "glb", "raw", "fn", "reg"): return a[0]
        if k == "null": return "NULL"
        if k == "str": return a[0]
        if k == "idx": return "%s[%s]" % (self.s(a[0], 15), self.s(a[1]))
        if k == "fld":
            if a[0].k == "star": return "%s->%s" % (self.s(a[0].a[0], 15), a[1])
            return "%s.%s" % (self.s(a[0], 15), a[1])
        if k == "star": return par("*" + self.s(a[0], 14), 14)
        if k == "addr": return par("&" + self.s(a[0], 14), 14)
        if k == "dec": return self.s(a[0], p)
        if k == "rawp":
            b = self.s(a[0], 15)
            if a[2]: b = "(%s + %s)" % (b, self.linstr(0, a[2]))
            return "%s->%s%x" % (b, a[3], a[1]) if a[1] >= 0 else "%s->%s_%x" % (b, a[3], -a[1])
        if k == "rawg": return "G%s[%s]" % (a[2], self.linstr(a[0], a[1]))
        if k == "lo": return "LO(%s)" % self.s(a[0])
        if k == "hi": return "HI(%s)" % self.s(a[0])
        if k == "sext": return par("(long)" + self.s(a[0], 14), 14)
        if k == "cast": return par("(%s)%s" % (a[0].name(), self.s(a[1], 14)), 14)
        if k == "bool": return self.s(a[0], p)
        if k == "pair": return "PAIR(%s, %s)" % (self.s(a[0]), self.s(a[1]))
        if k in ("ds", "ss", "seg", "fseg", "sa"): return "%s%s" % (k.upper(), list(a) if a else "")
        if k == "un": return par(a[0] + self.s(a[1], 14), 14)
        if k == "tern": return par("%s ? %s : %s" % (self.s(a[0], 4), self.s(a[1], 3), self.s(a[2], 3)), 3)
        if k == "post": return "%s%s" % (self.s(a[0], 15), a[1])
        if k == "asg":
            r = a[1]
            if r.k == "bin" and r.a[0] == "+" and r.a[1] == a[0] and isnum(r.a[2], 1) and False: return self.s(a[0]) + "++"
            v = self.s(r, 2)
            if a[0].t.size == 1 and r.k == "num" and 32 < r.a[0] < 127: v = "'%s'" % chr(r.a[0]).replace("'", "\\'")
            return par("%s = %s" % (self.s(a[0], 14), v), 2)
        if k == "asgop": return par("%s %s= %s" % (self.s(a[1], 14), a[0], self.s(a[2], 2)), 2)
        if k == "call": return "%s(%s)" % (self.s(a[0], 15), ", ".join(self.s(x, 2) for x in a[1]))
        if k == "bin":
            q = PREC[a[0]]; y = a[2]
            r = self.s(y, q + 1)
            if y.k == "num" and a[1].t.size == 1 and a[0] in ("==", "!=", "<", ">", "<=", ">=") and 32 < y.a[0] < 127: r = "'%s'" % chr(y.a[0]).replace("'", "\\'").replace("'\\'", "'\\\\'") if y.a[0] != 92 else "'\\\\'"
            return par("%s %s %s" % (self.s(a[1], q), a[0], r), q)
        return "<%s %s>" % (k, a)

    # ---- structure ----------------------------------------------------------------
    def lift(self):
        self.decl = {}
        for r, v in self.loc.items():
            if isinstance(r, int): self.decl[r] = v
        if self.proto:
            off = 6
            for n, t in zip(self.proto.names, self.proto.params):
                self.decl.setdefault(off, (n, t)); off += max(2, t.size)
        B = self.blocks(); self.B = B; self.find_switches(B)
        self.reduce(B)
        # evaluate
        for b in B:
            st = State(); b.st = self.run(b.code, st)
            if st.half: self.flush_half(st)
            b.cond = None
            if b.tree is not None: b.cond = self.tree(b.tree, st.conds)
            b.ret = None
            if b.cc in ("jmp", "fall") and b.to == self.ep:
                v = st.r.get("ax") if st.r.get("ax") is not None else st.r.get("al")
                if v is not None and not (v.k in ("call", "asg", "post", "lo") and b.cc == "fall"):
                    if self.L.proto(self.name) is None or self.L.proto(self.name).ret.size:
                        dx = st.r.get("dx")
                        if v.k == "lo" and v.a[0].t.size == 4 or (dx is not None and dx.k in ("hi", "ds")) : v = self.farptr(v, dx or E("reg", "dx"), self.proto.ret if self.proto else None)
                        elif dx is not None and isnum(dx) and isnum(v) and self.proto and self.proto.ret.size == 4: v = self.farptr(v, dx, self.proto.ret)
                        b.ret = self.use(v)
        self.labels = set(); self.out = []; self.at = {b.a: n for n, b in enumerate(B)}; self.at[self.ep] = len(B)
        body = self.region(0, len(B), None, None, 1)
        used = set(re.findall(r"goto (L\w+)", "\n".join(body)))
        body = [l for l in body if not re.match(r"L\w+:$", l) or l[:-1] in used]
        return self.tidy(body)

    def tidy(self, b):
        """while loops with a counter become for loops; single statements lose their braces"""
        ind = lambda l: len(l) - len(l.lstrip())
        k = 0
        while k < len(b):
            m = re.match(r"( *)while \((.*)\) \{$", b[k])
            if m and k:
                e = next(x for x in range(k + 1, len(b)) if b[x] == m[1] + "}")
                last = b[e - 1].strip(); q = re.match(r"(.+?)(\+\+|--|( [+-]= .+));$", last)
                if q and ind(b[e - 1]) == len(m[1]) + 4 and re.search(r"(?<!\w)" + re.escape(q[1]) + r"(?!\w)", m[2]) and not any("continue;" in x for x in b[k:e]):
                    f = re.match(r"%s(%s = .+);$" % (m[1], re.escape(q[1])), b[k - 1])
                    head = "%sfor (%s; %s; %s) {" % (m[1], f[1] if f else "", m[2], last[:-1])
                    if e - 1 == k + 1: b[k:e + 1] = [head[:-2] + ";"]
                    else: b[e - 1:e] = []; b[k] = head
                    if f: del b[k - 1]; k -= 1
            k += 1
        k = len(b) - 1
        while k >= 0:
            if b[k].endswith("{") and re.match(r" *(if|while|for|\} else)", b[k]) and k + 2 < len(b) + 0 and b[k + 2].startswith(" " * ind(b[k]) + "}") and b[k + 1].endswith(";") and ind(b[k + 1]) == ind(b[k]) + 4 \
               and (b[k + 2].strip() == "}"):
                b[k] = b[k][:-2]
                del b[k + 2]
            k -= 1
        return b

    def reduce(self, B):
        for b in B:
            b.tree = None
            if b.cc in NEG: b.n = 1; b.code.append(("flag", b.cc)); b.tree = 0; b.cc = "cond"
        def preds():
            p = collections.Counter()
            for b in B:
                if b.cc in ("jmp", "cond", "fall"): p[b.to] += 1
                if b.cc == "cond": p[b.next] += 1
            for b in B:
                if b.cc == "switch":
                    for _, t in b.cases: p[t] += 1
                    p[b.dflt] += 1
            return p
        def pure(code):
            try: st = self.run([c for c in code], State())
            except Exception: return False
            return st.half is None and not [s for s in st.out if not s.used]
        def shift(t, n): return t + n if isinstance(t, int) else ("not", shift(t[1], n)) if t[0] == "not" else (t[0], shift(t[1], n), shift(t[2], n))
        again = True
        while again:
            again = False; P = preds()
            for x in range(len(B) - 1):
                a, b = B[x], B[x + 1]
                # long comparison: high words, two jumps, low words
                if x + 2 < len(B) and a.cc == "cond" and b.cc == "cond" and len(b.code) == 1 and isinstance(b.code[0], tuple) and P[b.a] == 1:
                    c = B[x + 2]
                    if c.cc == "cond" and P[c.a] == 1 and a.code[-1][0] == "flag" and c.code[-1][0] == "flag" and c.tree == 0 and len(c.code) <= 6 and c.code[-1][1] in ("jb", "jbe", "ja", "jae", "je", "jne") \
                       and {a.code[-1][1], b.code[0][1]} & {"jl", "jg", "jb", "ja"} and a.code[-1][1] != "je":
                        a.code = a.code[:-1] + [("hold",)] + c.code[:-1] + [("lcmp", a.code[-1][1], c.code[-1][1])]
                        a.to, a.next = c.to, c.next; del B[x + 1:x + 3]; again = True; break
                # hi != ; lo != : equality of longs
                if a.cc == "cond" and b.cc == "cond" and P[b.a] == 1 and a.code[-1][0] == "flag" and b.code[-1][0] == "flag" and len(b.code) == 2 and a.code[-1][1] == "jne" and b.code[-1][1] in ("je", "jne") and not isinstance(a.code[-2], tuple) and a.code[-2].m == "cmp" and b.code[0].m == "cmp" \
                   and (a.to == b.to if b.code[-1][1] == "jne" else a.to == b.next) and self.adjacent(a.code[-2], b.code[0]):
                    a.code = a.code[:-1] + [("hold",), b.code[0], ("lcmp", "jne", b.code[-1][1])]; a.to, a.next = b.to, b.next; del B[x + 1]; again = True; break
                # short circuit
                if a.cc == "cond" and b.cc == "cond" and P[b.a] == 1 and a.next == b.a and pure(b.code):
                    tb = shift(b.tree, a.n)
                    if a.to == b.to: t = ("||", a.tree, tb)
                    elif a.to == b.next: t = ("&&", ("not", a.tree), tb)
                    else: continue
                    a.code += b.code; a.tree = t; a.n += b.n; a.to, a.next = b.to, b.next; del B[x + 1]; again = True; break
                # cond ? value : value
                if x + 3 < len(B) + 0 and a.cc == "cond":
                    t, f = B[x + 1], B[x + 2]; j = B[x + 3] if x + 3 < len(B) else None
                    if t.cc == "jmp" and f.cc == "fall" and a.to == f.a and t.to == f.to and P[t.a] == 1 and P[f.a] == 1 and j is not None and j.a == f.to and P[j.a] == 2 \
                       and pure(t.code) and pure(f.code) and (self.uses_ax(j.code) or (not j.code and j.cc == "jmp" and j.to == self.ep)) and t.code and f.code:
                        a.code += [("tern", ("not", a.tree), t.code, f.code)] + j.code
                        # flag numbers of j go after those of a
                        a.tree = None if j.tree is None else shift(j.tree, a.n); a.n = a.n + (j.n if j.tree is not None else 0)
                        a.cc, a.to, a.next = j.cc, j.to, j.next
                        if j.cc == "switch": a.cases, a.dflt, a.kind = j.cases, j.dflt, j.kind
                        del B[x + 1:x + 4]; again = True; break

    def adjacent(self, i, j):
        r = [re.findall(r"\[(.*?)\]", x.op) for x in (i, j)]
        def off(s): return sum((-1 if m[0] == "-" else 1) * int(m[1], 0) for m in re.findall(r"([+-]?) ?(0x[0-9a-f]+|\b\d+)", s))
        if not r[0] or not r[1]: return i.op.split(",")[0] != j.op.split(",")[0]
        return (off(r[0][0]) - off(r[1][0])) == 2

    def uses_ax(self, code):
        """is ax read before it is written?"""
        for i in code:
            if isinstance(i, tuple):
                if i[0] == "tern": return False
                continue
            o = i.op; a = [x.strip() for x in o.split(",")]
            if i.m in ("mov", "les", "lea") and a[0] in ("ax", "al") and not re.search(r"\ba[xl]\b", a[1] if len(a) > 1 else ""): return False
            if i.m == "xor" and o in ("ax, ax", "al, al"): return False
            if i.m in ("lcall", "call"): return False
            if re.search(r"\b[ad][xl]\b", o) or i.m in ("cdq", "cwde", "imul", "mul", "idiv", "div"): return True
            if i.m == "pop" and a[0] == "ax": return False
        return False

    def stmts(self, b, ind):
        r = []
        for s in b.st.out:
            if s.used: continue
            r.append("    " * ind + self.s(s.e) + ";")
        return r

    def jump(self, t, end, brk, cont, ind, ret=None, explicit=False):
        pad = "    " * ind
        if t == self.ep: return [pad + ("return %s;" % self.s(ret) if ret is not None else "return;")]
        if brk is not None and t == brk: return [pad + "break;"]
        if cont is not None and t in cont: return [pad + "continue;"]
        return [pad + "goto L%05x;" % t]

    def addr(self, n): return self.B[n].a if n < len(self.B) else self.ep

    def region(self, i, j, brk, cont, ind):
        """structured text of the blocks i..j-1"""
        out = []; B = self.B; pad = "    " * ind; endaddr = self.addr(j)
        while i < j:
            b = B[i]; out.append("L%05x:" % b.a)
            # do ... while: a later block jumps back to here
            back = [n for n in range(i, j) if B[n].cc == "cond" and B[n].to == b.a and (n, i) not in self.done_loops]
            if back and not getattr(b, "inloop", False):
                n = back[-1]; b.inloop = True; c = B[n]
                inner = self.region(i, n, self.addr(n + 1), (c.a,), ind + 1)
                out += [pad + "do {"] + inner + self.stmts(c, ind + 1) + [pad + "} while (%s);" % self.s(c.cond)]
                i = n + 1; continue
            fb = [n for n in range(i, j) if B[n].cc == "jmp" and B[n].to == b.a and n >= i]
            if fb and not getattr(b, "inloop", False):
                n = fb[-1]; b.inloop = True; B[n].cc = "fall"; B[n].to = self.addr(n + 1)
                out += [pad + "for (;;) {"] + self.region(i, n + 1, self.addr(n + 1), (b.a,), ind + 1) + [pad + "}"]; i = n + 1; continue
            sw = self.switch(i, j)
            if sw:
                e, cases, end = sw
                out += self.stmts(b, ind) + [pad + "switch (%s) {" % self.s(e)]
                tg = collections.OrderedDict()
                for v, t in cases: tg.setdefault(t, []).append(v)
                starts = sorted(t for t in tg if t != end)
                for q, t in enumerate(starts):
                    n1 = self.at.get(t); n2 = self.at.get(starts[q + 1]) if q + 1 < len(starts) else self.at.get(end)
                    for v in tg[t]: out.append(pad + ("default:" if v is None else "case %s:" % self.const(v, e)))
                    if n1 is None or n2 is None: out.append(pad + "    /* ?? %05x */" % t); continue
                    out += self.region(n1, n2, end, cont, ind + 1)
                out.append(pad + "}"); i = self.at.get(end, j); continue
            out += self.stmts(b, ind)
            if b.cc == "cond":
                n = self.at.get(b.to)
                if n is None or not i < n <= j:
                    out.append(pad + "if (%s)" % self.s(b.cond)); out += self.jump(b.to, endaddr, brk, cont, ind + 1); i += 1; continue
                last = B[n - 1]; m = None
                if last.cc == "jmp" and n - 1 > i: m = self.at.get(last.to)
                elif n - 1 == i: pass
                loopj = m is not None and (last.to == brk or (cont and last.to in cont))
                if m is not None and n < m <= j and not (loopj and False) and last.to != b.to and not (last.to == self.ep and last.ret is not None):
                    save = last.cc; last.cc = "fall"; keep = last.to; last.to = b.to
                    th = self.region(i + 1, n, brk, cont, ind + 1); last.cc = save; last.to = keep
                    el = self.region(n, m, brk, cont, ind + 1)
                    out += [pad + "if (%s) {" % self.s(self.neg(b.cond))] + th
                    e2 = [l for l in el if not re.match(r"L\w+:$", l)]
                    if e2 and e2[0].startswith("    " * (ind + 1) + "if (") and self.single(e2, ind + 1): 
                        e3 = [l[4:] if not re.match(r"L\w+:$", l) else l for l in el]; q = next(z for z, l in enumerate(e3) if not re.match(r"L\w+:$", l)); e3[q] = pad + "} else " + e3[q].lstrip(); out += e3[:]
                    else: out += [pad + "} else {"] + el + [pad + "}"]
                    i = m; continue
                th = self.region(i + 1, n, brk, cont, ind + 1)
                out += [pad + "if (%s) {" % self.s(self.neg(b.cond))] + th + [pad + "}"]; i = n; continue
            if b.cc == "jmp":
                # while: jump to the condition, which jumps back
                n = self.at.get(b.to)
                if n is not None and i < n < j + 1 and n < len(B) and B[n].cc in ("cond", "jmp") and B[n].to == self.addr(i + 1) and (n > i + 1 or B[n].to == B[n].a):
                    c = B[n]; self.done_loops.add((n, i + 1)); inc = []
                    if n > i + 1:
                        body = self.region(i + 1, n, self.addr(n + 1), (c.a, B[n - 1].a) if B[n - 1].cc == "fall" else (c.a,), ind + 1)
                    else: body = []
                    cs = [l.strip().rstrip(";") for l in self.stmts(c, 0)]
                    ct = "1" if c.cc == "jmp" else self.s(c.cond)
                    if cs: ct = ", ".join(cs + [ct])
                    out += [pad + "while (%s) {" % ct] + body + [pad + "}"] if body else [pad + "while (%s);" % ct]
                    i = n + 1; continue
                if b.to == endaddr and not (b.to == self.ep): i += 1; continue
                if b.to == self.ep or b.to != self.addr(i + 1): out += self.jump(b.to, endaddr, brk, cont, ind, b.ret)
                i += 1; continue
            if b.cc == "fall" and b.to == self.ep and b.ret is not None and i + 1 == len(B): out.append(pad + "/* ax = %s */" % self.s(b.ret))
            i += 1
        return out

    done_loops = None

    def single(self, ls, ind):
        """is this one if statement (with its else parts)?"""
        pad = "    " * ind
        return all(l.startswith(pad + " ") or l.startswith(pad + "}") for l in ls[1:]) and sum(1 for l in ls if l == pad + "}") == 1

    def const(self, v, e):
        if 32 < v < 127 and (e.t.size == 1 or getattr(self, "chars", False)): return "'%s'" % (chr(v) if v not in (39, 92) else "\\" + chr(v))
        return str(v if v < 0x8000 else v - 0x10000) if v < 100 else "%#x" % v

    def find_switches(self, B):
        """replace the dispatch code of every switch by one block with cc = "switch" """
        fr = self.im.frame_of(self.a) * 16; at = {b.a: n for n, b in enumerate(B)}; i = 0
        while i < len(B):
            b = B[i]; c = b.code; got = None
            if i + 1 < len(B) and b.cc in NEG and B[i + 1].cc == "ijmp" and B[i + 1].code[-1].a in self.tables and c and c[-1].m == "cmp":
                n = int(c[-1].op.split(",")[1], 0) + 1; tb = self.tables[B[i + 1].code[-1].a]
                got = [(q, fr + self.im.w(tb + 2 * q)) for q in range(n)], b.to, {i + 1}; b.kind = "table"
            elif i + 1 < len(B) and B[i + 1].code and B[i + 1].code[0].a in self.scans:
                q = i + 1; d = None
                while B[q].cc != "ijmp":
                    if B[q].cc == "jmp" : d = B[q].to
                    q += 1
                got = list(self.scans[B[i + 1].code[0].a]), d, set(range(i + 1, q + 1)); b.kind = "scan"
            elif b.cc in NEG and c and c[-1].m in ("cmp", "or"):
                reg = c[-1].op.split(",")[0]
                if reg in ("ax", "bx", "al") and b.cc in ("je", "jg", "ja"): 
                    todo = [(i, None)]; seen = set(); cases = []; d = set(); ok = True
                    while todo and ok:
                        n, v = todo.pop(0)
                        if n is None or n >= len(B): ok = False; break
                        if n in seen: continue
                        x = B[n]; k = x.code
                        if x.cc == "jmp" and not k: d.add(x.to); seen.add(n); continue
                        if x.cc not in NEG: ok = False; break
                        if x.cc == "ja" and n + 1 < len(B) and B[n + 1].cc == "ijmp" and B[n + 1].code[-1].a in self.tables and k and k[-1].m == "cmp" and (len(k) == 1 or (len(k) == 2 and k[0].m == "sub")):
                            tb = self.tables[B[n + 1].code[-1].a]; ba = int(k[0].op.split(",")[1], 0) if len(k) == 2 else 0; cn = int(k[-1].op.split(",")[1], 0) + 1
                            for q in range(cn):
                                t = fr + self.im.w(tb + 2 * q)
                                if t != x.to: cases.append((q + ba, t))
                            d.add(x.to); seen |= {n, n + 1}; continue
                        if k and (n == i or len(k) == 1):
                            k = k[-1]
                            if k.m == "or" and k.op == "%s, %s" % (reg, reg): v = 0
                            elif k.m == "cmp" and re.fullmatch(reg + r", -?(0x[0-9a-f]+|\d+)", k.op): v = int(k.op.split(",")[1], 0)
                            else: ok = False; break
                        elif k: ok = False; break
                        if v is None: ok = False; break
                        seen.add(n)
                        if x.cc == "je": cases.append((v, x.to)); todo.append((n + 1, v))
                        elif x.cc in ("jg", "ja"): todo += [(n + 1, v), (at.get(x.to), None)]
                        elif x.cc == "jne" and n != i: cases.append((v, x.next)); d.add(x.to)
                        else: ok = False
                    if ok and cases and len(d) == 1: got = cases, d.pop(), seen - {i}; b.kind = "chain"
            if got:
                b.cc = "switch"; b.cases, b.dflt, dead = got; b.to = b.next = None
                for q in sorted(dead, reverse=True): del B[q]
                at = {b.a: n for n, b in enumerate(B)}
            i += 1

    def switch(self, i, j):
        """(expression, [(value|None, target)], end address)"""
        B = self.B; b = B[i]
        if b.cc != "switch": return None
        cases = list(b.cases); dflt = b.dflt
        if b.kind == "table":
            e = b.st.flags[0]
            if e.k == "bin" and e.a[0] in ("-", "+") and isnum(e.a[2]):
                base = e.a[2].a[0] if e.a[0] == "-" else -e.a[2].a[0]; e = e.a[1]; cases = [(v + base, t) for v, t in cases]
            cases = [c for c in cases if c[1] != dflt]
        elif b.kind == "scan":
            x = b.st.out[-1].e if b.st.out else None; e = b.st.r.get("ax")
            if x is not None and x.k == "asg": e = x.a[1]; b.st.out.pop()
        else: e = b.st.flags[0]; self.use(e)
        ts = [t for _, t in cases] + [dflt]; hi = max(ts); n0 = i + 1; nh = self.at.get(hi)
        cnt = collections.Counter()
        for n in range(n0, min(j, len(B))):
            t = B[n]
            if t.cc == "jmp" and t.to >= hi and t.to != self.ep:
                cnt[t.to] += 1
                if n >= nh and t.to == self.addr(n + 1): break
        ends = [t for t in cnt if t >= hi and (self.at.get(t) or 0) <= j]
        end = min(ends) if ends else (hi if dflt == hi else self.addr(j))
        cases.sort(key=lambda c: c[1])
        return e, cases + ([(None, dflt)] if dflt != end else []), end


class Bl:
    def __init__(self, a): self.a = a; self.code = []; self.cc = None; self.to = None; self.next = None; self.n = 0


class State:
    def __init__(self): self.r = {}; self.s = []; self.out = []; self.flags = None; self.half = None; self.conds = []; self.hold = []; self.lasthi = None
    def clone(self):
        c = State(); c.r = dict(self.r); c.s = list(self.s); c.out = list(self.out); c.flags = self.flags; c.conds = list(self.conds); c.hold = list(self.hold); return c


class Lifter:
    def __init__(self):
        self.im = image.load("ducks"); self.F, self.G, self.R = M.names("ducks"); self.pr_end = {}
        for l in open(os.path.join(image.BUILD, "funcs_ducks.txt")): q = l.split("|"); self.pr_end[int(q[0], 16)] = int(q[1], 16)
        self.notes = {}; self.gnotes = {}; self.changed = False; self.rets = {}
        self.db = T.DB(); self.db.parse(T.LIB)
        for h in ("ducks.h",):
            p = os.path.join(image.ROOT, "src", h)
            if os.path.exists(p): self.db.parse(open(p, encoding="cp437").read())
        self.protos = self.db.funcs; self.locals = {}
        p = os.path.join(image.ROOT, "names", "locals.txt")
        if os.path.exists(p): self.read_locals(p)
        self.globals = []
        for off, n in sorted(self.G.items()):
            if n in self.db.vars: self.globals.append((off, n, self.db.vars[n]))
        d = self.im.data[self.im.dgbase:]; self.dd = d; self.fars = []
        for l in open(os.path.join(image.ROOT, "names", "ducks.txt")):
            q = l.strip().split("|")
            if q[0] == "X" and q[2] in self.db.vars: self.fars.append((int(q[1], 16), q[2], self.db.vars[q[2]]))

    def read_locals(self, p):
        """FUNCTION: -4 char *name; si int i; ...   (offset or register, then a C declaration)"""
        for l in open(p):
            l = l.split("#")[0].strip()
            if not l: continue
            fn, rest = l.split(":", 1); d = self.locals.setdefault(fn.strip(), {})
            for x in rest.split(";"):
                x = x.strip()
                if not x: continue
                k, decl = x.split(None, 1); n, t = self.db.declarator(decl)
                d[k if k.isalpha() else int(k, 0)] = (n, t)

    def global_at(self, off):
        for o, n, t in self.globals:
            if o <= off < o + t.size: return o, n, t

    def string(self, c):
        d = self.dd
        if not (0x21d6 <= c < 0x28fe) : return None
        if d[c - 1] != 0 and c != 0x21d6: return None
        e = d.index(b"\0", c); s = d[c:e]
        return '"' + "".join(chr(x) if 32 <= x < 127 and x not in (34, 92) else {10: "\\n", 13: "\\r", 34: '\\"', 92: "\\\\"}.get(x, "\\x%02x" % x) for x in s) + '"'

    def gnote(self, off, t):
        if off not in self.gnotes or self.gnotes[off].size < t.size: self.gnotes[off] = t; self.changed = True
    def want_ptr(self, f, p): pass
    def unsigned(self, f, x):
        if x.k == "loc" and x.a[1] not in f.decl and isinstance(x.a[1], int) and f.notes.get(x.a[1], IN) == IN: f.notes[x.a[1]] = UN

    def proto(self, name):
        p = self.protos.get(name) or self.protos.get(name.lstrip("_")) or self.protos.get(re.sub(r"^_+f", "", name))
        if p: return p
        a = next((a for a, n in self.F.items() if n == name), None)
        if a is None: return None
        ns = self.notes.get(a)
        if ns is None: return None
        ps = []; off = 6
        while off in ns and off < 0x30: ps.append(ns[off]); off += max(2, ns[off].size)
        return T.Proto(name, self.rets.get(a, IN), ps, [])

    def fn(self, a):
        f = Fn(self, a); f.done_loops = set(); return f, f.lift()

    def head(self, f):
        if f.proto: return f.proto.text()
        ns = f.notes; ps = []; off = 6
        while off in ns: ps.append("%s a%x" % (ns[off].name(), off) if ns[off].k != "ptr" else ns[off].name() + "a%x" % off); off += max(2, ns[off].size)
        return "%s(%s)" % (f.name, ", ".join(ps))


def main():
    al = "-a" in sys.argv; want = [x for x in sys.argv[1:] if x != "-a"]; L = Lifter()
    main_ = [a for a in sorted(L.F) if 0x4CA0 <= a < 0x14628]
    todo = main_ if al else [int(x, 16) if re.fullmatch(r"[01][0-9a-f]{4}", x) else next(a for a, n in L.F.items() if n == x) for x in want]
    for _ in range(3):                             # learn sizes of parameters and variables
        L.changed = False
        for a in main_:
            try: L.fn(a)
            except Exception: pass
        if not L.changed: break
    for a in todo:
        try:
            f, body = L.fn(a)
            print("/* %05x %d */ %s\n{" % (a, f.end - a, L.head(f)))
            lv = [(o, n, t) for o, (n, t) in f.decl.items() if o < 0]
            for o, n, t in sorted(lv, key=lambda x: -x[0]): print("    %s;" % t.decl(n))
            for r in f.regvar: 
                if r in f.loc: print("    %s;" % f.loc[r][1].decl(f.loc[r][0]))
            print("\n".join(l for l in body)); print("}\n")
        except Exception as x:
            import traceback; print("/* %05x %s: %r */" % (a, L.F[a], x)); traceback.print_exc(limit=-2, file=sys.stdout)


if __name__ == "__main__": main()
