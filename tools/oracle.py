#!/usr/bin/env python3
"""Run the original Ducks in an emulator and write down what it does at every flip_page().

    .venv/bin/python tools/oracle.py demo N [-wide] [-ppm TICK FILE]
    .venv/bin/python tools/oracle.py main FLIPS [-wide] [-ppm FLIP FILE] [FLIP:INPUT ...]

    .venv/bin/python tools/oracle.py play LEVEL SEED FLIPS [-wide] [FLIP:INPUT ...]
    .venv/bin/python tools/oracle.py session NAME                # a script of tools/sessions.py
    .venv/bin/python tools/oracle.py traces [-check] [NAME ...]  # all reference traces in web/traces

`play` plays a level with the given input, or random but repeatable input; the first line of its output is that input.
`demo` calls the functions of the game for one rolling demo. `main` runs main() itself after the
start-up texts. INPUT arrives at that flip: a number is a key (256 + scan code for special
keys), dX,Y moves the mouse, pB and rB press and release button B.

Needs build/ (tools/unpack.py). The program is the unpacked original, untouched. Replaced are only
delay() (returns at once) and random_seed() (returns SEED). DOS, BIOS, mouse and VGA are imitated
as far as the game uses them. Sound is skipped with ESC, but calls of play_sample are recorded.
"""
import gzip, os, random, struct, sys, zlib
from concurrent.futures import ProcessPoolExecutor
from unicorn import *
from unicorn.x86_const import *

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BASE = 0x1010                   # segment of the load image
DG = BASE + 0x1895              # DGROUP
STOP = 0x0F000                  # calls from outside return to here
SEED = 1234
F, D = {}, {}
for line in open(os.path.join(ROOT, "names", "ducks.txt")):
    p = line.strip().split("|")
    if p[0] == "F": F[p[2]] = int(p[1], 16)
    if p[0] == "D": D[p[2]] = int(p[1], 16)
LIBRARY = {"srand": 0x146C, "rand": 0x147D, "delay": 0x223E}
LISTS = ("ducks", "extras", "tools", "dropped", "pointer", "signs")
AX, BX, CX, DX, SP = UC_X86_REG_AX, UC_X86_REG_BX, UC_X86_REG_CX, UC_X86_REG_DX, UC_X86_REG_SP
SI, DI, BP = UC_X86_REG_SI, UC_X86_REG_DI, UC_X86_REG_BP
CS, IP, SS, DS, ES, FL = UC_X86_REG_CS, UC_X86_REG_IP, UC_X86_REG_SS, UC_X86_REG_DS, UC_X86_REG_ES, UC_X86_REG_EFLAGS


def ranges(names): return [(F[n], min(x for x in F.values() if x > F[n])) for n in names]


class Halt(Exception): pass


