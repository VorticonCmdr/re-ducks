"""The two original programs as load images with segments counted from 0.

An address is a plain offset into the image. Code segments start at a byte that need
not be a multiple of 16, so every segment has a frame (paragraph) and a start.
"""
import os, struct
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BUILD = os.path.join(ROOT, "build")


class Image:
    def __init__(self, name, data, rel, dgroup, frames):
        self.name, self.data, self.rel, self.dg = name, data, set(rel), dgroup
        self.frames = frames            # {paragraph: first address} of the game's code segments
        self.dgbase = dgroup * 16

    def w(self, a):
        return struct.unpack_from("<H", self.data, a)[0]

    def frame_of(self, a):
        """the game's code segment that holds address a"""
        f = [s for s, st in self.frames.items() if st <= a]
        return max(f) if f else 0


def ducks():
    d = open(os.path.join(BUILD, "ducks.bin"), "rb").read()
    r = [int(l, 16) for l in open(os.path.join(BUILD, "ducks.rel"))]
    return Image("ducks", d, r, 0x1895, {0x4CA: 0x4CA0, 0x1462: 0x14628, 0x149E: 0x149EA, 0x159A: 0x159AE, 0x15A4: 0x15A49})


def pickeggs():
    d = open(os.path.join(ROOT, "game", "PickEggs.exe"), "rb").read()
    h = struct.unpack("<14H", d[:28])
    r = [s * 16 + o for o, s in (struct.unpack_from("<HH", d, h[12] + 4 * i) for i in range(h[3]))]
    return Image("pickeggs", d[h[4] * 16:], r, 0x57F, {0x42E: 0x42E7})


def load(name):
    return {"ducks": ducks, "pickeggs": pickeggs}[name]()
