"""C types of a large-model 16-bit program, and a small parser for declarations."""
import re


class Ty:
    def __init__(self, k, size, to=None, n=0, nm=""): self.k, self.size, self.to, self.n, self.nm, self.fields = k, size, to, n, nm, []
    @staticmethod
    def ptr(to): return Ty("ptr", 4, to)
    @staticmethod
    def arr(to, n): return Ty("arr", to.size * n, to, n)
    def __eq__(self, o): return isinstance(o, Ty) and self.k == o.k and self.nm == o.nm and self.n == o.n and (self.to == o.to if self.k in ("ptr", "arr") else True)
    def __hash__(self): return hash((self.k, self.nm, self.n))
    def name(self): return self.decl("").strip()
    def decl(self, n):
        if self.k == "ptr": return self.to.decl(("(*%s)" if self.to.k == "arr" else "*%s") % n)
        if self.k == "arr": return self.to.decl("%s[%d]" % (n, self.n))
        return "%s %s" % (self.nm, n)


CH = Ty("prim", 1, nm="char"); SC = Ty("prim", 1, nm="signed char"); IN = Ty("prim", 2, nm="int"); UN = Ty("prim", 2, nm="unsigned")
LO = Ty("prim", 4, nm="long"); UL = Ty("prim", 4, nm="unsigned long"); FL = Ty("prim", 4, nm="float"); DB_ = Ty("prim", 8, nm="double"); VO = Ty("void", 0, nm="void")
BASE = {"char": CH, "unsigned char": CH, "signed char": SC, "int": IN, "unsigned": UN, "unsigned int": UN, "long": LO, "unsigned long": UL, "float": FL, "double": DB_, "void": VO, "size_t": UN}


class Proto:
    def __init__(self, name, ret, params, names, va=False): self.name, self.ret, self.params, self.names, self.va = name, ret, params, names, va
    def text(self): return "%s(%s)" % (self.ret.decl(self.name).strip(), ", ".join(t.decl(n) for n, t in zip(self.names, self.params)) or "void")


class DB:
    def __init__(self): self.types = dict(BASE); self.vars = {}; self.funcs = {}; self.defs = {}; self.types["FILE"] = Ty("struct", 20, nm="FILE"); self.types["SOUND"] = Ty("struct", 10, nm="SOUND")

    def base(self, s):
        s = s.replace("struct ", "").replace("extern ", "").replace("const ", "").replace("static ", "").strip()
        m = re.match(r"(unsigned (?:char|int|long)|signed char|unsigned|\w+)\s*(?:far\b|huge\b)?\s*(.*)", s, re.S); return self.types[m[1]], m[2]

    def num(self, s):
        s = re.sub(r"[A-Z_]\w*", lambda m: str(self.defs[m[0]]), s); return int(eval(s))

    def declr(self, t, d):
        """apply a declarator to a base type"""
        d = d.strip().replace("far ", "").replace("huge ", "")
        while d.startswith("*"): t = Ty.ptr(t); d = d[1:].strip()
        m = re.match(r"\(\s*\*\s*(\w+)((?:\[[^\]]*\])*)\s*\)\s*((?:\[[^\]]*\])+)$", d)
        if m:
            for x in reversed(re.findall(r"\[([^\]]*)\]", m[3])): t = Ty.arr(t, self.num(x))
            t = Ty.ptr(t)
            for x in reversed(re.findall(r"\[([^\]]*)\]", m[2])): t = Ty.arr(t, self.num(x))
            return m[1], t
        m = re.match(r"(\w*)\s*((?:\[[^\]]*\])*)$", d)
        if not m: raise ValueError("declarator: " + d)
        for x in reversed(re.findall(r"\[([^\]]*)\]", m[2])): t = Ty.arr(t, self.num(x) if x.strip() else 0)
        return m[1], t

    def declarator(self, s): t, d = self.base(s); return self.declr(t, d)

    def parse(self, src):
        src = re.sub(r"/\*.*?\*/", "", src, flags=re.S); src = re.sub(r"//.*", "", src)
        for n, v in re.findall(r"^#define (\w+)[ \t]+([^\n(]+)$", src, re.M):
            try: self.defs[n] = self.num(v)
            except Exception: pass
        src = re.sub(r"^\s*#.*$", "", src, flags=re.M); src = re.sub(r'extern "C" \{(.*?)\n\}', r"\1", src, flags=re.S)
        for m in re.finditer(r"struct (\w+) \{(.*?)\};|([^;{}]+);", src, re.S):
            if m[1]:
                t = self.types.setdefault(m[1], Ty("struct", 0, nm=m[1])); off = 0
                for f in m[2].split(";"):
                    if not f.strip(): continue
                    b, r = self.base(f)
                    for d in self.split(r): n, ft = self.declr(b, d); t.fields.append((off, n, ft)); off += ft.size
                t.size = off; continue
            s = " ".join(m[3].split())
            if not s or s.startswith("typedef"): continue
            q = re.match(r"(.*?)(\w+)\s*\(([^*].*|)\)$", s)
            if q:
                b, r = self.base(q[1] + " "); t = b
                for _ in range(r.count("*")): t = Ty.ptr(t)
                ps = []; ns = []; va = False
                for x in q[3].split(","):
                    x = x.strip()
                    if x in ("", "void"): continue
                    if x == "...": va = True; continue
                    n, pt = self.declarator(x)
                    if pt.k == "arr": pt = Ty.ptr(pt.to)
                    ps.append(pt); ns.append(n or "x")
                self.funcs[q[2]] = Proto(q[2], t, ps, ns, va); continue
            b, r = self.base(s)
            for d in self.split(r): n, t = self.declr(b, d); self.vars[n] = t

    def split(self, r): return [x for x in r.split(",")]


LIB = """
struct REGS { char al; char ah; char bl; char bh; char cl; char ch; char dl; char dh; int si; int di; int cflag; int flags; };
int fgetc(FILE *f); int fputc(int c, FILE *f); FILE *fopen(char *name, char *mode); int fclose(FILE *f); int fread(void *p, int size, int n, FILE *f); int fwrite(void *p, int size, int n, FILE *f);
int fseek(FILE *f, long ofs, int from); long ftell(FILE *f); int printf(char *fmt, ...); int cprintf(char *fmt, ...); int sprintf(char *s, char *fmt, ...); int fprintf(FILE *f, char *fmt, ...); int puts(char *s); int fputs(char *s, FILE *f);
int strlen(char *s); char *strcpy(char *d, char *s); char *strcat(char *d, char *s); int strcmp(char *a, char *b); int toupper(int c); int stricmp(char *a, char *b);
void *memset(void *p, int c, int n); void *memcpy(void *d, void *s, int n); void *farmalloc(long n); void *malloc(int n); void free(void *p); void farfree(void *p); void *new(int n); void delete(void *p);
int getch(void); int kbhit(void); void clrscr(void); void clreol(void); void textcolor(int c); void textbackground(int c); void exit(int n); void delay(int ms); int rand(void); void srand(int n); long time(long *t); void sound(int hz); void nosound(void);
int atexit(void *f); int int86(int n, REGS *in, REGS *out); int access(char *s, int m); int remove(char *s); int unlink(char *s); int atoi(char *s); char *itoa(int v, char *s, int r); long farcoreleft(void); int abs(int n); void randomize(void); double sqrt(double x);
char *fgets(char *s, int n, FILE *f); int ferror(FILE *f); int fscanf(FILE *f, char *fmt, ...); long biostime(int c, long t); int gotoxy(int x, int y); void _setcursortype(int t); char *strchr(char *s, int c); char *strupr(char *s);
"""
