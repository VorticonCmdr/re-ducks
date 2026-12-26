"""Scripts through the menus and scenes, for tools/oracle.py and web/crates/core/tests/sessions.rs.

    .venv/bin/python tools/sessions.py record | check [NAME ...]    # -> web/traces/sessions.txt.gz

A script is a list of words: a number waits so many pictures, everything else happens then.
"""
import gzip, os, random, sys, zlib
from concurrent.futures import ProcessPoolExecutor

KEYS = dict(ENTER=13, SPACE=32, ESC=27, BACK=8, UP=328, DOWN=336, LEFT=331, RIGHT=333, PGUP=329, PGDN=337, F1=315)


def script(text, settings=""):
    at = 1; out = ["0:" + x for x in settings.split()]
    for w in text.split():
        if w.isdigit(): at += int(w)
        elif w == "CLICK": out += ["%d:p0" % at, "%d:r0" % (at + 2)]
        elif w in KEYS: out.append("%d:%d" % (at, KEYS[w]))
        elif w[0] == "'": out += ["%d:%d" % (at, ord(c)) for c in w[1:].replace("_", " ")]
        else: out.append("%d:%s" % (at, w))
    return out, at + 40


INTRO = "100 SPACE 100 SPACE 100 SPACE 100 SPACE 60 "
FREE = "100 SPACE 100 SPACE 100 SPACE 100 SPACE 60 SPACE 60 "   # the same without registration
OPEN = "SPACE 60 SPACE 200 SPACE 60 SPACE 200 "            # past the pictures before a level
NEW = "ENTER 40 ENTER 40 DOWN 5 ENTER 400 " + OPEN          # from the main menu into level 1
WON = "'# 150 SPACE 300 "              # with cheat 0, to the game menu
TYPE = lambda s: " 2 ".join("'" + c for c in s.replace(" ", "_")) + " 4 "
BACK = "ESC 40 "


def monkey(n):
    """Random keys and mouse. The first ones lead into a game."""
    R = random.Random(n); at = 1; out = []
    what = R.choice(("", "S", "c0=1 H", "c1=1 c0=1", "o4=0", "c7=1 c0=1"))
    s, at = script((FREE if "S" in what else INTRO) + (NEW if n % 2 else ""), what)
    end = at + 1600
    while at < end:
        at += R.randrange(1, 60); k = R.random()
        if k < .35: s.append("%d:%d" % (at, R.choice((13, 32, 13, 328, 336, 336, 336, 331, 333))))
        elif k < .4: s.append("%d:27" % at)
        elif k < .5: s.append("%d:%d" % (at, R.choice(b"ABCQxyz#-+,.<>[]19 ?p")))
        elif k < .6: s.append("%d:8" % at)
        elif k < .85: s.append("%d:d%d,%d" % (at, R.randrange(-150, 151), R.randrange(-80, 81)))
        else: b = R.randrange(3); s += ["%d:p%d" % (at, b), "%d:r%d" % (at + R.randrange(1, 9), b)]
    return s, end


def saved(version, score):
    """A saved game in level 2, just before the next extra life"""
    return "F=GAME1.SG=" + (b"Ducks Saved Game v" + version + b"\0\0\2BC").hex() + "000aafcd62baef941a5c1cc100084e424a4f2f464848" + "0007%04x1388020301" % score + "00" * (version[-1:] == b"2")