class Machine:
    def __init__(self, on_flip=None, files=None):
        self.on_flip = on_flip; self.error = None; self.why = None; self.stops = set()
        self.keys = [27]; self.motion = [0, 0]; self.down = [0] * 3; self.up = [0] * 3
        self.sounds = []; self.heard = []; self.text = []; self.flips = 0; self.freed = 0
        self.files = {n: bytearray(d) for n, d in (files or {}).items()}; self.open = {}; self.written = set(); self.seed = SEED; self.vga = [bytearray(65536) for _ in range(4)]
        self.mask = 1; self.seq = 0; self.dac = bytearray(768); self.at = 0; self.crt = 0; self.status = 0; self.pit = 0
        u = self.u = Uc(UC_ARCH_X86, UC_MODE_16); u.mem_map(0, 0x110000)
        d = bytearray(open(os.path.join(ROOT, "build", "ducks.bin"), "rb").read())
        for l in open(os.path.join(ROOT, "build", "ducks.rel")):
            r = int(l, 16); struct.pack_into("<H", d, r, struct.unpack_from("<H", d, r)[0] + BASE)
        u.mem_write(BASE * 16, bytes(d))
        for n in range(256): u.mem_write(n * 4, struct.pack("<HH", n, 0xF100))
        u.mem_write(0xF1000, b"\xcf" * 256)                       # every default handler: iret
        u.mem_write(0x449, b"\x03" + struct.pack("<H", 80)); u.mem_write(0x484, b"\x18\x10")
        psp = BASE - 0x10; env = 0x800
        u.mem_write(psp * 16, b"\xcd\x20\x00\xa0"); u.mem_write(psp * 16 + 0x2C, struct.pack("<H", env))
        u.mem_write(psp * 16 + 0x80, b"\0\r")
        u.mem_write(env * 16, b"PATH=C:\\\0\0\x01\0C:\\DUCKS.EXE\0")
        exe = open(os.path.join(ROOT, "build", "DUCKSU.EXE"), "rb").read(28); h = struct.unpack("<14H", exe)
        for r, v in ((CS, BASE + h[11]), (IP, h[10]), (SS, BASE + h[7]), (SP, h[8]), (DS, psp), (ES, psp)): u.reg_write(r, v)
        u.hook_add(UC_HOOK_INTR, self.guard(self.interrupt))
        u.hook_add(UC_HOOK_INSN, self.guard(self.port_in), aux1=UC_X86_INS_IN)
        u.hook_add(UC_HOOK_INSN, self.guard(self.port_out), aux1=UC_X86_INS_OUT)
        self.hook(LIBRARY["delay"], lambda: self.ret(0))                    # delay
        self.hook(F["random_seed"], lambda: self.ret(self.seed))
        self.hook(F["flip_page"], self.flip)
        hear = self.heard.append; ONE = lambda i: self.arg(i) & 255
        self.hook(F["play_sample"], lambda: (self.sounds.append((self.arg(0), self.arg(1))), hear("%d:%d" % self.sounds[-1])))
        self.hook(F["loop_sample"], lambda: hear("L%d:%d:%d" % (self.arg(0), self.arg(1), ONE(2))))
        self.hook(F["load_ambient"], lambda: hear("A%d:%d" % (self.arg(0), self.arg(1))))
        self.hook(F["set_sampling_rate"], lambda: hear("H%d" % self.arg(0)))
        for f, x in ("stop_loop", "S"), ("free_samples", "F"), ("play_ambient", "W"): self.hook(F[f], lambda x=x: hear(x))
        self.hook(F["fatal_error"], self.fatal)
        u.hook_add(UC_HOOK_CODE, lambda *a: self.stop("return"), begin=STOP, end=STOP)

    # -- plumbing
    def guard(self, f):
        def g(u, *a):
            try: return f(*a)
            except Exception as x:
                self.error = self.error or x; u.emu_stop(); return 0
        return g

    def hook(self, image, f):
        a = BASE * 16 + image
        self.u.hook_add(UC_HOOK_CODE, self.guard(lambda at, size, _: f()), begin=a, end=a)

    def stop(self, why): self.why = why; self.u.emu_stop()
    def r(self, x): return self.u.reg_read(x)
    def w(self, x, v): self.u.reg_write(x, v & 0xFFFF)
    def mem(self, a, n): return bytes(self.u.mem_read(a, n))
    def word(self, a): return struct.unpack("<H", self.u.mem_read(a, 2))[0]
    def arg(self, i): return self.word(self.r(SS) * 16 + self.r(SP) + 4 + 2 * i)

    def ret(self, ax, dx=0):
        sp = self.r(SP); ip, cs = struct.unpack("<HH", self.mem(self.r(SS) * 16 + sp, 4))
        self.w(AX, ax); self.w(DX, dx); self.w(SP, sp + 4); self.w(CS, cs); self.w(IP, ip)

    def carry(self, on): f = self.r(FL); self.u.reg_write(FL, f | 1 if on else f & ~1)

    def cstr(self, a):
        s = self.mem(a, 128); return s[:s.index(0)].decode("cp437")

    def fatal(self):
        a = [self.arg(i) for i in range(4)]
        raise Halt("fatal_error: %s (%s)" % (self.cstr(a[1] * 16 + a[0]), self.cstr(a[3] * 16 + a[2]) if a[3] else ""))

    # -- running
    def go(self, limit=0):
        self.why = None
        self.u.emu_start(self.r(CS) * 16 + self.r(IP), 0x10FFFF, timeout=900 * 10**6, count=limit)
        if self.error: raise self.error
        if not self.why: raise Halt("no end after 15 minutes, at %04x:%04x" % (self.r(CS) - BASE, self.r(IP)))
        return self.why

    def run_to(self, name):
        """Run until the function is entered"""
        done = [0]

        def hit(*_):
            if not done[0]: done[0] = 1; self.stop(name)
        a = BASE * 16 + F[name]; h = self.u.hook_add(UC_HOOK_CODE, hit, begin=a, end=a)
        why = self.go(); self.u.hook_del(h); assert why == name, why

    def watch(self, ranges, f):
        """Calls f(address, size) for blocks of code that are executed"""
        base = BASE * 16; inside = bytearray(0x20000)
        for a, b in ranges: inside[a:b] = b"\1" * (b - a)

        def new(u, tb, before, _):                                                   # once for each pair of blocks, so it costs nothing
            at = tb.pc - base
            if 0 <= at < 0x20000 and inside[at]: f(at, tb.size)
        self.u.hook_add(UC_HOOK_EDGE_GENERATED, new)
        self.u.ctl_flush_tb()                                                       # hooks do not see what was translated before

    def watch_lists(self):
        """Notes when the lists of a level are freed, after which their memory is used for other things"""
        a = BASE * 16 + F["free_level"]; b = BASE * 16 + F["load_level"]
        self.u.hook_add(UC_HOOK_CODE, lambda *_: setattr(self, "freed", 1), begin=a, end=a)
        self.u.hook_add(UC_HOOK_CODE, lambda *_: setattr(self, "freed", 0), begin=b, end=b)

    def call(self, name, *args):
        """Call a function of the game and wait for it. Returns ax. Then the program can go on where it was."""
        sp = self.r(SP); old = [(x, self.r(x)) for x in (CS, IP, DS, ES, BX, CX, SI, DI, BP)]
        ip, cs = 0, STOP >> 4
        frame, off = (0x4CA, F[name] - 0x4CA0) if name in F else (0, LIBRARY[name])
        self.u.mem_write(self.r(SS) * 16 + sp - 4 - 2 * len(args), struct.pack("<HH%dH" % len(args), ip, cs, *[a & 0xFFFF for a in args]))
        self.w(SP, sp - 4 - 2 * len(args)); self.w(CS, BASE + frame); self.w(IP, off); self.w(DS, DG)
        why = self.go(); assert why == "return", why
        self.w(SP, sp)
        for x in old: self.w(*x)
        return self.r(AX)

    # -- variables
    def get(self, name, fmt="h", off=0):
        v = struct.unpack("<" + fmt, self.mem(DG * 16 + D[name] + off, struct.calcsize("<" + fmt)))
        return v[0] if len(v) == 1 else v

    def set(self, name, v, fmt="h", off=0): self.u.mem_write(DG * 16 + D[name] + off, struct.pack("<" + fmt, v))

    def things(self, name):
        top, count, cur, keep, o, s = self.get(name, "hhhhHH"); out = []
        for i in range(count):
            t = struct.unpack("<lllllbbbhBBHHhHHhh", self.mem(s * 16 + o + 41 * i, 41))
            x, y, _, ox, oy, dx, dy, dir_, speed, group, lag, lo, ls, frame, fall, timer, act, last = t
            out.append((x, y, ox, oy, dx, dy, dir_, speed, group, frame, fall, timer, act, last))
        return cur, out

    # -- picture
    def sync(self):
        """The memory at a000 stands for the planes in the mask; take over what was written"""
        now = self.u.mem_read(0xA0000, 65536)
        for p in range(4):
            if self.mask >> p & 1: self.vga[p][:] = now

    def page(self, which="page_drawn"):
        self.sync(); w, h = self.get("screen_width"), self.get("screen_height"); a = self.get(which, "H"); n = w * h // 4
        out = bytearray(w * h)
        for p in range(4): out[p::4] = self.vga[p][a:a + n]
        return w, h, bytes(out)

    def flip(self):
        self.flips += 1
        if self.on_flip: self.on_flip(self)
        self.sounds.clear(); self.heard.clear()

    # -- ports
    def port_in(self, port, size, _):
        if port == 0x3DA: self.status ^= 8; return self.status
        if port in (0x40, 0x42): self.pit = (self.pit - 7) & 0xFFFF; return self.pit >> 8 if self.pit & 1 else self.pit & 255
        if port in (0x61, 0x21, 0xA1): return 0
        raise Halt("in %x" % port)

    def port_out(self, port, size, value, _):
        if size == 2: self.port_out(port, 1, value & 255, _); return self.port_out(port + 1, 1, value >> 8, _)
        if port == 0x3C8: self.at = value * 3
        elif port == 0x3C9: self.dac[self.at % 768] = value & 63; self.at += 1
        elif port == 0x3C4: self.seq = value
        elif port == 0x3C5:
            if self.seq == 2 and value & 15 != self.mask:
                self.sync(); self.mask = value & 15
                p = next(i for i in range(4) if self.mask >> i & 1); self.u.mem_write(0xA0000, bytes(self.vga[p]))
        elif port not in (0x3D4, 0x3D5, 0x3C2, 0x43, 0x40, 0x42, 0x61, 0x20, 0x21, 0xA1): raise Halt("out %x" % port)

    # -- interrupts
    def interrupt(self, n, _):
        ax = self.r(AX); ah, al = ax >> 8, ax & 255
        if n == 0x21: return self.dos(ah, al)
        if n == 0x10:
            if ah == 0x0F: self.w(AX, 0x5003); self.w(BX, 0)
            elif ah == 3: self.w(DX, 0); self.w(CX, 0x0607)
            elif ah == 8: self.w(AX, 0x0720)
            elif ah == 0x12: self.w(BX, 3); self.w(CX, 9)
            return
        if n == 0x33:
            if ax == 0: self.w(AX, 0xFFFF); self.w(BX, 3)
            elif ax == 11: self.w(CX, self.motion[0]); self.w(DX, self.motion[1]); self.motion = [0, 0]
            elif ax in (5, 6):
                c = self.down if ax == 5 else self.up; b = self.r(BX); self.w(BX, c[b]); self.w(AX, 0); c[b] = 0
            else: raise Halt("int 33 %x" % ax)
            return
        if n == 0x11: self.w(AX, 0x0021); return                  # one drive, colour text, no 8087
        if n == 0x1A: self.w(CX, 0); self.w(DX, 0); return
        ip, cs = struct.unpack("<HH", self.mem(n * 4, 4))         # a handler of the program
        if cs == 0xF100: raise Halt("int %x, ax %x" % (n, ax))
        sp = self.r(SP) - 6
        self.u.mem_write(self.r(SS) * 16 + sp, struct.pack("<HHH", self.r(IP), self.r(CS), self.r(FL) & 0xFFFF))
        self.w(SP, sp); self.w(CS, cs); self.w(IP, ip)

    def dos(self, ah, al):
        u = self.u; bx, cx, dx = self.r(BX), self.r(CX), self.r(DX); p = self.r(DS) * 16 + dx; self.carry(0)
        if ah == 0x30: self.w(AX, 5); self.w(BX, 0); self.w(CX, 0)
        elif ah == 0x35: o, s = struct.unpack("<HH", self.mem(al * 4, 4)); self.w(BX, o); self.w(ES, s)
        elif ah == 0x25: u.mem_write(al * 4, struct.pack("<HH", dx, self.r(DS)))
        elif ah == 0x4A:
            if self.r(ES) + bx > 0xA000: self.w(BX, 0xA000 - self.r(ES)); self.w(AX, 8); self.carry(1)
        elif ah == 0x44: self.w(DX, 0x80D3 if bx < 5 and bx not in self.open else 0)
        elif ah == 0x0B: self.w(AX, 0x0BFF if self.keys else 0x0B00)
        elif ah in (7, 8):
            if not self.keys: raise Halt("waits for a key")
            k = self.keys[0]
            if k > 255: self.keys[0] = k - 256; k = 0
            else: self.keys.pop(0)
            self.w(AX, ah << 8 | k)
        elif ah in (0x3D, 0x3C):
            name = self.cstr(p).upper()
            if ah == 0x3D and name not in self.files: self.w(AX, 2); self.carry(1); return
            if ah == 0x3C: self.files[name] = bytearray()
            h = next(i for i in range(5, 50) if i not in self.open); self.open[h] = [name, 0]; self.w(AX, h)
        elif ah == 0x3E: self.open.pop(bx, None)
        elif ah == 0x3F:
            f = self.open[bx]; d = self.files[f[0]][f[1]:f[1] + cx]; f[1] += len(d); u.mem_write(p, bytes(d)); self.w(AX, len(d))
        elif ah == 0x40:
            d = self.mem(p, cx)
            if bx in self.open:
                f = self.open[bx]; self.written.add(f[0]); self.files[f[0]][f[1]:f[1] + cx if cx else None] = d; f[1] += cx     # no bytes: the file ends here
            else: self.text.append(d.decode("cp437"))
            self.w(AX, cx)
        elif ah == 0x42:
            f = self.open[bx]; o = struct.unpack("<l", struct.pack("<HH", dx, cx))[0]
            f[1] = o + (0, f[1], len(self.files[f[0]]))[al]; self.w(AX, f[1]); self.w(DX, f[1] >> 16)
        elif ah == 0x43:
            if al == 0 and self.cstr(p).upper() not in self.files: self.w(AX, 2); self.carry(1)
            else: self.w(CX, 0x20)
        elif ah == 0x2A: self.w(CX, 2000); self.w(DX, 0x0101)
        elif ah == 0x2C: self.w(CX, 0); self.w(DX, 0)
        elif ah == 0x4C: self.stop("exit")
        else: raise Halt("int 21 %x" % ah)


