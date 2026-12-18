"""EasyEDA OBJ -> KiCad VRML, aligned to one of nerv's footprints by its pins: the mesh's pin tips (below the board)
are matched to the footprint's drilled pads over 4 rotations x mirror; the best fit sets the transform.
    python3 lib/obj2wrl.py model.obj nerv.pretty/FOOT.kicad_mod out.wrl"""
import math, re, sys
from collections import defaultdict
obj, fpf, out = sys.argv[1:4]   # options: --rot DEG (force), --z0 MM (force the seating plane)
V, mats, faces, cur = [], {}, defaultdict(list), None
name = None
for line in open(obj, errors='ignore'):
    t = line.split()
    if not t: continue
    if t[0] == 'v': V.append(tuple(map(float, t[1:4])))
    elif t[0] == 'newmtl': name = t[1]
    elif t[0] == 'Kd': mats[name] = tuple(map(float, t[1:4]))
    elif t[0] == 'd' and name: pass
    elif t[0] == 'usemtl': cur = t[1]
    elif t[0] == 'f': faces[cur].append([int(x.split('/')[0]) - 1 for x in t[1:]])
# EasyEDA meshes here are z-up but sit at an arbitrary height. Seating plane z0: the lowest z at which the mesh
# spans more than half its full width (pins are thin, the body is wide); shift it to z = 0 (board top).
P = list(V)
W0 = max(p[0] for p in P) - min(p[0] for p in P); H0 = max(p[1] for p in P) - min(p[1] for p in P)
def widest(sl):                                   # widest connected blob in a z-slice, 0.5 mm occupancy grid
    cells = {(round(q[0] * 2), round(q[1] * 2)) for q in sl}; seen, best = set(), 0
    for c in cells:
        if c in seen: continue
        st, comp = [c], []; seen.add(c)
        while st:
            x, y = st.pop(); comp.append((x, y))
            for n in ((x + i, y + j) for i in (-2, -1, 0, 1, 2) for j in (-2, -1, 0, 1, 2)):
                if n in cells and n not in seen: seen.add(n); st.append(n)
        best = max(best, (max(c[0] for c in comp) - min(c[0] for c in comp)) / 2, (max(c[1] for c in comp) - min(c[1] for c in comp)) / 2)
    return best
# pins: the pin tips (within 1 mm of the lowest point), grouped by 1 mm proximity; centre = bbox middle
zl = min(p[2] for p in P)
G = []
for v in (p for p in P if p[2] < zl + 1.0):
    hit = [g for g in G if any(math.dist(v[:2], w[:2]) < 1.0 for w in g)]
    if hit:
        for g in hit[1:]: hit[0] += g; G.remove(g)
        hit[0].append(v)
    else: G.append([v])
groups = [[((min(v[0] for v in g) + max(v[0] for v in g)) / 2, (min(v[1] for v in g) + max(v[1] for v in g)) / 2), g] for g in G]
mpins = [g[0] for g in groups]
z0 = min((p[2] for p in P if p[2] > zl + 1.0 and all(math.dist(p[:2], c) > 2.0 for c in mpins)), default=0.0)
if '--z0' in sys.argv: z0 = float(sys.argv[sys.argv.index('--z0') + 1])
P = [(x, y, z - z0) for x, y, z in P]
fp = open(fpf).read()
pads = [(float(x), -float(y)) for x, y in re.findall(r'\(pad "[^"]*" thru_hole \w+\s*\(at ([-\d.]+) ([-\d.]+)', fp)]   # model space: y up
def tr(p, a, m):
    x, y = (-p[0], p[1]) if m else (p[0], p[1]); r = math.radians(a)
    return (x * math.cos(r) - y * math.sin(r), x * math.sin(r) + y * math.cos(r))
