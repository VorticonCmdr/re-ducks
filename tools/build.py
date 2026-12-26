#!/usr/bin/env python3
"""Compile modules with Turbo C++ 3.0 in the running DOSBox (bridge on port 8386).

    build.py MODULE...          compile src/MODULE.c(pp) to toolchain/B/MODULE.OBJ
    build.py -all

Flags come from the line `/* TCC: -ml -2 */` in the source. A run writes a new
number to DONE.TXT at its end, and old OBJs are deleted first, so that a stale file
cannot pass for a new one.
"""
import glob, json, os, re, shutil, sys, time, urllib.error, urllib.request
import image
URL = os.environ.get("DOSBOX_URL", "http://127.0.0.1:8386") + "/api/v1"
TOOLS = os.path.realpath(os.path.join(image.ROOT, "toolchain"))
B = os.path.join(TOOLS, "B"); SRC = os.path.join(image.ROOT, "src")


def use(folder):
    """work in another folder below toolchain/"""
    global B
    B = os.path.join(TOOLS, folder)


def post(route, **body):
    r = urllib.request.Request(URL + route, json.dumps(body).encode(), {"Content-Type": "application/json"})
    for _ in range(50):
        try: return json.load(urllib.request.urlopen(r, timeout=20))
        except urllib.error.HTTPError as e:
            if e.code != 409: raise         # 409: still typing the text before this one
            time.sleep(0.1)
    sys.exit("DOSBox does not take the input %s" % route)


def run(lines, timeout=300):
    """run DOS commands in T:\\B; returns the seconds they took"""
    st = json.load(urllib.request.urlopen(URL + "/status", timeout=20))
    if not st.get("is_shell", st.get("program", {}) == ""):
        sys.exit("DOSBox is busy with a program: %s" % json.dumps(st)[:200])
    nonce = str(time.time_ns()); done = os.path.join(B, "DONE.TXT")
    if os.path.exists(done): os.remove(done)
    bat = ["@echo off", "T:", "cd \\" + os.path.basename(B), "set PATH=T:\\TC3\\BIN;T:\\TLINK7;Z:\\"] + lines + ["echo %s > DONE.TXT" % nonce]
    open(os.path.join(B, "GO.BAT"), "wb").write(("\r\n".join(bat) + "\r\n").encode())
    post("/drive/mount", drive="T", path=TOOLS)         # also makes DOSBox read the folder again
    t = time.time(); post("/input/type", text="z:command /c t:\\%s\\go.bat\n" % os.path.basename(B).lower(), cps=200)
    while time.time() - t < timeout:
        if os.path.exists(done) and nonce in open(done).read():
            post("/input/type", text="c:\n", cps=200); return time.time() - t
        time.sleep(0.1)
    sys.exit("no result after %d s; see the DOSBox screen" % timeout)


def flags(path):
    m = re.search(r"/\* TCC: (.*?) \*/", open(path, encoding="cp437").read())
    return m[1] if m else "-ml -2"


def compile(mods, timeout=300):
    os.makedirs(B, exist_ok=True)
    for h in glob.glob(os.path.join(SRC, "*.h")): shutil.copy(h, os.path.join(B, os.path.basename(h).upper()))
    lines = []
    for m in mods:
        p = source(m); ext = os.path.splitext(p)[1].upper()
        for x in (".OBJ", ".LOG"):
            if os.path.exists(os.path.join(B, m.upper() + x)): os.remove(os.path.join(B, m.upper() + x))
        text = open(p, encoding="cp437").read().replace("\r\n", "\n").replace("\n", "\r\n")
        open(os.path.join(B, m.upper() + ext), "wb").write(text.encode("cp437"))
        lines.append("TCC.EXE -c %s %s%s > %s.LOG" % (flags(p), m.upper(), ext, m.upper()))
    t = run(lines, timeout); ok = True
    for m in mods:
        log = open(os.path.join(B, m.upper() + ".LOG"), encoding="cp437").read()
        errs = [l for l in log.splitlines() if re.match(r"(Error|Fatal|Warning)", l)]
        for l in errs[:25]: print(l)
        if not os.path.exists(os.path.join(B, m.upper() + ".OBJ")): print("NO OBJ:", m); ok = False
    print("compiled %s in %.1f s" % (" ".join(mods), t))
    return ok


def source(m):
    return next(p for p in (os.path.join(SRC, m + x) for x in (".c", ".cpp")) if os.path.exists(p))


def modules():
    return [os.path.splitext(os.path.basename(p))[0] for p in sorted(glob.glob(os.path.join(SRC, "*.c*")))]


if __name__ == "__main__":
    a = sys.argv[1:]
    sys.exit(0 if compile(modules() if a == ["-all"] else a) else 1)