def start(on_flip=None, wide=0, settings=True, more={}):
    """The game after start-up, on its graphics screen, before the first title"""
    g = os.path.join(ROOT, "game"); files = {"EGGS\\MAIN.EGG": open(os.path.join(g, "Eggs", "Main.egg"), "rb").read()}
    if settings: files["SETTINGS.DAT"] = open(os.path.join(g, "SETTINGS.DAT"), "rb").read()
    files.update(more); m = Machine(None, files); m.run_to("show_banner")
    if wide: m.call("init_screen", 1)
    m.on_flip = on_flip; m.flips = 0; return m


def state(m):
    """One line for everything that the port must have equal at this flip"""
    w, h, px = m.page(); g = m.get
    s = "%d %d r%08x s%d l%d t%d d%d v%d,%d m%d,%d c%08x p%08x" % (
        m.flips, g("ticks"), struct.unpack("<L", m.mem(DG * 16 + 0x3006, 4))[0], g("score"), g("lives"), g("time_left"), g("ducks_left"),
        *g("game_view", "ll", 12), g("mouse_x", "l"), g("mouse_y", "l"), seen(m, "page_drawn") if m.freed else zlib.crc32(bytes(m.dac)), zlib.crc32(px))
    s += " a" + ",".join("%d:%d" % x for x in m.sounds)
    for n in LISTS:
        if m.freed and n != "pointer": continue
        cur, t = m.things(n); s += " %s@%d" % (n[0] if n != "dropped" else "D", cur)
        for x in t: s += "[" + ",".join(map(str, x)) + "]"
    return s