# As version 1.1 wrote them: no mark, no buttons but "left-handed", no brightness
OLD_SETTINGS = "F=SETTINGS.DAT=" + b"Ducks\0\1\1\1\1\0\0\7\11\0".hex() + "".join("%04x0001%02x%04x" % (900 - 80 * i, 66 + i, i) for i in range(10))
def second_file():
    """A small data file beside Main.egg: two of its levels, and a demo that changes tools, which none of the real ones does"""
    import egg
    main = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "game", "Eggs", "Main.egg"), "rb").read()
    text = lambda s: len(s).to_bytes(2, "big") + bytes(c + 1 for c in s.encode("cp437")); word = lambda *v: b"".join(x.to_bytes(2, "big") for x in v)
    old = lambda kind, number: next(main[a:b] for k, n, a, b in egg.index(main) if (k, n) == (kind, number))
    main_id = egg.info(egg.R(old("Z", 1)), 1)["id"]
    part = lambda s, a, b: text(s) + bytes((a, b))
    info = bytes((5, 1, 1, 1)) + part("Second", 1, 2) + text("A test") + text("nobody") + b"\0" + text("test0001") + part("Test help", 0, 0) + b"\2"
    drops = b"\3" + word(100, 60, 60, 150, 50, 120, 200, 70, 200); moves = b"\3" + b"".join(bytes((d,)) + word(t) for d, t in ((6, 20), (4, 150), (5, 300)))
    tools = b"\2" + b"\1" + word(50) + b"\0" + word(130)
    page = b"\2" + text("A page of the test file") + text("and its second line")
    blocks = [("Z", 1, info), ("Z", 255, b"0"), ("L", 1, old("L", 10)), ("L", 2, old("L", 42)), ("H", 0, page), ("E", 0, page),
              ("R", 0, text(main_id) + text("MAIN.EGG") + bytes((7, 10)) + drops + tools + moves), ("R", 1, text("") + text("") + bytes((7, 2)) + b"\0\0" + moves)]
    head = b""; body = []; at = 0
    for k, n, d in blocks:
        head += k.encode() + word(n) + at.to_bytes(4, "little"); at += len(d)
        body.append(d.hex() if k != "L" else "L%d" % {1: 10, 2: 42}[n])                      # the traces have no parts of the game, only their names
    return "F=EGGS\\TEST.EGG=" + "+".join([(word(len(blocks)) + head).hex()] + body) + " F=EGGS.INI=" + b"[EGGS]\r\nEggs/Main.egg\r\nEggs/Test.egg".hex()


LOAD = "ENTER 40 DOWN 3 ENTER 40 DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 100 "

