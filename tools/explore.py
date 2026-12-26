#!/usr/bin/env python3
"""Find input that reaches as much of the level code as possible, and record it with the original.

    .venv/bin/python tools/explore.py search [SECONDS [ROUND]]    # per level; writes build/runs.txt. ROUND changes the dice
    .venv/bin/python tools/explore.py record [-new FILE] [LEVEL ...]  # build/runs.txt -> web/traces/levels.txt.gz, or FILE
    .venv/bin/python tools/explore.py check                       # record again and compare
    .venv/bin/python tools/explore.py show LEVEL SEED FLIPS [-wide] FLIP:INPUT ...  # like oracle.py play
    .venv/bin/python tools/explore.py missed [FUNCTION ...]   # parts of the original no recording reached; without names: the level code

The search runs in the port, which is a thousand times faster than the emulator. It counts branches
(web/crates/core/examples/explore.rs). The chosen runs then go through the original in both screen
sizes. levels.txt.gz has two lines for each: the input, and a checksum of the state at each flip.
"""
import gzip, os, re, subprocess, sys, zlib
from collections import Counter
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
import oracle

ROOT = oracle.ROOT; WEB = os.path.join(ROOT, "web"); RUNS = os.path.join(ROOT, "build", "runs.txt")
OUT = os.path.join(WEB, "traces", "levels.txt.gz"); REACHED = os.path.join(ROOT, "build", "reached.txt")
LEVELS = list(range(1, 81)) + [200, 201, 202, 203]
CODE = """play_effect read_input add_thing init_list copy_thing cut_out move_shot move_shots add_sparks continue_digging
set_action kill_duck kill_all check_depth use_tool move_thing load_background set_view load_level free_level line_up
line_up_all keep_places clean_list touch_things toggle_traps show_message animate remove_spark move_sparks draw_sparks
draw_list find_near update_colors show_palette game_keys place_tool look_near has_tool has_sign tint_palette
init_back_speed move_list play_level center_axis scroll_axis scroll_to""".split()


def build():
    host = re.search("host: (.*)", subprocess.check_output(["rustc", "-vV"], text=True))[1]
    flags = "-Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=3 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters"
    env = dict(os.environ, CARGO_TARGET_DIR="target/explore", RUSTFLAGS=flags, CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS="true",
               CARGO_PROFILE_RELEASE_LTO="false", CARGO_PROFILE_RELEASE_CODEGEN_UNITS="1", CARGO_PROFILE_RELEASE_PANIC="unwind")
    subprocess.run(["cargo", "build", "-q", "--release", "--target", host, "-p", "ducks-core", "--example", "explore"], cwd=WEB, env=env, check=True)
    return os.path.join(WEB, "target/explore", host, "release/examples/explore")


def search(seconds, round_=1):
    exe = build(); data = os.path.join(ROOT, "game", "Eggs", "Main.egg"); runs = []; panics = []

    def one(level):
        r = subprocess.run([exe, data, str(level), str(seconds), str(round_)], capture_output=True, text=True)
        assert r.returncode == 0, r.stderr[-2000:]
        why = re.findall(r"panicked at (.*)\n(.*)", r.stderr); return r.stdout.splitlines(), why
    with ThreadPoolExecutor(8) as pool:
        for lines, why in pool.map(one, LEVELS):
            panics += why
            for l in lines:
                if l[:3] != "RUN": continue
                p = l.split(" ", 5); runs.append((int(p[1]), int(p[2]), int(p[3]), sum(1 << int(b) for b in p[4].split(",")), p[5]))
    print("panics:", Counter(panics).most_common(10))
    reach = 0
    for r in runs: reach |= r[3]
    print("%d runs kept, %d branches" % (len(runs), reach.bit_count()))
    # every branch in three runs if possible, every level at least once
    need = [reach] * 3; chosen = []; left = set(LEVELS); pool = runs
    while need or left:
        want = need[0] if need else 0
        if not need: pool = [r for r in pool if r[0] in left]
        best = max(pool, key=lambda r: ((r[3] & want).bit_count(), r[3].bit_count())); got = best[3]
        if need and not got & want: need.pop(0); continue
        chosen.append(best); left.discard(best[0]); pool.remove(best)
        for i in range(len(need)): need[i], got = need[i] & ~got, got & ~need[i]     # what one round does not need counts in the next
    chosen.sort(key=lambda r: r[:3])
    with open(RUNS, "w") as f:
        for level, seed, flips, _, script in chosen: f.write("%d %d %d %s\n" % (level, seed, flips, script))
    print("%d chosen, %d flips" % (len(chosen), sum(r[2] for r in chosen)))


