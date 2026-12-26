#!/usr/bin/env python3
"""Let the original's sound code (sound.c, sb.c) mix random orders, for web/src/mixer.test.ts.

    .venv/bin/python tools/soundtest.py [-check]

Writes web/traces/sound.txt.gz. A line is a command as in web/src/mixer.ts (kind and three numbers), or
"= CRC": the next 256 samples, as an 8 bit card gets them. Extended memory is imitated, the card is not needed.
"""
import gzip, os, random, struct, sys, zlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import egg, oracle
from oracle import BASE, DG, F

OUT = os.path.join(oracle.ROOT, "web", "traces", "sound.txt.gz")
EGG = open(os.path.join(oracle.ROOT, "game", "Eggs", "Main.egg"), "rb").read()
SOUND, SB = 0x1462, 0x149E                      # code segments of the two files
SOUND_ON, MIXED, CLIP = 0x2908, 0x3977, 0x2B42
PLAY, LOOP, STOP, LOAD, AMBIENT, FREE, RATE = range(7)


class Card:
    def __init__(self):
        m = self.m = oracle.start(); self.xms = bytearray(1 << 22); self.loading = 0
        # the hook of play_sample only listens; the functions of xms.c are replaced
        for f in "xms_alloc", "xms_resize", "xms_release": m.hook(F[f], lambda: m.ret(1))
        m.hook(F["xms_move"], self.move)
        for i in range(8): self.call(SB, "free_voice", i)
        m.u.mem_write(DG * 16 + SOUND_ON, b"\1"); self.call(SB, "init_sharing"); self.call(SB, "init_clip")
        self.call(SOUND, "free_samples")

    def move(self):
        m = self.m; n, sh, so, dh, do = struct.unpack("<LHLHL", m.mem(m.arg(1) * 16 + m.arg(0), 16))
        real = lambda a: (a >> 16) * 16 + (a & 0xFFFF)
        if self.loading: self.xms[do:do + n] = m.mem(real(so), n)
        else: m.u.mem_write(real(do), bytes(self.xms[so:so + n]))
        m.ret(1)

    def call(self, seg, name, *args):
        m = self.m; sp = m.r(oracle.SP)
        m.u.mem_write(m.r(oracle.SS) * 16 + sp - 4 - 2 * len(args), struct.pack("<HH%dH" % len(args), 0, oracle.STOP >> 4, *[a & 0xFFFF for a in args]))
        m.w(oracle.SP, sp - 4 - 2 * len(args)); m.w(oracle.CS, BASE + seg); m.w(oracle.IP, F[name] - seg * 16); m.w(oracle.DS, DG)
        why = m.go(); assert why == "return", why
        m.w(oracle.SP, sp); return m.r(oracle.AX)

    def command(self, k, a=0, b=0, c=0):
        self.loading = 1; m = self.m
        if k == PLAY: self.call(SOUND, "play_sample", a, b)
        elif k == LOOP: self.call(SOUND, "loop_sample", a, b, c)
        elif k == STOP: self.call(SOUND, "stop_loop")
        elif k == LOAD: m.set("level_set", c); self.call(SOUND, "load_ambient", a, b)
        elif k == AMBIENT: self.call(SOUND, "play_ambient")
        elif k == FREE: self.call(SOUND, "free_samples")
        self.loading = 0

    def block(self):
        """What the interrupt does, and output8()"""
        self.call(SB, "update_voices"); self.call(SB, "mix_voices"); m = self.m
        o, s = struct.unpack("<HH", m.mem(DG * 16 + CLIP, 4)); clip = m.mem(s * 16 + o - 1024, 2048)
        return bytes(clip[v + 1024] for v in struct.unpack("<256h", m.mem(DG * 16 + MIXED, 512)))


def rand(m):
    """The number that play_ambient will get"""
    v = struct.unpack("<L", m.mem(DG * 16 + 0x3006, 4))[0]; return (v * 0x015A4E35 + 1 & 0xFFFFFFFF) >> 16 & 0x7FFF


def make():
    R = random.Random(1); card = Card(); out = []; known = [n for k, n, _, _ in egg.index(EGG) if k == "X"]
    known = [n for n in known if n < 150] + [149]

    def do(k, a=0, b=0, c=0): card.command(k, a, b, c); out.append("%d %d %d %d" % (k, a, b, c))
    for scene in range(24):
        do(FREE); volume = R.choice((32, 32, 20, 9, 1, 0)); few = R.sample(known, 6) if scene % 6 else known   # all: more than fit
        for n in range(R.randrange(4)): do(LOAD, R.choice(few), volume, 0)
        if R.random() < .7: do(LOOP, R.choice(few), volume, R.choice((0, 255)))
        for n in range(90):
            while R.random() < .3 + .4 * (scene % 3 == 0):
                x = R.random()
                if x < .65: do(PLAY, R.choice(few), R.choice((1, 1, 1, 0, 2, 3, 4)))
                elif x < .7: do(STOP)
                elif x < .75: do(LOOP, R.choice(few), volume, 255)
                else: do(AMBIENT, rand(card.m))
            out.append("= %08x" % zlib.crc32(card.block()))
    return ("\n".join(out) + "\n").encode()


if __name__ == "__main__":
    t = make()
    if "-check" in sys.argv: same = gzip.open(OUT).read() == t; print("same" if same else "DIFFERENT"); sys.exit(not same)
    open(OUT, "wb").write(gzip.compress(t, 9, mtime=0)); print(t.count(b"="), "blocks,", t.count(b"\n") - t.count(b"="), "commands")