def seen(m, which):
    """A checksum of the picture as red, green, blue: in the scenes some unused colours are undefined"""
    px = m.page(which)[2]; out = bytearray(3 * len(px))
    for i in range(3): out[i::3] = px.translate(bytes(m.dac[i::3]))
    return zlib.crc32(out)


def session_state(m):
    """Outside the levels: what is drawn, what is visible, and the variables of the whole game"""
    g = m.get
    s = "%d r%08x s%d l%d L%d i%d%d%d f%d,%d m%d,%d o%s P%08x V%08x a%s p%s" % (
        m.flips, struct.unpack("<L", m.mem(DG * 16 + 0x3006, 4))[0], g("score"), g("lives"), g("level"),
        g("playing"), g("in_bonus"), g("was_bonus"), g("fade"), g("fade_dir", "b"), g("mouse_x", "l"), g("mouse_y", "l"),
        "".join("%d" % g("options", off=2 * i) for i in range(6)) + "".join("%d" % g("buttons", off=2 * i) for i in range(3))
        + ",".join(map(str, g("levels", "3B"))),
        seen(m, "page_drawn"), seen(m, "page_shown"), ",".join(m.heard), str(m.things("pointer")).replace(" ", ""))
    return s


def more_file(x):
    """F=NAME=PARTS: the parts are bytes in hexadecimal, or the name of a block of Main.egg"""
    import egg
    d = open(os.path.join(ROOT, "game", "Eggs", "Main.egg"), "rb").read(); blocks = {"%s%d" % (k, n): d[a:b] for k, n, a, b in egg.index(d)}
    _, name, parts = x.split("="); return name, b"".join(blocks[p] if p in blocks else bytes.fromhex(p) for p in parts.split("+"))