def run(job):
    level, seed, flips, script, wide = job; at = {}
    try: m, lines = oracle.play(level, seed, flips, wide, script.split(), (oracle.ranges(CODE), at.__setitem__) if not wide else None)
    except Exception as x: return "ERROR %r" % x, at
    return " ".join("%08x" % zlib.crc32(l.encode()) for l in lines[1:]), at


def reach(at):
    """Adds blocks, address and size, to the list of what the original has executed in any recording"""
    if os.path.exists(REACHED): at = {**{int(x, 16): int(y) for x, y in map(str.split, open(REACHED))}, **at}
    open(REACHED, "w").write("".join("%05x %d\n" % x for x in sorted(at.items())))


def record(check=False, levels=(), path=OUT):
    """Runs of `levels`, or all; the others stay as they were recorded"""
    old = {}
    if os.path.exists(path): L = gzip.open(path, "rt").read().splitlines(); old = dict(zip(L[::2], L[1::2]))
    heads = []
    for l in open(RUNS):
        a, b, c, d = l.rstrip("\n").split(" ", 3); heads += ["%s %s %s %s %s" % (a, b, c, w, d) for w in ("narrow", "wide")]
    todo = [h for h in heads if check or h not in old or int(h.split()[0]) in levels]; new = dict(old); at = {}; bad = 0
    jobs = [(int(p[0]), int(p[1]), int(p[2]), p[4] if p[4:] else "", p[3] == "wide") for p in (h.split(" ", 4) for h in todo)]
    with ProcessPoolExecutor(8) as pool:
        for h, (sums, reached) in zip(todo, pool.map(run, jobs)):
            if sums[:5] == "ERROR": print(h[:60], sums); bad = 1; continue
            if check and old.get(h) != sums: print("DIFFERENT", h[:60]); bad = 1
            new[h] = sums; at.update(reached)
    if check: print("same" if not bad else "not the same"); return bad
    t = "".join(h + "\n" + new[h] + "\n" for h in heads if h in new).encode()
    open(path, "wb").write(gzip.compress(t, 9, mtime=0)); print("%d runs, %d bytes" % (len(todo), os.path.getsize(path)))
    reach(at); return bad


def missed(names):
    """Parts of functions that no recording has executed"""
    reached = set()
    for l in open(REACHED): at, size = l.split(); reached.update(range(int(at, 16), int(at, 16) + int(size)))
    for n in names:
        part = []; parts = []; count = total = 0
        for l in open(os.path.join(ROOT, "build", "asm", "ducks", "%05x.asm" % oracle.F[n])):
            g = re.match(r"([0-9a-f]{5})(:?) *\S+ +(\S+)(.*)", l)
            if not g or "table/data" in l: continue
            total += 1
            if int(g[1], 16) in reached: part and parts.append(part); part = []; count += 1
            else: part.append(l.rstrip())
        if part: parts.append(part)
        if parts:
            print("== %s: %d of %d" % (n, count, total))
            for p in parts:
                if len(p) > 1 or " jmp " not in p[0]: print("   " + p[0] + "   ... %d" % len(p))      # the compiler leaves jumps nobody needs


def main(a):
    if a[0] == "search": search(float(a[1]) if a[1:] else 15, int(a[2]) if a[2:] else 1)
    elif a[0] == "check": sys.exit(record(True))
    elif a[0] == "record":
        path = os.path.abspath(a[a.index("-new") + 1]) if "-new" in a else OUT
        sys.exit(record(False, [int(x) for x in a[1:] if x.isdigit()], path))
    elif a[0] == "missed": missed(a[1:] or CODE)
    elif a[0] == "show": print("\n".join(oracle.play(*map(int, a[1:4]), "-wide" in a, [x for x in a[4:] if x != "-wide"])[1]))


if __name__ == "__main__": main(sys.argv[1:])
