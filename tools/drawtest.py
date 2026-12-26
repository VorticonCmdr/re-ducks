#!/usr/bin/env python3
"""Call the original's loading and drawing functions and write down the results for the port.

    .venv/bin/python tools/drawtest.py [-check]

Writes web/traces/{blocks,pictures,texts,draw,drawwide}.txt.gz. Each line of `draw` is a call with its
arguments and the checksum of what it drew into; the port repeats the calls in the same order.
`blocks` comes from tools/egg.py: where every block ends, and a checksum of what is in it.
"""
import gzip, os, random, struct, sys, zlib
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import egg, oracle
from oracle import DG, D

EGG = open(os.path.join(oracle.ROOT, "game", "Eggs", "Main.egg"), "rb").read()
SCR = 0x0C00                    # free memory for arguments: segment
crc = lambda b: "%08x" % zlib.crc32(bytes(b))
ref = lambda name, off=0: (D[name] + off, DG)
ALL = 255


class Test:
    def __init__(self, wide):
        self.m = oracle.start(None, wide); self.out = []; self.wide = wide; self.colors("base_palette")

    def colors(self, name): self.m.u.mem_write(DG * 16 + D["colors"], struct.pack("<HH", *ref(name)))
    def put(self, off, data): self.m.u.mem_write(SCR * 16 + off, bytes(data)); return off, SCR
    def text(self, s): return self.put(0x200, s.encode("cp437") + b"\0")
    def view(self, name): return list(self.m.get(name, "6h4H"))

    def image(self, at):
        """Pixels of an Image"""
        a = at[1] * 16 + at[0]; o, s = struct.unpack("<HH", self.m.mem(a, 4)); w, h = struct.unpack("<HH", self.m.mem(a + 12, 4)); out = b""
        for y in range(h):
            ro, rs = struct.unpack("<HH", self.m.mem(s * 16 + o + 4 * y, 4)); out += self.m.mem(rs * 16 + ro, w)
        return w, h, out

    def planes(self, f, *a):
        for p in range(4): self.m.call("select_plane", p); self.m.call(f, *a)

    def note(self, what, result, *args): self.out.append(" ".join(map(str, (what, *args))) + " = " + result)
    def page(self): return crc(self.m.page()[2])


def flat(v):
    """Everything of a block in one row of bytes: numbers with 4 bytes, lists with their length first"""
    if isinstance(v, int): return struct.pack("<I", v & 0xFFFFFFFF)
    if isinstance(v, bytes): return flat(len(v)) + v
    if isinstance(v, str): return flat(v.encode("cp437"))
    if isinstance(v, dict): return b"".join(map(flat, v.values()))
    if isinstance(v, tuple): return b"".join(map(flat, v))
    return flat(len(v)) + b"".join(map(flat, v))


def blocks():
    out = []
    for k, n, o, e in egg.index(EGG):
        r = egg.R(EGG[o:e]); v = egg.block(k, n, r); assert r.p == e - o
        out.append("%s %d %d %d %s" % (k, n, o, e, crc(flat(v))))
    return out


def pictures(part):
    """load_image for every picture, with changing colours"""
    t = Test(0); m = t.m; R = random.Random(1)
    for i, (k, n, o, e) in enumerate(x for x in egg.index(EGG) if x[0] in "ABJMQTW"):
        room = 256 - EGG[o + 4]; color, shift = R.choice([c for c in (0, 16, 64, 80, 128) if c <= room]), R.randrange(2)
        if i % 8 != part: continue
        m.u.mem_write(DG * 16 + D["base_palette"], bytes(768))
        assert m.call("load_image", *ref("background"), ord(k), n, color, shift, ALL, 1)
        w, h, px = t.image(ref("background")); m.call("free_image", *ref("background"))
        t.note("image", "%d %d %s %s" % (w, h, crc(px), crc(m.mem(DG * 16 + D["base_palette"], 768))), k, n, color, shift)
    return t.out