def play_session(script, flips, wide=0, watch=None):
    """main() from the first title on. The last line has the files the game has written."""
    lines = []; plan = {}
    for x in script: n, what = x.split(":"); plan.setdefault(int(n), []).append(what)

    def word(m, n):
        off, seg = m.get("cheat_words", "HH"); off, seg = struct.unpack("<HH", m.mem(seg * 16 + off + 4 * n, 4)); return m.cstr(seg * 16 + off)

    def flip(m):
        lines.append(session_state(m))
        for what in plan.get(m.flips, ()):
            if what[0] == "C": m.keys += [ord(c) for c in word(m, int(what[1:]))]        # type the word of a cheat
            else: feed(m, what)
        if m.flips == flips: m.stop("enough")
    start_with = plan.get(0, ()); m = start(None, wide, "S" not in start_with, dict(more_file(x) for x in start_with if x[0] == "F"))
    m.set("sound_on_card", "N" not in start_with); m.seed = next((int(x[2:]) for x in start_with if x[0] == "T"), SEED)
    for what in start_with:
        if what[0] in "oc": m.set({"o": "options", "c": "cheats"}[what[0]], int(what[3]), off=2 * int(what[1]))
        if what == "H":                                                                 # an empty list of scores: everyone gets in
            for i in range(10): m.set("scores", 0, "H", off=8 * i + 4)
    if watch: m.watch(*watch)
    m.on_flip = flip; m.flips = 0; why = m.go()
    lines.append(why + "".join(" %s:%08x" % (n, zlib.crc32(bytes(d))) for n, d in sorted(m.files.items()) if n in m.written))
    return m, lines


