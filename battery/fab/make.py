"""hart proto fab package: mini / pro / max -> files a print shop and the Cleveland bench can use.

    python3 battery/fab/make.py      (needs numpy trimesh manifold3d shapely ezdxf, as rose body/fab/make.py)

Per pack, in fab/<pack>/:
  case-base.stl, case-lid.stl   PA12 MJF (or PETG-CF on the P1S for fit checks). 2.5 mm wall, base/lid split with a
                                gasket groove (1.6 x 1.2 mm, for 1.5 mm silicone cord), 4 x M3 heat-set bosses, 2 guide rails,
                                pawl keeper notch, connector window, 5 LED windows + button hole, Ø8 vent seat, relief panel.
  holder-<n>.stl                cell holders: Ø21.4 pockets 4 deep, Ø16 weld window, 22.0 pitch.
  strips.dxf                    every cell link, true size, layer per face (A = -y / bottom, B = +y / top); 0.3 Cu + 0.1 Ni clad
                                (mini: 0.15 Ni). Sense tab on each link. Layer NOTE carries the node numbers.
  wiring.csv                    series order: node, cells, face, link, sense lead -> BMS pin.
  fit.txt                       clearances and print-bed check.
STUDY-GRADE: dimensions of the BMS board, AS150U panel cut-out and button are ESTIMATES until parts are in hand.
"""
import os, csv, json
import numpy as np, trimesh, ezdxf
from manifold3d import Manifold

HERE = os.path.dirname(os.path.abspath(__file__))
P, CD, CH = 22.0, 21.0, 70.0            # holder pitch, cell dia, cell length (Molicel P50B: 21.0 x 70.0 nominal)
POCKET, WIN, HT = 21.4, 16.0, 6.0       # pocket dia (+0.4), weld window, holder thickness
W, BED = 2.5, 250.0                      # case wall, Bambu P1S bed
AS150 = (32.0, 18.0)                     # [est] AS150U panel cut-out w x h, confirm on the part
BMS = {'mini': (40.0, 20.0, 4.0), 'pro': (110.0, 66.0, 11.0), 'max': (110.0, 66.0, 11.0)}   # [est] Daly K: no dims found

def box(a, b):
    a, b = np.array(a, float), np.array(b, float)
    return Manifold.cube(list(b - a)).translate(list(a))

def cyl(r, h, c, axis='z'):
    m = Manifold.cylinder(h, r, r, 48)
    if axis == 'y':
        m = m.rotate([-90.0, 0.0, 0.0])
    elif axis == 'x':
        m = m.rotate([0.0, 90.0, 0.0])
    return m.translate(list(c))

def U(ms):
    out = ms[0]
    for m in ms[1:]:
        out = out + m
    return out

def stl(m, path):
    mm = m.to_mesh()
    trimesh.Trimesh(vertices=np.asarray(mm.vert_properties)[:, :3], faces=np.asarray(mm.tri_verts)).export(path)

# ---- layouts: cell centres + axis + series order (list of groups, each group = cells in parallel) ----------------
def layout(name):
    if name == 'mini':                                     # 2 cells lying along y, side by side in x
        cells = [(i, 0, 0) for i in range(2)]
        order = [[0], [1]]
        grid, axis = (2, 1, 1), 'y'
    elif name == 'pro':                                    # 6 (x) x 2 tiers (z), lying along y; serpentine
        cells = [(i, 0, k) for k in range(2) for i in range(6)]
        idx = {c: n for n, c in enumerate(cells)}
        order = [[idx[(i, 0, 0)]] for i in range(6)] + [[idx[(i, 0, 1)]] for i in reversed(range(6))]
        grid, axis = (6, 1, 2), 'y'
    else:                                                  # max: 4 (x) x 3 (y) x 2 tiers, upright; pairs along x
        cells = [(i, j, k) for k in range(2) for j in range(3) for i in range(4)]
        idx = {c: n for n, c in enumerate(cells)}
        order = []
        for k in range(2):
            js = range(3) if k == 0 else reversed(range(3))
            for j in js:
                pairs = [(0, 1), (2, 3)] if (j % 2 == 0) == (k == 0) else [(2, 3), (0, 1)]
                for a, b in pairs:
                    order.append([idx[(a, j, k)], idx[(b, j, k)]])
        grid, axis = (4, 3, 2), 'z'
    return cells, order, grid, axis

