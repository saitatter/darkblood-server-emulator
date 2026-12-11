"""Minimal Lua 5.1 bytecode loader + straight-line VM for data-only chunks (tables of constants).
Usage: python luadata.py FILE.lua  -> prints the resulting globals as JSON."""
import json
import struct
import sys


class R:
    def __init__(self, b):
        self.b, self.p = b, 0

    def u8(self):
        v = self.b[self.p]
        self.p += 1
        return v

    def i32(self):
        v = struct.unpack_from("<i", self.b, self.p)[0]
        self.p += 4
        return v

    def num(self):
        v = struct.unpack_from("<d", self.b, self.p)[0]
        self.p += 8
        return v

    def s(self):
        n = self.i32()
        if n == 0:
            return None
        raw = self.b[self.p:self.p + n - 1]
        self.p += n
        for enc in ("utf-8", "cp936"):
            try:
                return raw.decode(enc)
            except UnicodeDecodeError:
                pass
        return raw.decode("latin-1")


def func(r):
    f = {}
    f["src"] = r.s()
    r.i32(); r.i32()
    f["nups"], f["np"], f["va"], f["ms"] = r.u8(), r.u8(), r.u8(), r.u8()
    f["code"] = [r.i32() & 0xFFFFFFFF for _ in range(r.i32())]
    ks = []
    for _ in range(r.i32()):
        t = r.u8()
        ks.append(None if t == 0 else bool(r.u8()) if t == 1 else r.num() if t == 3 else r.s())
    f["k"] = ks
    f["p"] = [func(r) for _ in range(r.i32())]
    for _ in range(r.i32()):
        r.i32()
    for _ in range(r.i32()):
        r.s(); r.i32(); r.i32()
    for _ in range(r.i32()):
        r.s()
    return f


def norm(v):
    if isinstance(v, float) and v.is_integer():
        return int(v)
    return v


def run(f, G):
    reg = [None] * 256
    K = f["k"]

    def rk(x):
        return K[x - 256] if x >= 256 else reg[x]

    pc = 0
    code = f["code"]
    while pc < len(code):
        i = code[pc]
        pc += 1
        op = i & 0x3F
        a = (i >> 6) & 0xFF
        c = (i >> 14) & 0x1FF
        b = (i >> 23) & 0x1FF
        bx = (i >> 14)
        if op == 0:
            reg[a] = reg[b]
        elif op == 1:
            reg[a] = K[bx]
        elif op == 2:
            reg[a] = bool(b)
            if c:
                pc += 1
        elif op == 3:
            for x in range(a, b + 1):
                reg[x] = None
        elif op == 5:
            reg[a] = G.get(K[bx], 'G:' + str(K[bx]))
        elif op == 7:
            G[K[bx]] = reg[a]
        elif op == 6:
            t = reg[b]
            reg[a] = t.get(norm(rk(c))) if isinstance(t, dict) else None
        elif op == 9:
            reg[a][norm(rk(b))] = rk(c)
        elif op == 10:
            reg[a] = {}
        elif op == 18:
            v = reg[b]
            reg[a] = -v if isinstance(v, (int, float)) else None
        elif op == 11:
            reg[a + 1] = reg[b]
            reg[a] = ("method", str(reg[b])[:40] if not isinstance(reg[b], dict) else "tbl", rk(c))
        elif op == 4:
            reg[a] = None
        elif op == 21:
            reg[a] = "".join(str(reg[x]) for x in range(b, c + 1))
        elif op == 22:
            pc += bx - 131071
        elif op in (12, 13, 14, 15):
            x, y = rk(b), rk(c)
            try:
                reg[a] = {12: x + y, 13: x - y, 14: x * y, 15: x / y}[op]
            except Exception:
                reg[a] = None
        elif op == 34:
            n = b if b else 0
            cc = c if c else code[pc]
            if not c:
                pc += 1
            base = (cc - 1) * 50
            for j in range(1, n + 1):
                reg[a][base + j] = reg[a + j]
        elif op == 30:
            return
        elif op == 36:
            reg[a] = "<closure>"
        elif op == 28:
            fn = reg[a]
            n = (b - 1) if b else 0
            args = [reg[a + 1 + j] for j in range(n)]
            G.setdefault("__calls", []).append([str(fn), args])
            reg[a] = None
        else:
            raise RuntimeError(f"op {op} at {pc}")


def clean(v):
    if isinstance(v, dict):
        return {str(norm(k)): clean(x) for k, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [clean(x) for x in v]
    return norm(v)


if __name__ == "__main__":
    b = open(sys.argv[1], "rb").read()
    r = R(b)
    r.p = 12
    f = func(r)
    G = {}
    run(f, G)
    json.dump(clean(G), sys.stdout, ensure_ascii=False)