def texts(_):
    """Every text page, broken into lines on a plain picture. Looking for the end of a line, the original runs on
    behind the string until it meets a space (32) anywhere in memory, and hangs if there is none. In the game
    earlier pictures have left some; here a picture full of 32 does it."""
    t = Test(0); m = t.m; m.u.mem_write(SCR * 16, bytes(12) + struct.pack("<HH", 320, 200)); image = (0, SCR); m.call("create_image", *image, 0, 0, 0, 1)
    m.u.mem_write(SCR * 16 + 0x100, bytes(12) + struct.pack("<HH", 320, 200)); old = (0x100, SCR)
    m.call("create_image", *old, 0, 0, 0, 1); m.call("fill_image", *old, 32); m.call("free_image", *old)
    for k, n, o, e in egg.index(EGG):
        if k in "DEHY" and n not in (251, 253, 254, 255):             # those are lists, not pages
            for width in (310, 270, 250):
                color = n % 5; m.call("fill_image", *image, 32); m.call("draw_text_block", *image, ord(k), n, color, width, ALL)
                t.note("text", crc(t.image(image)[2]) + " %d" % m.get("text_colors", "B", 1), k, n, color, width)
    return t.out


def draw(wide):
    t = Test(wide); m = t.m; R = random.Random(2 + wide); W, H = (360, 240) if wide else (320, 200); note = t.note
    m.set("levels", 16, "B", 2)
    count = m.get("sprites"); o, s = m.get("sprites", "HH", 2)
    size = [struct.unpack("<hh", m.mem(s * 16 + o + 14 * i, 4)) for i in range(count)]
    # a world of 480 x 300 with everything in it: pictures over solid ground, later holes
    m.u.mem_write(DG * 16 + D["world"], bytes(22)); m.set("world", 480, "H", 12); m.set("world", 300, "H", 14)
    m.call("create_image", *ref("world"), 1, 1, 10, 1)
    world = lambda: crc(t.image(ref("world"))[2])
    note("world", world(), 480, 300)

    def background(n): m.call("load_background", n, ALL); note("background", crc(m.mem(DG * 16 + D["flash_palette"], 48)), n)
    for n, row in ((1, 0), (0, 40), (44, 230)): m.call("load_part", *ref("world"), 77, n, 128, row, ALL); note("part", world(), n, 128, row)
    background(1)
    back = [n for k, n, *_ in egg.index(EGG) if k == "B"]
    m.call("load_image", *t.put(0, bytes(22)), 77, 7, 0, 1, ALL, 1); image = (0, SCR); note("picture", crc(t.image(image)[2]), 7)
    m.u.mem_write(SCR * 16 + 0x100, bytes(12) + struct.pack("<HH", 316, 15)); strip = (0x100, SCR)
    m.call("create_image", *strip, 0, 0, 0, 1); m.call("load_anim", 1, 83, *ref("big_font"), ALL)
    words = ["QUIT? REALLY?", "HEY - ONLY KIDDING", "10 DUCKS", "Level 27: up, up.", "abc xyz", "'99 / 3_4`"]
    views = {}
    for name in ("panel_view", "center_view", "full_view"): views[name] = t.view(name)

    def look():                                              # part of the world on the screen
        left = 0 if R.random() < .7 else R.randrange(4, 41, 4) + (0 if wide else R.randrange(4)); top = R.choice((0, 0, 10))
        m.call("set_view", *ref("game_view"), top, H - 40 - top, left, W - left)
        x, y = R.randrange(480 - (W - 2 * left) + 1), R.randrange(300 - (H - 40 - 2 * top) + 1)
        m.set("game_view", x, "l", 12); m.set("game_view", y, "l", 16); views["game_view"] = t.view("game_view"); return top, left, x, y

    def sprite(border):
        n = R.randrange(count); w, h = size[n]; f = o + 14 * n; ox, oy = struct.unpack("<hh", m.mem(s * 16 + f + 4, 4))
        return n, (f, s), R.randrange(border, 480 - w - border) + ox, R.randrange(border, 300 - h - border) + oy
    for i in range(1200):
        k = R.choices(("frame", "outline", "world", "full", "image", "overlay", "pattern", "number", "counter", "paste", "shaded", "edge", "cut", "text",
                       "big", "box", "swap", "clear", "background", "tint", "fade", "merge"),
                      (30, 15, 12, 3, 3, 6, 4, 5, 3, 10, 4, 5, 10, 8, 4, 2, 6, 1, 2, 3, 6, 2))[0]
        if k in ("frame", "outline"):
            v = R.choice(list(views)); n = R.randrange(count); vh = views[v][5]; shade = R.choice((0, 144))
            near = lambda end: R.choice((R.randrange(-30, end + 30), R.randrange(-6, 12), end + R.randrange(-12, 16)))   # often at an edge
            x, y = near(views[v][4]), near(vh)
            num = t.put(0x180, struct.pack("<H", n))
            if k == "outline" and R.randrange(2): t.planes("draw_image", *image, *views["center_view"], 0); note("image", t.page(), 0)   # not on black
            if k == "frame": t.planes("draw_frame", *num, x, y, -1 if y < 0 else 0, *ref("sprites"), *ref(v), shade)
            else: t.planes("draw_outline", *num, x, y, *ref("sprites"), *ref(v))
            note(k, t.page(), n, x, y, v[0], shade)
        elif k == "world":
            a = look(); waves = R.randrange(2); sp = R.choice((1, 7)); mx, my = m.get("back_mask_x"), m.get("back_mask_y"); bx, by, ws = R.randrange(256) & mx, R.randrange(256) & my, R.randrange(256)
            for name, x in (("back_x", bx), ("back_y", by), ("wave_start", ws), ("wave_speed", sp)): m.set(name, x, "B")
            m.set("flags", waves, "h", 4); t.planes("draw_world", a[2], a[3]); note(k, t.page(), *a, bx, by, ws, sp, waves)
        elif k == "full": t.planes("draw_full"); note(k, t.page())
        elif k == "image": row = 0; t.planes("draw_image", *image, *views["center_view"], row); note(k, t.page(), row)
        elif k == "overlay":
            word = R.choice(words); y, x = R.randrange(H - 15), R.randrange(4, 9) if not wide else R.choice((4, 24)); w = R.randrange(20, 300)
            m.call("fill_image", *strip, 0); m.call("draw_text", *strip, *t.text(word), 0, 0); m.call("set_view", *t.put(0x190, bytes(20)), y, y + 15, x, x + w)
            t.planes("draw_overlay", *strip, *struct.unpack("<10H", m.mem(SCR * 16 + 0x190, 20)), 0); note(k, t.page(), y, x, w, word.encode().hex())
        elif k == "pattern": sp, mask = R.randrange(256), R.choice((15, 63, 127)); t.planes("draw_pattern", *image, *views["center_view"], sp, mask); note(k, t.page(), sp, mask)
        elif k == "number": n, x = R.randrange(32768), R.randrange(100, 240); t.planes("draw_number", n, x, 34, *ref("panel_view"), 144, 6); note(k, t.page(), n, x)
        elif k == "counter": n, x = R.randrange(32768), R.randrange(100, 240); t.planes("draw_counter", n, 5, x, 34); note(k, t.page(), n, x)
        elif k in ("paste", "shaded", "edge", "cut"):
            n, f, x, y = sprite(1 if k == "edge" else -8)
            if k == "paste": m.call("paste_frame", x, y, *f, *ref("world"))
            if k == "shaded": m.call("paste_shaded", x, y, *f, *ref("world"), 16)
            if k == "edge": m.call("paste_outline", x, y, *f, *ref("world"))
            if k == "cut": m.call("cut_out", x, y, n)
            note(k, world(), n, x, y)
        elif k == "text":
            word = R.choice(words); c, d = R.randrange(256), R.randrange(256); m.set("text_colors", c, "B", 1); m.set("text_colors", d, "B", 2); x, y = R.randrange(20, 300), R.randrange(5, 280)
            m.call("draw_text", *ref("world"), *t.text(word), x, y); wd = m.call("text_width", *t.text(word)); note(k, world() + " %d" % wd, c, d, x, y, word.encode().hex())
        elif k == "big":
            word = R.choice(words); y, sh, ti = R.randrange(20, 290), R.randrange(4), R.randrange(1, 31)
            m.call("draw_big_text", *t.text(word), *ref("big_font"), y, *ref("world"), sh, ti); note(k, world(), y, sh, ti, word.encode().hex())
        elif k == "box": a = R.randrange(200), R.randrange(150), R.randrange(200, 480), R.randrange(150, 300); c = R.choice((0, 0, 7)); m.call("fill_box", *a, *ref("world"), c); note(k, world(), *a, c)
        elif k == "swap":
            a, b = m.get("page_shown", "H"), m.get("page_drawn", "H"); m.set("page_shown", b, "H"); m.set("page_drawn", a, "H"); note(k, t.page())
        elif k == "clear": m.call("clear_screen"); note(k, t.page())
        elif k == "background": m.call("free_image", *ref("background")); background(R.choice(back))
        elif k == "merge": y = R.choice((0, 60)); m.call("merge_image", *image, *ref("world"), y); note(k, world(), y)
        elif k == "tint":
            v = [R.randrange(256) for _ in range(4)]; f4, f5 = R.randrange(2), R.randrange(2); m.set("tint_amount", v[0] / 256, "f")
            for i in range(3): m.set("tint", v[i + 1] / 256, "f", 4 * i)
            m.set("flags", f4, "h", 8); m.set("flags", f5, "h", 10); keep = m.get("text_colors", "BB", 1); m.call("tint_palette"); t.colors("base_palette"); m.set("text_colors", keep[0], "B", 1); m.set("text_colors", keep[1], "B", 2)
            note(k, crc(m.mem(DG * 16 + D["tinted_palette"], 768)), *v, f4, f5)
        elif k == "fade":
            t.colors(R.choice(("base_palette", "tinted_palette"))); which = m.get("colors", "H") == D["tinted_palette"]
            b, a, d, fr, bl, ft, fl = R.randrange(32), R.randrange(16), R.choice((-1, 0, 1)), R.choice((0, 16)), R.randrange(2), R.choice((0, 0, 3)), R.randrange(2)
            m.set("levels", b, "B", 2); m.call("adjust_palette"); m.call("init_flash"); m.call("srand", i)
            for name, x, f in (("fade", a, "h"), ("fade_dir", d, "b"), ("fade_from", fr, "h"), ("blinking", bl, "h"), ("flash_time", ft, "h"), ("flashing", fl, "h"), ("back_dx", 3, "B"), ("back_dy", 255, "B")): m.set(name, x, f)
            res = []
            for _ in range(4):
                m.call("update_colors", 0)
                res.append(crc(m.dac) + ",".join(str(m.get(n, f)) for n, f in (("fade", "h"), ("fade_dir", "b"), ("flash_time", "h"), ("back_x", "B"), ("back_y", "B"), ("wave_start", "B"), ("walk_frame", "B"))))
            note(k, "/".join(res), int(which), b, a, d, fr, bl, ft, fl, i); t.colors("base_palette"); m.set("levels", 16, "B", 2)
    return t.out


JOBS = [("draw", draw, 0), ("drawwide", draw, 1), ("texts", texts, 0)] + [("pictures", pictures, i) for i in range(8)]


def run(job):
    try: return job[0], job[1](job[2])
    except Exception as x: raise RuntimeError("%s: %r" % (job[0], x)) from None    # an error that can travel between processes


def main(check):
    res = {"blocks": blocks()}; bad = 0
    with ProcessPoolExecutor(max_workers=8) as pool:
        for name, lines in pool.map(run, JOBS): res.setdefault(name, []).extend(lines)
    for name, lines in res.items():
        p = os.path.join(oracle.ROOT, "web", "traces", name + ".txt.gz"); d = ("\n".join(lines) + "\n").encode()
        if check: ok = gzip.open(p).read() == d; bad += not ok; print(name, "same" if ok else "DIFFERENT")
        else: open(p, "wb").write(gzip.compress(d, 9, mtime=0)); print(name, len(lines), "lines")
    return bad


if __name__ == "__main__": sys.exit(main("-check" in sys.argv) != 0)