def play_demo(n, wide=0, extra=None):
    lines = []; over = []

    def flip(m):
        lines.append(state(m))
        if m.get("demo_move") >= m.get("demo_move_count"): over.append(m.get("ticks"))
        if extra: extra(m)
    m = start(None, wide); m.set("score", 0); m.set("lives", 5)                 # as load_any_demo does
    assert m.call("load_demo", n)
    m.call("load_level"); m.set("smooth", 5, "B"); m.set("in_bonus", 0); m.on_flip = flip; m.flips = 0
    result = m.call("play_level", 1); return m, lines, over, result


def feed(m, what):
    if what[0] == "d": x, y = map(int, what[1:].split(",")); m.motion[0] += x; m.motion[1] += y
    elif what[0] in "pr": c = m.down if what[0] == "p" else m.up; c[int(what[1:])] += 1
    else: m.keys.append(int(what))


def play_main(flips, script, wide=0, extra=None):
    """The title, the menu and everything after it"""
    lines = []; plan = {}
    for x in script: n, what = x.split(":"); plan.setdefault(int(n), []).append(what)

    def flip(m):
        lines.append(state(m))
        if extra: extra(m)
        for what in plan.get(m.flips, ()): feed(m, what)
        if m.flips == flips: m.stop("enough")
    m = start(flip, wide); return m, lines, m.go()


def random_input(level, seed, flips):
    """What a restless player does: walks, changes tools, drops them everywhere, tries the keys"""
    R = random.Random(level * 1000 + seed); script = []; run = 0
    dx = dy = 0
    for n in range(3, flips):
        if R.random() < .05: dx, dy = R.choice(((0, 0), (R.randrange(-9, 10), R.randrange(-6, 7))))
        if dx or dy: script.append("%d:d%d,%d" % (n, dx, dy))
        if R.random() < .03: script.append("%d:%s1" % (n, "r" if run else "p")); run = not run
        if R.random() < .05: script += ["%d:p0" % n, "%d:r0" % (n + 1)]
        if R.random() < .012: script += ["%d:p2" % n, "%d:r2" % (n + 1)]
        if R.random() < .012: script.append("%d:%d" % (n, R.choice((331, 333, 49, 50, 51, 52, 53, 99, 100, 44, 46, 91, 93, 65, 328))))
    return script