best = None
for m in (0, 1):
    for a in ((int(sys.argv[sys.argv.index('--rot') + 1]),) if '--rot' in sys.argv else (0, 90, 180, 270)):
        q = [tr(p, a, m) for p in mpins]
        # translation: try aligning each model pin to each pad, keep the best nearest-neighbour fit
        for qi in q:
            for pd in pads:
                d = (pd[0] - qi[0], pd[1] - qi[1])
                err = sum(min(math.dist((x + d[0], y + d[1]), pp) for pp in pads) for x, y in q) / len(q)
                miss = sum(1 for pp in pads if min(math.dist((x + d[0], y + d[1]), pp) for x, y in q) > 1.0)
                s = err + 2 * miss
                if not best or s < best[0]: best = (s, m, a, d, err, miss)
s, m, a, d, err, miss = best
if '--fit' in sys.argv:          # centre the body (above the board) on the footprint courtyard instead of on the pins
    cy = [(float(x), -float(y)) for x, y in re.findall(r'\((?:start|end) ([-\d.]+) ([-\d.]+)\)[^()]*\(stroke[^()]*\([^()]*\)[^()]*\([^()]*\)\)\s*\(layer "F\.CrtYd"', fp)]
    if not cy:
        cy = [(float(x), -float(y)) for x, y in re.findall(r'\((?:start|end) ([-\d.]+) ([-\d.]+)\)', fp[fp.find('F.CrtYd') - 300: fp.find('F.CrtYd')])]
    body = [tr(p, a, m) for p in P if p[2] > 0.5]
    bc = ((min(b[0] for b in body) + max(b[0] for b in body)) / 2, (min(b[1] for b in body) + max(b[1] for b in body)) / 2)
    cc = ((min(c[0] for c in cy) + max(c[0] for c in cy)) / 2, (min(c[1] for c in cy) + max(c[1] for c in cy)) / 2)
    d = (cc[0] - bc[0], cc[1] - bc[1])
if '--shift' in sys.argv:
    i = sys.argv.index('--shift'); d = (float(sys.argv[i + 1]), float(sys.argv[i + 2]))
print('seat z0 %.2f; ' % z0, end=''); print('%s: %d mesh pins, %d pads; mirror %d rot %d shift (%.2f, %.2f); mean pin error %.2f mm, pads unmatched %d'
      % (out.split('/')[-1], len(mpins), len(pads), m, a, d[0], d[1], err, miss))
# board top is z = 0: the seating plane is where the body starts (lowest non-pin z); EasyEDA puts it at 0 already
u = 1 / 2.54
_b = [tr(p, a, m) for p in P if p[2] > 0.3]
print('  body bbox in footprint coords (x0 y0 x1 y1, y down): %.2f %.2f %.2f %.2f; height %.2f'
      % (min(q[0] for q in _b) + d[0], -(max(q[1] for q in _b) + d[1]), max(q[0] for q in _b) + d[0], -(min(q[1] for q in _b) + d[1]), max(p[2] for p in P)))
def X(p):
    x, y = tr(p, a, m); return ((x + d[0]) * u, (y + d[1]) * u, p[2] * u)
pts = [X(p) for p in P]
w = ['#VRML V2.0 utf8']
for mat, fs in faces.items():
    used = sorted({i for f in fs for i in f}); idx = {v: k for k, v in enumerate(used)}
    kd = mats.get(mat, (0.6, 0.6, 0.6))
    flip = (lambda f: f[::-1]) if m else (lambda f: f)
    w.append('Shape { appearance Appearance { material Material { diffuseColor %.3f %.3f %.3f specularColor 0.25 0.25 0.25 shininess 0.35 } }' % kd)
    w.append(' geometry IndexedFaceSet { solid FALSE coord Coordinate { point [ %s ] }' % ', '.join('%.4f %.4f %.4f' % pts[i] for i in used))
    w.append(' coordIndex [ %s ] } }' % ', '.join(','.join(str(idx[i]) for i in flip(f)) + ',-1' for f in fs))
open(out, 'w').write('\n'.join(w) + '\n')