ALL = {
    "intro": script(INTRO + "100"),
    "titles": script("700 SPACE 900"),                                                   # nobody touches anything
    "idle": script(INTRO + "2600"),                                                      # demo, menu, scores, menu
    "win": script(INTRO + NEW + WON + "ENTER 300 " + OPEN + WON + BACK + "60", "c0=1"),
    "slowly": script(INTRO + NEW + "'# 1500 SPACE 100", "c0=1"),                         # counts all the points
    "lose": script(INTRO + NEW + "'q 300 " + ("ENTER 300 " + OPEN + "'q 300 ") * 4 + "SPACE 100 SPACE 100 SPACE 100 DOWN 3 ENTER 10 "
                   + TYPE("Ab ?:,") + "BACK 3 " + TYPE("+c") + "UP 3 ENTER 100 SPACE 600", "H"),
    "highscore": script(FREE + NEW + WON + "DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 150 SPACE 60 SPACE 60 DOWN 3 ENTER 10 "
                        + "BACK 3 ENTER 3 " + TYPE("somebody with a long name") + "ENTER 200 SPACE 100 ESC 40 DOWN 3 ENTER 40 DOWN 3 ENTER 400 "
                        + "SPACE 60 SPACE 60 SPACE 60 SPACE 60 SPACE 60 SPACE 60 SPACE 60", "c0=1 S H"),
    "save": script(INTRO + NEW + WON + "DOWN 5 ENTER 40 DOWN 3 ENTER 40 DOWN 3 ENTER 10 " + TYPE("!") + "ENTER 60 "    # save, resume
                   + "DOWN 5 ENTER 40 DOWN 3 ENTER 40 DOWN 3 DOWN 3 ENTER 10 ESC 100 "                                  # typing cancelled
                   + "DOWN 5 ENTER 40 DOWN 3 ENTER 40 ESC 60 "                                                          # cancelled at once
                   + "DOWN 5 ENTER 40 DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 100 "                                         # load
                   + "ENTER 300 " + OPEN + "'q 300 DOWN 3 ENTER 40 DOWN 3 DOWN 3 ENTER 40 ESC 60 ESC 60 ESC 60 DOWN 3 ENTER 400", "c0=1"),
    "end_and_save": script(FREE + NEW + WON + "DOWN 5 ENTER 40 DOWN 3 ENTER 40 DOWN 3 DOWN 3 DOWN 3 ENTER 10 ENTER 60 "
                           + "DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 100 SPACE 60 SPACE 60 DOWN 3 ENTER 10 " + TYPE("x") + "ENTER 60 SPACE 60 "
                           + "ENTER 40 DOWN 3 ENTER 40 DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 100 SPACE 100 "              # a finished game
                           + "DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 100 SPACE 60 SPACE 60 SPACE 100", "c0=1 S H"),
    "options": script(INTRO + "DOWN 3 ENTER 40 DOWN 3 ENTER 40 DOWN 3 ENTER 5 DOWN 3 ENTER 5 DOWN 3 ENTER 40 "          # sound: nothing to choose
                      + "DOWN 3 DOWN 3 DOWN 3 DOWN 3 ENTER 5 LEFT 2 LEFT 2 LEFT 5 RIGHT 5 ENTER 10 "             # speed
                      + "UP 3 ENTER 40 DOWN 3 ENTER 3 ENTER 10 DOWN 3 ENTER 40 DOWN 3 ENTER 5 DOWN 3 ENTER 5 ENTER 5 "
                      + "DOWN 3 ENTER 5 DOWN 3 DOWN 3 ENTER 260 " + "DOWN 3 ENTER 5 DOWN 3 ENTER 5 DOWN 3 DOWN 3 DOWN 3 ENTER 60 " + BACK * 3, "N"),
    "sound": script(INTRO + "DOWN 3 ENTER 40 DOWN 3 ENTER 40 " + "DOWN 3 ENTER 5 LEFT 3 LEFT 3 RIGHT 5 ENTER 5 " * 5 + BACK * 2 + NEW + "'d 100 'd 100 'q 200"),
    "buttons": script(INTRO + "DOWN 3 ENTER 40 DOWN 3 DOWN 3 DOWN 3 ENTER 40 DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 5 DOWN 3 DOWN 3 DOWN 3 ENTER 300 "
                      + "DOWN 3 ENTER 5 ENTER 5 DOWN 3 DOWN 3 DOWN 3 ENTER 60 " + BACK * 4 + "60"),
    "still": script(FREE + "DOWN 3 ENTER 40 " + "DOWN 3 " * 5 + "ENTER 40 DOWN 3 ENTER 10 " + TYPE("ab") + "ENTER 60", "o4=0 S"),
    "second_file": script("100 SPACE 100 SPACE 100 SPACE 100 SPACE 100 SPACE 60 ENTER 40 ENTER 40 " + "DOWN 3 " * 5 + "ENTER 400 " + OPEN + WON + "ENTER 300 " + OPEN + WON
                          + "SPACE 100 " * 5 + "ENTER 5 'x 5 ENTER 100 SPACE 100", "c0=1 H " + second_file()),
    "second_demo0": script("100 SPACE 100 SPACE 100 SPACE 100 SPACE 100 SPACE 2000", "T=3 " + second_file()),      # the clock chooses the demo
    "second_demo1": script("100 SPACE 100 SPACE 100 SPACE 100 SPACE 100 SPACE 2000", "T=10 " + second_file()),
    "extra_life": script(INTRO + LOAD + "ENTER 300 " + OPEN + WON + "60", "c0=1 " + saved(b"1.2", 4990)),
    "old_files": script(FREE + LOAD + "ENTER 300 " + OPEN + WON + BACK * 2 + "DOWN 3 ENTER 400", "c0=1 " + saved(b"1.1", 100) + " " + OLD_SETTINGS),
    "display": script(INTRO + "DOWN 3 ENTER 40 DOWN 3 DOWN 3 ENTER 40 DOWN 3 DOWN 3 ENTER 5 DOWN 3 ENTER 20 DOWN 3 ENTER 5 "
                      + "d30,0 5 d-90,0 5 d200,0 5 CLICK 10 UP 3 UP 3 UP 3 ENTER 40 DOWN 3 DOWN 3 ENTER 60 "            # wide
                      + "DOWN 3 DOWN 3 DOWN 3 DOWN 3 p0 5 d-20,0 5 d8,3 5 r0 20 ENTER 40 DOWN 3 ENTER 40 DOWN 3 ENTER 60 " + BACK * 3),
    "code": script(FREE + "DOWN 3 ENTER 40 " + "DOWN 3 " * 5 + "ENTER 40 DOWN 3 ENTER 10 " + TYPE("Everyone") + "ENTER 40 DOWN 3 ENTER 10 "
                   + TYPE("004893") + "ENTER 200 " + "DOWN 3 " * 5 + "ENTER 40 DOWN 3 ENTER 10 " + TYPE("Nobody") + "ENTER 40 DOWN 3 ENTER 10 "
                   + TYPE("000001") + "ENTER 300 " + "DOWN 3 " * 5 + "ENTER 40 ESC 150 " + "DOWN 3 " * 5 + "ENTER 40 DOWN 3 ENTER 10 ESC 150 "
                   + "DOWN 3 " * 5 + "ENTER 40 DOWN 3 ENTER 10 " + TYPE("Mr. Black") + "ENTER 40 ESC 150 ESC 60 ESC 40 DOWN 3 ENTER 300 "
                   + "SPACE 60 SPACE 60 " + "SPACE 60 " * 8, "S"),
    "help": script(INTRO + "DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 40 UP 5 RIGHT 5 '= 5 '+ 5 PGDN 5 '- 5 LEFT 5 PGUP 5 'x 5 F1 5 "
                   + "SPACE 5 CLICK 10 " + "SPACE 5 " * 20 + "60 DOWN 3 DOWN 3 ENTER 40 ESC 40 " + BACK * 2),
    "quit": script(FREE + "UP 3 ENTER 40 DOWN 3 DOWN 3 ENTER 40 UP 3 ENTER 40 DOWN 3 ENTER 40 1100 ESC 400", "S"),
    "quit_owner": script(INTRO + BACK + "DOWN 3 ENTER 400"),
    "demos": script(INTRO + "C8 40 DOWN 3 DOWN 3 ENTER 300 SPACE 60 DOWN 3 DOWN 3 DOWN 3 DOWN 3 DOWN 3 ENTER 40 DOWN 3 ENTER 200 SPACE 60"),
    "cheats": script(INTRO + " 40 ".join("C%d" % i for i in range(8)) + " 40 C9 40 C2 40 C6 40 ENTER 60 ESC 60"),
    "choose": script(INTRO + "ENTER 40 ENTER 40 DOWN 3 DOWN 3 ENTER 60 d20,20 5 d30,30 5 '- 60 '+ 60 '+ 60 '+ 60 '- 60 d5,5 5 CLICK 300 SPACE 100 "
                     + "SPACE 100 d0,-60 5 CLICK 5 d60,90 5 d-100,-100 5 d40,45 5 CLICK 300 ENTER 200 ENTER 200 'q 200", "c1=1 c0=1"),
    "shareware": script(FREE + "ENTER 40 ENTER 40 DOWN 3 ENTER 60 '+ 60 d-400,-300 5 d140,65 5 CLICK 300 ENTER 200 ENTER 200 SPACE 200 SPACE 60 "
                        + "DOWN 3 ENTER 10 'a ENTER 300 SPACE 60 SPACE 60", "c1=1 S H"),
    "logging": script(INTRO + NEW + "SPACE 100 p1 5 d60,0 60 r1 5 d-90,0 5 p1 50 r1 20 " + "RIGHT 20 CLICK 60 LEFT 20 CLICK 60 " + WON, "c7=1 c0=1"),
    **{"monkey%d" % i: monkey(i) for i in range(12)},
}
# The last level of the last episode, and everything after it
for name, more in ("finale", "2600"), ("finale_impatient", "SPACE 100 SPACE 100 " * 16):
    ALL[name] = script(INTRO + "ENTER 40 ENTER 40 DOWN 3 ENTER 60 " + "'+ 60 " * 3 + "d-400,-300 5 d300,100 5 CLICK 300 ENTER 200 ENTER 200 "
                       + "'# 60 " + "SPACE 100 " * 5 + more, "c1=1 c0=1")