def play(level, seed, flips, wide=0, script=None, watch=None):
    script = script or random_input(level, seed, flips); plan = {}; lines = ["# " + " ".join(script)]
    for x in script: n, what = x.split(":"); plan.setdefault(int(n), []).append(what)

    def flip(m):
        lines.append(state(m))
        for what in plan.get(m.flips, ()): feed(m, what)
        if m.flips == flips: m.stop("enough")
    m = start(None, wide); m.watch_lists()
    for name, v in (("level", level), ("lives", 5), ("score", 0), ("in_bonus", 0), ("return_level", 0), ("seed", seed)): m.set(name, v)
    for what in plan.get(0, ()):                                                 # see replay.rs
        if what == "B": m.set("in_bonus", 1)
        elif what == "R": m.set("return_level", level)
        else: m.set({"o": "options", "c": "cheats"}[what[0]], int(what[3]), off=2 * int(what[1]))
    if watch: m.watch(*watch)
    m.set("smooth", 2, "B"); m.call("srand", seed); m.call("load_level"); m.on_flip = flip; m.flips = 0
    try: m.call("play_level", 0)
    except AssertionError:
        if m.why != "enough": raise
    return m, lines


def picture(m, path):
    w, h, px = m.page("page_shown")
    open(path, "wb").write(b"P6 %d %d 63\n" % (w, h) + b"".join(bytes(m.dac[c * 3:c * 3 + 3]) for c in px))


TITLES = "main 1100 100:32 200:32 300:32 400:32"               # titles, menu, start of a demo
TRACES = {"main": TITLES, **{"demo%d%s" % (n, w[1:]): "demo %d %s" % (n, w) for n in range(6) for w in ("", "-wide")},
          **{"play%d%s" % (n, w[1:]): "play %d %d 700 %s" % (n, n + 7, w) for n in range(1, 81, 13) for w in ("", "-wide")},
          **{"win1" + w[1:]: "play 1 5 2000 %s 5:d80,0 5:p1" % w for w in ("", "-wide")}}


def trace(name):
    try: return trace_of(name)
    except Exception as x: raise RuntimeError("%s: %r" % (name, x)) from None      # an error that can travel between processes


def trace_of(name):
    a = TRACES[name].split(); wide = "-wide" in a; a = [x for x in a if x != "-wide"]
    if a[0] == "play": return name, ("\n".join(play(*map(int, a[1:4]), wide, a[4:])[1]) + "\n").encode()
    lines = play_main(int(a[1]), a[2:], wide)[1] if a[0] == "main" else play_demo(int(a[1]), wide)[1]
    return name, ("\n".join(lines) + "\n").encode()


def traces(check, names):
    d = os.path.join(ROOT, "web", "traces"); os.makedirs(d, exist_ok=True); bad = 0
    with ProcessPoolExecutor(max_workers=8) as pool:
        for name, t in pool.map(trace, names or TRACES):
            p = os.path.join(d, name + ".txt.gz")
            if check: ok = gzip.open(p).read() == t; bad += not ok; print(name, "same" if ok else "DIFFERENT")
            else: open(p, "wb").write(gzip.compress(t, 9, mtime=0)); print(name, t.count(b"\n"), "flips")
    return bad


def main(a):
    if a[:1] == ["traces"]: sys.exit(traces("-check" in a, [x for x in a[1:] if x != "-check"]) != 0)
    if a[0] == "session":
        import sessions
        print("\n".join(play_session(*sessions.ALL[a[1]])[1])); return
    a = list(a); shot = None; wide = "-wide" in a
    if wide: a.remove("-wide")
    if "-ppm" in a: i = a.index("-ppm"); shot = int(a[i + 1]), a[i + 2]; del a[i:i + 3]
    if a[0] == "play":
        m, lines = play(*map(int, a[1:4]), wide, a[4:]); print("\n".join(lines)); print("%d flips, state %d" % (m.flips, m.get("level_state")), file=sys.stderr); return
    if a[0] == "main":
        m, lines, why = play_main(int(a[1]), a[2:], wide, lambda m: shot and m.flips == shot[0] and picture(m, shot[1]))
        print("\n".join(lines)); print("%d flips, %s" % (m.flips, why), file=sys.stderr); return
    n = int(a[1])
    m, lines, over, result = play_demo(n, wide, lambda m: shot and m.get("ticks") == shot[0] and picture(m, shot[1]))
    print("\n".join(lines))
    print("demo %d, level %d: result %d, %d ticks, score %d, past the last move: %s" % (
        n, m.get("level"), result, m.get("ticks"), m.get("score"), "ticks %d-%d" % (over[0], over[-1]) if over else "never"), file=sys.stderr)


if __name__ == "__main__": main(sys.argv[1:])