def build(name):
    cells, order, (nx, ny, nz), axis = layout(name)
    out = os.path.join(HERE, name); os.makedirs(out, exist_ok=True)
    g = 3.5                                                # holder-to-wall gap: clears the 3 mm gasket lips
    xe = 9.0                                               # -x end zone for the screw bosses
    if axis == 'y':
        ix, iy, iz = nx * P + 2 * 1.5, CH + 2 * (HT - 4.0) + 2 * 1.0, nz * P + 2 * 1.5     # cell block incl. holders + strip
        top = BMS[name][2] + 3.0 if name != 'mini' else 0.0
        endx = 22.0 if name != 'mini' else 16.0            # fuse + connector zone at +x (mini: protect board at -x)
        L, Wd, H = 2 * W + 2 * g + ix + endx + xe, 2 * W + 2 * g + iy, 2 * W + 2 * g + iz + top
        c0 = np.array([W + g + xe + 1.5 + P / 2 + (12.0 if name == 'mini' else 0.0), W + g + (HT - 4.0) + 1.0, W + g + 1.5 + P / 2])
        cen = lambda c: c0 + np.array([c[0] * P, 0.0, c[2] * P])
    else:
        ix, iy, iz = nx * P + 3.0, ny * P + 3.0, nz * (CH + 2 * (HT - 4.0) + 2.0) + 4.0
        bmsx = BMS[name][2] + 4.0 + 12.0                   # BMS upright on the +x face, connector below it
        L, Wd, H = 2 * W + 2 * g + ix + bmsx + xe, 2 * W + 2 * g + iy, 2 * W + 2 * g + iz
        c0 = np.array([W + g + xe + 1.5 + P / 2, W + g + 1.5 + P / 2, W + g + 2.0 + (HT - 4.0) + 1.0])
        cen = lambda c: c0 + np.array([c[0] * P, c[1] * P, c[2] * (CH + 2 * (HT - 4.0) + 2.0 + 4.0)])
    zs = H - 14.0

    # ---- case base + lid ----------------------------------------------------------------------------------------
    outer, inner = box((0, 0, 0), (L, Wd, H)), box((W, W, W), (L - W, Wd - W, H - W))
    shell = outer - inner
    lip = box((W, W, zs - 6.0), (L - W, Wd - W, zs)) - box((W + 3.0, W + 3.0, zs - 6.1), (L - W - 3.0, Wd - W - 3.0, zs + 0.1))
    groove = box((W + 0.7, W + 0.7, zs - 1.2), (L - W - 0.7, Wd - W - 0.7, zs + 0.1)) - box((W + 2.3, W + 2.3, zs - 1.3), (L - W - 2.3, Wd - W - 2.3, zs + 0.2))
    bosses = U([cyl(3.5, zs - W, (x, y, W)) - cyl(2.0, 8.0, (x, y, zs - 7.9)) for x in (W + 4.0, L - W - 4.0) for y in (W + 4.0, Wd - W - 4.0)])
    rails = U([box((6.0, y, -3.0), (L - 14.0, y + 6.0, 0.01)) for y in (Wd * 0.15, Wd * 0.85 - 6.0)])
    notch = box((8.0, Wd * 0.4, -3.1), (16.0, Wd * 0.6, 1.2))
    cz = (H * 0.30, H * 0.30 + AS150[1]) if axis == 'y' else (W + 8.0, W + 8.0 + AS150[1])
    conn = box((L - W - 1.0, Wd / 2 - AS150[0] / 2, cz[0]), (L + 1.0, Wd / 2 + AS150[0] / 2, cz[1]))
    leds = U([cyl(1.6, W + 2.0, (10.0 + i * 6.0, -1.0, zs - 6.0), 'y') for i in range(5)] + [cyl(3.1, W + 2.0, (44.0, -1.0, zs - 6.0), 'y')])
    vent = cyl(4.0, W + 2.0, (L * 0.85, -1.0, H * 0.45), 'y')
    relief = box((L * 0.3, Wd - 1.5, H * 0.2), (L * 0.6, Wd + 1.0, zs - 8.0))      # thins the +y wall to 1.0 mm
    base = ((shell - box((-1, -1, zs), (L + 1, Wd + 1, H + 1))) + lip + bosses + rails) - groove - notch - conn - leds - vent - relief
    lid = shell - box((-1, -1, -1), (L + 1, Wd + 1, zs)) - U([cyl(1.7, 20.0, (x, y, zs - 1.0)) for x in (W + 4.0, L - W - 4.0) for y in (W + 4.0, Wd - W - 4.0)])
    tongue = box((W + 0.95, W + 0.95, zs - 0.9), (L - W - 0.95, Wd - W - 0.95, zs + 0.6)) - box((W + 2.05, W + 2.05, zs - 1.0), (L - W - 2.05, Wd - W - 2.05, zs + 0.7))
    lidlip = box((W - 0.1, W - 0.1, zs), (L - W + 0.1, Wd - W + 0.1, zs + 4.0)) - box((W + 3.0, W + 3.0, zs - 0.1), (L - W - 3.0, Wd - W - 3.0, zs + 4.1))
    lid = lid + lidlip + tongue - cyl(3.1, W + 2.0, (8.0, Wd / 2, H - W - 1.0))        # latch-button pushrod hole
    stl(base, os.path.join(out, 'case-base.stl')); stl(lid, os.path.join(out, 'case-lid.stl'))

    # ---- holders --------------------------------------------------------------------------------------------------
    holders = []
    if axis == 'y':
        for side, y in (('a', c0[1] - (HT - 4.0) - 1.0), ('b', c0[1] + CH - 4.0)):
            plate = box((c0[0] - P / 2 - 1.5, y, c0[2] - P / 2 - 1.5), (c0[0] + (nx - 0.5) * P + 1.5, y + HT, c0[2] + (nz - 0.5) * P + 1.5))
            cut = []
            for c in cells:
                p = cen(c)
                if side == 'a':
                    cut += [cyl(POCKET / 2, 4.01, (p[0], y + HT - 4.0, p[2]), 'y'), cyl(WIN / 2, HT + 1, (p[0], y - 0.5, p[2]), 'y')]
                else:
                    cut += [cyl(POCKET / 2, 4.01, (p[0], y - 0.01, p[2]), 'y'), cyl(WIN / 2, HT + 1, (p[0], y - 0.5, p[2]), 'y')]
            holders.append((side, plate - U(cut)))
    else:
        for k in range(nz):
            for side in ('a', 'b'):
                z = cen((0, 0, k))[2] - (HT - 4.0) - 1.0 if side == 'a' else cen((0, 0, k))[2] + CH - 4.0
                plate = box((c0[0] - P / 2 - 1.5, c0[1] - P / 2 - 1.5, z), (c0[0] + (nx - 0.5) * P + 1.5, c0[1] + (ny - 0.5) * P + 1.5, z + HT))
                cut = []
                for c in cells:
                    if c[2] != k:
                        continue
                    p = cen(c)
                    pz = z + HT - 4.0 if side == 'a' else z - 0.01
                    cut += [cyl(POCKET / 2, 4.01, (p[0], p[1], pz)), cyl(WIN / 2, HT + 1, (p[0], p[1], z - 0.5))]
                holders.append((f't{k}{side}', plate - U(cut)))
    for tag, h in holders:
        stl(h, os.path.join(out, f'holder-{tag}.stl'))

    # ---- strips + wiring ------------------------------------------------------------------------------------------
    doc = ezdxf.new(); msp = doc.modelspace()
    for lay in ('FACE_A', 'FACE_B', 'NOTE'):
        doc.layers.add(lay)
    rows = []
    sw = 8.0 if name == 'mini' else (10.0 if name == 'pro' else 14.0)
    # polarity: group n's + face alternates A/B (within a tier); max tiers cross with a side tail (noted)
    def face_of(n):
        return 'B' if n % 2 == 0 else 'A'
    def flat(c):                                         # 2-D coordinates on the strip face
        p = cen(c)
        return (p[0], p[2]) if axis == 'y' else (p[0], p[1])
    ox = {'A': 0.0, 'B': (nx + 2) * P}                   # lay faces side by side in the DXF
    for n in range(len(order) - 1):
        f = face_of(n)
        pts = [flat(cells[c]) for c in order[n] + order[n + 1]]
        tier_cross = axis == 'z' and cells[order[n][0]][2] != cells[order[n + 1][0]][2]
        xs, ys = [q[0] for q in pts], [q[1] for q in pts]
        x0, x1, y0, y1 = min(xs) - sw / 2, max(xs) + sw / 2, min(ys) - sw / 2, max(ys) + sw / 2
        if not tier_cross:
            msp.add_lwpolyline([(x0 + ox[f], y0), (x1 + ox[f], y0), (x1 + ox[f], y1), (x0 + ox[f], y1)], close=True, dxfattribs={'layer': 'FACE_' + f})
            msp.add_lwpolyline([(x1 + ox[f], (y0 + y1) / 2 - 2), (x1 + 8 + ox[f], (y0 + y1) / 2 - 2), (x1 + 8 + ox[f], (y0 + y1) / 2 + 2), (x1 + ox[f], (y0 + y1) / 2 + 2)], close=True, dxfattribs={'layer': 'FACE_' + f})
        msp.add_text(f'N{n + 1}', dxfattribs={'layer': 'NOTE', 'height': 3.0}).set_placement(((x0 + x1) / 2 + ox[f], (y0 + y1) / 2))
        rows.append(dict(node=n + 1, from_group=order[n], to_group=order[n + 1], face=f,
                         link='tier-crossing tail (side strap, bolted)' if tier_cross else f'{sw:.0f} mm strip',
                         sense=f'BMS B{n + 1}' ))
    rows.insert(0, dict(node=0, from_group='-', to_group=order[0], face='A', link='B- main lead 10 AWG' if name != 'mini' else 'B- 16 AWG', sense='BMS B0 / B-'))
    rows.append(dict(node=len(order), from_group=order[-1], to_group='-', face=face_of(len(order) - 1), link='B+ main lead via fuse to connector', sense=f'BMS B{len(order)}'))
    doc.saveas(os.path.join(out, 'strips.dxf'))
    with open(os.path.join(out, 'wiring.csv'), 'w', newline='') as fh:
        w = csv.DictWriter(fh, fieldnames=list(rows[0])); w.writeheader(); w.writerows(rows)

    # ---- interference: holders + cells vs case base and lid (must be ~0) ----------------------------------------
    cellm = U([cyl(CD / 2, CH, cen(c) if axis == 'z' else tuple(cen(c)), axis) for c in cells])
    hm = U([h for _, h in holders]) + cellm
    clash = dict(base=round((hm ^ base).volume() / 1000, 2), lid=round((hm ^ lid).volume() / 1000, 2))
    # ---- fit check ------------------------------------------------------------------------------------------------
    fits = max(L, Wd, H) <= BED
    rep = dict(pack=name, outer_mm=[round(L, 1), round(Wd, 1), round(H, 1)], split_z=round(zs, 1), series=len(order),
               parallel=len(order[0]), cells=len(cells), holders=[t for t, _ in holders], fits_P1S=fits, clash_cm3=clash,
               base_vol_cm3=round(base.volume() / 1000, 1), lid_vol_cm3=round(lid.volume() / 1000, 1))
    json.dump(rep, open(os.path.join(out, 'fit.json'), 'w'), indent=1)
    return rep

if __name__ == '__main__':
    for n in ('mini', 'pro', 'max'):
        print(build(n))