# Level 19, where this input (found by examples/explore.rs) leads a duck through the door of a bonus level
DOOR = """
4:d87,5 42:d89,-46 46:d-71,-49 59:d-80,-25 75:d-92,-16 83:d-84,-59 113:p1 120:d69,-20 122:r1 139:d-99,-52 150:p1 152:p0 152:99
161:r1 170:65 175:p0 178:p0 187:p1 203:p0 228:r1 233:p0 234:p2 238:p1 241:52 248:p0 252:p2 253:r1 255:p1 264:d-63,-3 268:d112,60
269:d-92,51 284:d-112,35 287:d-24,-26 289:r1 319:p1 320:p2 343:333 355:p2 359:r1 360:p1 380:r1 385:d116,-19 387:44 391:d-82,2
395:p1 400:d-54,-59 400:46 402:p2 403:r1 405:d-114,34 405:p1 422:44 425:55 429:p0 430:r1 431:d-99,-25 437:p1 451:d63,-4 458:p0
459:d-104,49 459:46 485:51 487:r1 500:p0 502:p1 504:d15,4 509:d5,3 514:54 521:p2 531:d-44,-43 538:d-83,43 538:r1 556:d115,-59
561:d94,-13 567:d119,7 581:p1 596:r1 598:p0 606:333 609:d-45,-8 610:d59,49 612:d95,49 623:p0 626:100 627:d89,-6 629:p0 633:d24,44
641:d79,13 641:p0 644:d37,31 645:p1 662:d-8,47 683:p1 692:p0 699:p0 702:d-23,17 711:r1 714:p1 719:p0 720:p0 722:p0 728:d7,-19
733:r1 736:p2 743:p0 749:p0 751:p1 754:r1 765:d-17,-55 769:d74,-6 775:p2 777:d-14,56 778:d94,-8 781:d55,10 782:p2 797:p1
800:d-114,57
"""
s, at = script(INTRO + "ENTER 40 ENTER 40 DOWN 3 ENTER 60 '+ 60 d-400,-300 5 d272,36 5 CLICK 300 ENTER 200 ENTER 200", "c1=1")
FIRST = 991
s += ["%d:%s" % (FIRST + int(x.split(":")[0]), x.split(":")[1]) for x in DOOR.split()]
s += ["%d:32" % (FIRST + n) for n in range(1000, 1900, 100)]                             # past the pictures before the bonus level
s += ["%d:%s" % (FIRST + 2000 + int(x.split(":")[0]), x.split(":")[1]) for x in DOOR.split()] + ["%d:32" % (FIRST + n) for n in range(3400, 4400, 100)]
ALL["bonus"] = s, FIRST + 4500


