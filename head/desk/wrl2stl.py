#!/usr/bin/env python3
"""Minimal VRML97 -> STL-by-colour for KiCad board exports (Transform/Shape/IndexedFaceSet/Box, DEF/USE).
usage: wrl2stl.py in.wrl outdir  -> outdir/<bucket>.stl, coords in the file's units (KiCad: mm with --units mm)."""
import sys, os, re, numpy as np, trimesh

def tokens(s):
    s = re.sub(r"#[^\n]*", " ", s)
    return re.findall(r'"[^"]*"|[{}\[\]]|[^\s{}\[\],]+', s)

class P:
    def __init__(s, t): s.t, s.i, s.defs = t, 0, {}
    def peek(s): return s.t[s.i] if s.i < len(s.t) else None
    def nxt(s): s.i += 1; return s.t[s.i - 1]
    def node(s):
        t = s.nxt()
        if t == "DEF":
            name = s.nxt(); n = s.node(); s.defs[name] = n; return n
        if t == "USE": return s.defs[s.nxt()]
        if t == "NULL": return None
        assert s.nxt() == "{", t
        n = {"_t": t}
        while s.peek() != "}":
            f = s.nxt(); v = s.peek()
            if v == "[":
                s.nxt(); items = []
                while s.peek() != "]":
                    p = s.peek()
                    if p in ("DEF", "USE") or (s.i + 1 < len(s.t) and s.t[s.i + 1] == "{"): items.append(s.node())
                    else: items.append(s.nxt())
                s.nxt(); n[f] = items
            elif v in ("DEF", "USE") or (s.i + 1 < len(s.t) and s.t[s.i + 1] == "{"): n[f] = s.node()
            else:
                vals = []
                while s.peek() not in ("}",) and not re.match(r"^[A-Za-z_]", s.peek() or "}") or s.peek() in ("TRUE", "FALSE"):
                    vals.append(s.nxt())
                n[f] = vals
        s.nxt(); return n

def rot(ax, a):
    ax = np.array(ax, float); n = np.linalg.norm(ax)
    if n == 0 or a == 0: return np.eye(3)
    x, y, z = ax / n; c, s_, C = np.cos(a), np.sin(a), 1 - np.cos(a)
    return np.array([[c + x*x*C, x*y*C - z*s_, x*z*C + y*s_], [y*x*C + z*s_, c + y*y*C, y*z*C - x*s_], [z*x*C - y*s_, z*y*C + x*s_, c + z*z*C]])

def mat(n):
    f = lambda k, d: [float(v) for v in n.get(k, d)]
    T, R, S = f("translation", [0, 0, 0]), f("rotation", [0, 0, 1, 0]), f("scale", [1, 1, 1])
    M = np.eye(4); M[:3, :3] = rot(R[:3], R[3]) @ np.diag(S); M[:3, 3] = T; return M

out = {}
def walk(n, M):
    if n is None: return
    t = n["_t"]
    if t in ("Transform", "Group"):
        M2 = M @ mat(n) if t == "Transform" else M
        for c in n.get("children", []):
            if isinstance(c, dict): walk(c, M2)
    elif t == "Shape":
        col = (0.5, 0.5, 0.5)
        try: col = tuple(float(v) for v in n["appearance"]["material"]["diffuseColor"])
        except Exception: pass
        g = n.get("geometry")
        if not g: return
        if g["_t"] == "IndexedFaceSet":
            pts = np.array([float(v) for v in g["coord"]["point"]]).reshape(-1, 3)
            idx = [int(v) for v in g["coordIndex"]]; faces, cur = [], []
            for i in idx:
                if i < 0:
                    faces += [[cur[0], cur[k], cur[k + 1]] for k in range(1, len(cur) - 1)]; cur = []
                else: cur.append(i)
            if not faces: return
            m = trimesh.Trimesh(pts, faces, process=False)
        elif g["_t"] == "Box":
            m = trimesh.creation.box([float(v) for v in g["size"]])
        else: return
        m.apply_transform(M); out.setdefault(bucket(col), []).append(m)

def bucket(c):
    r, g, b = c; mx, mn = max(c), min(c)
    if g > r + 0.1 and g > b: return "pcb"
    if mx < 0.25: return "dark"
    if mx - mn < 0.08: return "metal" if mx > 0.6 else "grey"
    if r > 0.6 and b < 0.4: return "gold"
    return "other"

if __name__ == "__main__":
    src, od = sys.argv[1], sys.argv[2]; os.makedirs(od, exist_ok=True)
    p = P(tokens(open(src).read()))
    while p.peek() is not None: walk(p.node(), np.eye(4))
    for k, ms in out.items():
        m = trimesh.util.concatenate(ms); m.export(f"{od}/{k}.stl"); print(k, len(m.faces), m.bounds.round(1).tolist())
