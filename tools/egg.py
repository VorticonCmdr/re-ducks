#!/usr/bin/env python3
"""Read the data files of Ducks. Formats: docs/formats.md.

    egg.py [FILE]             check all blocks of an EGG file (default game/Eggs/Main.egg)
    egg.py FILE K N           show block K (a letter) number N; pictures become a PPM on stdout
    egg.py -settings FILE     settings.dat
    egg.py -save FILE         GAME-n.SG

Every block must end exactly where the next one starts; that is the test of the notes.
"""
import os, struct, sys, zlib
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


class R:
    def __init__(self, d, at=0): self.d, self.p = d, at
    def b(self):
        if self.p >= len(self.d): raise ValueError("block too short")
        self.p += 1; return self.d[self.p - 1]
    def w(self): return self.b() << 8 | self.b()
    def raw(self, n):
        if self.p + n > len(self.d): raise ValueError("block too short")
        self.p += n; return self.d[self.p - n:self.p]
    def s(self): return bytes((c - 1) & 255 for c in self.raw(self.w())).decode("cp437")


def index(d):
    r = R(d); n = r.w(); t = []
    for _ in range(n): t.append((chr(r.b()), r.w(), struct.unpack("<I", r.raw(4))[0] + n * 7 + 2))
    ends = sorted(o for _, _, o in t) + [len(d)]
    return [(k, m, o, ends[ends.index(o) + 1]) for k, m, o in t]


def picture(r):
    w, h, n = r.w(), r.w(), r.b(); pal = r.raw(n * 3); px = bytearray(); left = 0; high = None
    for _ in range(w * h):
        if not left: own = r.raw(16); left = r.w(); high = None
        left = (left - 1) & 0xFFFF
        if high is None: c = r.b(); px.append(own[c & 15]); high = c >> 4
        else: px.append(own[high]); high = None
    if not left and len(r.d) - r.p == 18: r.raw(18)                # one more run header; the game never reads it
    return dict(width=w, height=h, palette=pal, pixels=bytes(px))


def anim(r):
    fr = []
    for _ in range(r.w()):
        w, h = r.b(), r.b(); ox, oy = r.b(), r.b(); fr.append((w, h, ox, oy, zlib.crc32(r.raw(w * h))))
    n, first = r.b(), r.b()
    return dict(frames=fr, colors=n, first_color=first, palette=r.raw(n * 3))


def font(r):
    out = []
    for _ in range(r.b()):
        w, h = r.b(), r.b(); cs = bytearray()
        while True:
            c = r.b()
            if not c: break
            cs.append(c)
        out.append((w, h, cs.decode("cp437"), zlib.crc32(r.raw(w * h))))
    return out


def level(r):
    v = dict(tiles=r.b(), hole_anim=r.b()); w, h = r.b(), r.b(); v["map"] = [list(r.raw(w)) for _ in range(h)]
    v["background"] = r.b(); v["tools"] = list(r.raw(r.b()))
    v["things"] = [(r.w(), r.w(), r.b()) for _ in range(r.b())]
    v["ducks"] = [(r.w(), r.w()) for _ in range(r.b())]
    v["leader"] = r.b(); v["name"] = r.s(); v["flags"] = list(r.raw(7)); v["back_speed"] = r.b(); v["time_unit"] = r.w()
    v["direction"] = r.b() - 1; v["music"] = r.b(); v["ambient"] = list(r.raw(r.b()))
    v["solids"] = [(r.b(), r.w(), r.w()) for _ in range(r.b())]
    v["bonus_level"] = r.b(); v["tint"] = list(r.raw(4))
    return v


def demo(r):
    v = dict(info=r.s(), name=r.s(), seed=r.b(), level=r.b())
    v["drops"] = [(r.w(), r.w(), r.w()) for _ in range(r.b())]                  # x, y, frame
    v["tools"] = [(r.b(), r.w()) for _ in range(r.b())]
    v["moves"] = [(r.b(), r.w()) for _ in range(r.b())]
    return v