def job(x):
    import oracle
    name, wide = x; s, flips = ALL[name]; at = {}
    names = [n for n, a in oracle.F.items() if a < 0x14628]                      # the main file
    try: _, lines = oracle.play_session(s, flips, wide, (oracle.ranges(names), at.__setitem__) if not wide else None)
    except Exception as e: return "ERROR %r" % e, at
    return "%s %d %s %s\n" % (name, flips, ("narrow", "wide")[wide], " ".join(s)) + " ".join("%08x" % zlib.crc32(l.encode()) for l in lines) + "\n", at


def main(a):
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "web", "traces", "sessions.txt.gz")
    old = {}
    if os.path.exists(out):
        L = gzip.open(out, "rt").read().splitlines(); old = {tuple(L[i].split(" ", 3)[::2]): L[i] + "\n" + L[i + 1] + "\n" for i in range(0, len(L), 2)}
    jobs = [(n, w) for n in a[1:] or ALL for w in (0, 1)]; bad = 0; at = {}
    with ProcessPoolExecutor(int(os.environ.get("JOBS", 8))) as pool:
        for (n, w), (t, reached) in zip(jobs, pool.map(job, jobs)):
            at.update(reached)
            k = n, ("narrow", "wide")[w]
            if t[:5] == "ERROR": print(*k, t); bad = 1
            elif a[0] == "check": same = old.get(k) == t; bad |= not same; print(*k, "same" if same else "DIFFERENT")
            else: old[k] = t
    if a[0] == "record":
        import explore; explore.reach(at)
        open(out, "wb").write(gzip.compress("".join(old[k] for k in sorted(old) if k[0] in ALL).encode(), 9, mtime=0)); print(len(old), "sessions,", os.path.getsize(out), "bytes")
    return bad


if __name__ == "__main__": sys.exit(main(sys.argv[1:]))