def info(r, n):
    if n == 255: return dict(kind=r.b() - 48)
    v = dict(version=r.b(), free_levels=r.b()); e, h = r.b(), r.b(); part = lambda: (r.s(), r.b(), r.b())
    v["episodes"] = [part() for _ in range(e)]; v["title"] = r.s(); v["author"] = r.s()
    v["primary"] = r.b(); v["id"] = r.s(); v["help"] = [part() for _ in range(h)]; v["demos"] = r.b()
    return v


def actions(r):
    out = []
    for _ in range(r.w()):
        out.append(dict(frames=[r.w() for _ in range(r.w())], reach=r.b(), fall=r.b(), name=r.b(), traits=r.b(), next=r.w()))
    return out


def block(k, n, r):
    if k in "ABJMQTW": return picture(r)
    if k in "DEHY": return [r.s() for _ in range(r.b())]
    if k == "X": s = r.w(); return dict(samples=s, crc=zlib.crc32(r.raw(s)))
    return {"S": anim, "C": anim, "F": font, "L": level, "R": demo, "G": actions}[k](r) if k != "Z" else info(r, n)


def settings(r):
    v = dict(mark=r.b()); assert v["mark"] == 33 and r.b() == 0, "old format"
    v["options"] = list(r.raw(6)); v["buttons"] = list(r.raw(3)); v["levels"] = list(r.raw(3)); v["registered"] = r.b()
    if v["registered"]: v["owner"] = r.s(); v["code + 1"] = "(%d)" % r.w()
    v["scores"] = [(r.w(), r.s(), r.w()) for _ in range(10)]
    return v


def saved(r):
    t = bytearray()
    while True:
        c = r.b()
        if not c: break
        t.append(c)
    v = dict(title=t.decode(), name=r.s(), egg_id=r.s(), egg_name=r.s(), game=r.w(), score=r.w(), next_life=r.w(), level=r.b(), lives=r.b(), new_level=r.b())
    if "2" in v["title"]: v["return_level"] = r.b()
    return v


def show(v):
    if isinstance(v, dict):
        for a, b in v.items(): print("%-13s %s" % (a, b))
    else:
        for x in v: print(x)


def main(a):
    if a and a[0] in ("-settings", "-save"):
        r = R(open(a[1], "rb").read()); show((settings if a[0] == "-settings" else saved)(r))
        print("%d of %d bytes read" % (r.p, len(r.d))); return r.p != len(r.d)
    d = open(a[0] if a else os.path.join(ROOT, "game", "Eggs", "Main.egg"), "rb").read(); t = index(d)
    if len(a) == 3:
        k, n, o, e = next(x for x in t if x[:2] == (a[1], int(a[2]))); v = block(k, n, R(d[o:e]))
        if isinstance(v, dict) and "pixels" in v:
            pal = v["palette"].ljust(768, b"\0"); sys.stdout.buffer.write(b"P6 %d %d 255\n" % (v["width"], v["height"]) + b"".join(pal[c * 3:c * 3 + 3] for c in v["pixels"]))
        else: show(v)
        return 0
    bad = 0; kinds = {}
    for k, n, o, e in t:
        r = R(d[o:e]); why = None
        try:
            block(k, n, r)
            if r.p != e - o: why = "%d of %d bytes read" % (r.p, e - o)
        except (ValueError, KeyError) as x: why = repr(x)
        c = kinds.setdefault(k, [0, 0, 0]); c[0] += 1; c[1] += e - o; c[2] += why is None
        if why: bad += 1; print("BAD %s %d at %x: %s" % (k, n, o, why))
    for k, c in sorted(kinds.items()): print("%s %4d blocks %8d bytes, %d read exactly" % (k, *c))
    print("%d of %d blocks read exactly" % (len(t) - bad, len(t)))
    return bad != 0


if __name__ == "__main__": sys.exit(main(sys.argv[1:]))
