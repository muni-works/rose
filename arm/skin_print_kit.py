"""Print files for the kit-frame lymb skin (B' one-piece sleeves), one watertight STL per part, world-zero mm.

    ROSE_ARM=lymb-mini uv run -q --python 3.12 --with numpy --with scipy --with manifold3d==3.2.1 --with trimesh \
        --with rtree --with networkx --with scikit-image --with pillow python arm/skin_print_kit.py [OUTDIR]
    (ROSE_ARM=v10 [ROSE_ARM_TWIN_SH=1] for the lymb / max; default OUTDIR skin-stl/print-kit/<arm>)

skin_print.py is the fork skin's (y = 0 halves, C-clips over the holder plates); the kit skin has neither, so this is its
own path (2026-12-18). Every part starts from the render skin itself (skin_v10.skin_meshes(), every ID feature on) and is
hollowed to a true wall:
  hollow   voxelised at RES mm, a distance field from the part's outer surface, the inner skin at WALL. A part is open
           where the frame passes through it: inside its drum seams (the joint's seam cylinder) and past its flat
           axial ends (J3 / J1 / the tool end) - those faces aren't walls, so they don't count as surface.
  slit     B' (LYMB-SKIN-DFM.md): each link sleeve is cut right through on y = 0 on its inner face (arm -z), SLIT wide.
  lap      a LAP-thick tongue under the slit, LAP_W each side: joined to the -y edge, GAP clear of the +y edge.
  magnets  bosses on both slit faces, pockets for 6 x 2 discs facing each other across the slit, as many as the
           sleeve's length takes (one per ~45 mm), only where the boss clears the frame by CLEAR.
Every feature is checked against the frame (rose_fork.build() prims at zero pose): nothing comes closer than CLEAR.
Modelled, not printed; the wall / gap values are MJF PA12 rules of thumb, not a service's quote.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np
import trimesh
from manifold3d import Manifold, Mesh, OpType
from PIL import Image, ImageDraw
from scipy import ndimage
from skimage import measure
import rose_fork as F
import skin_v10 as S
import audit as A

WALL, RES = 1.2, 0.3
SLIT, LAP, LAP_W, GAP = 0.5, 1.0, 2.25, 0.2
MAG_D, MAG_T, BOSS_R, BOSS_DEPTH, MAG_PITCH = 6.2, 2.2, 4.6, 8.4, 45.0
CLEAR = 0.8
SLEEVES = ('upper', 'upperd', 'fore', 'fored', 'wrist')
HOLLOW = SLEEVES + ('turret', 'desk-puck', 'ring-J7', 'ring-J3', 'ring-J5')
SOLID = ('insert-',)          # 0.5 mm fork inserts: printed solid as they are


def man(t):
    return Manifold(Mesh(vert_properties=np.asarray(t.vertices, np.float32), tri_verts=np.asarray(t.faces, np.uint32)))


def tm(m):
    g = m.to_mesh()
    return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts), process=False)


def box(lo, hi):
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    return Manifold.cube((hi - lo).tolist()).translate(lo.tolist())


def cyl_y(c, r, half=400.0, n=128):
    return Manifold.cylinder(2 * half, r, r, n).rotate([-90.0, 0.0, 0.0]).translate([c[0], c[1] - half, c[2]])


def voxels(W, res, pad=4):
    """Boolean occupancy of manifold W on a grid (x, y, z), by slicing at each z and rasterising (even-odd)."""
    lo, hi = np.array(W.bounding_box()[:3]), np.array(W.bounding_box()[3:])
    lo, hi = lo - pad * res, hi + pad * res
    n = np.ceil((hi - lo) / res).astype(int) + 1
    occ = np.zeros(n, bool)
    for k in range(n[2]):
        z = lo[2] + k * res
        polys = W.slice(z).to_polygons()
        if not len(polys):
            continue
        img = Image.new('1', (int(n[0]), int(n[1])), 0)
        for P in polys:
            P = np.asarray(P)
            q = [((x - lo[0]) / res, (y - lo[1]) / res) for x, y in P]
            m = Image.new('1', img.size, 0)
            ImageDraw.Draw(m).polygon(q, fill=1)
            img = Image.fromarray(np.logical_xor(np.array(img), np.array(m)))
        occ[:, :, k] = np.array(img).T
    return occ, lo


def hollow(W, opens, axis, wall=WALL, res=RES):
    """W minus its inner region (>= wall from every real surface). opens: [('cyl', c, r)] seam cylinders about y."""
    occ, lo = voxels(W, res)
    n = occ.shape
    xs = [lo[i] + np.arange(n[i]) * res for i in range(3)]
    open_ = np.zeros(n, bool)
    X, Y, Z = np.meshgrid(*xs, indexing='ij')
    force = np.zeros(n, bool)
    for kind, c, r in opens:
        if kind == 'cyl':
            open_ |= (X - c[0]) ** 2 + (Z - c[2]) ** 2 < (r + 0.3) ** 2
        else:   # 'bore': (x0, zs), r - the turning tool disc passes the wrist's end: hollow right out to the lip's bore
            m_ = (X > c[0]) & (Y ** 2 + (Z - c[1]) ** 2 < r ** 2)
            open_ |= m_
            force |= m_
    # past the flat axial ends: the solid's first / last occupied slice along `axis`
    filled = np.where(occ.any(axis=tuple(i for i in range(3) if i != axis)))[0]
    a0, a1 = filled.min(), filled.max()
    sl = [slice(None)] * 3
    sl[axis] = slice(0, a0)
    open_[tuple(sl)] = True
    sl[axis] = slice(a1 + 1, None)
    open_[tuple(sl)] = True
    src = ~occ & ~open_
    # keep a frame of real surface round the grid so the inner surface closes
    src[0, :, :] = src[-1, :, :] = src[:, 0, :] = src[:, -1, :] = src[:, :, 0] = src[:, :, -1] = True
    d = ndimage.distance_transform_edt(~src, sampling=res)
    d[force & ~src] = np.maximum(d[force & ~src], wall + 2 * res)
    v, f, _, _ = measure.marching_cubes(d, level=wall, spacing=(res, res, res))
    inner = trimesh.Trimesh(v + lo, f[:, ::-1], process=True)
    inner.merge_vertices()
    if inner.volume < 0:
        inner.invert()
    Mi = man(inner)
    if Mi.status().name != 'NoError' or Mi.volume() <= 0:
        raise SystemExit('inner surface not manifold: %s' % Mi.status())
    return W - Mi


# ------------------------------------------------------------------ the frame, for clearance
def frame_points(step=0.003):
    pts = []
    for p in F.build():
        if p[1] in ('printed',):
            continue
        pts.append(np.array(F.Gm.prim_points(p[:7], step=step)) * 1e3)
    return np.concatenate(pts)


SOL = None


def frame_hit(M, clear=CLEAR, tree=None):
    """Closest approach (mm) of manifold M's surface to the frame, and whether any vertex sits inside a frame solid."""
    V = np.asarray(M.to_mesh().vert_properties)[:, :3]
    if not len(V):
        return 1e9, False
    d, _ = tree.query(V)
    inside = False
    for v in V[d < 5.0][::2] / 1e3:
        for s in SOL:
            if all(s.lo[k] - 1e-3 <= v[k] <= s.hi[k] + 1e-3 for k in range(3)) and s.depth(tuple(v)) > 1e-4:
                inside = True
                break
        if inside:
            break
    return float(d.min()), inside


def slit_features(W, name, zs, tree):
    """Cut the slit through, add the lap and magnet bosses. Returns (part, notes)."""
    notes = []
    bb = W.bounding_box()
    x0, x1 = bb[0], bb[3]
    V = np.asarray(W.to_mesh().vert_properties)[:, :3]
    R_ = max(float(np.hypot(V[:, 1], V[:, 2] - zs).mean()), 5.0)
    def scaled(dr):     # the part shrunk toward the arm axis by dr (an inset, close enough on a ~40 mm section)
        k = 1.0 - dr / R_
        return W.translate([0.0, 0.0, -zs]).scale([1.0, k, k]).translate([0.0, 0.0, zs])
    below = box([x0 - 5, -50, zs - 300], [x1 + 5, 50, zs])
    W = W - (box([x0 - 5, -SLIT / 2, zs - 300], [x1 + 5, SLIT / 2, zs]))
    band_f = (scaled(WALL - 0.1) - scaled(WALL + LAP)) ^ box([x0, -LAP_W - SLIT / 2, zs - 300], [x1, 0.0, zs])
    band_g = (scaled(WALL + GAP) - scaled(WALL + LAP)) ^ box([x0, 0.0, zs - 300], [x1, LAP_W + SLIT / 2, zs])
    lap = (band_f + band_g) ^ below
    # the lap stays off the seams (and so off the drums) by 1 mm
    lap = lap ^ scaled(0.0)
    # the lap in 5 mm stretches: keep only those that clear the frame by CLEAR (e.g. the tool disc under the wrist's lip)
    keep, drop = [], []
    for xa in np.arange(x0, x1, 5.0):
        seg = lap ^ box([xa, -50, zs - 300], [xa + 5.0, 50, zs])
        if seg.is_empty():
            continue
        d, ins = frame_hit(seg, tree=tree)
        (drop if (ins or d < CLEAR) else keep).append((xa, seg))
    if drop:
        notes.append('lap left off over x %s (frame within %.1f mm)' % (', '.join('%.0f' % x for x, _ in drop), CLEAR))
    if keep:
        W = W + Manifold.batch_boolean([g for _, g in keep], OpType.Add)
    # magnets: candidate stations along the slit
    n = max(1, int(round((x1 - x0) / MAG_PITCH)))
    xs = [x0 + (i + 0.5) * (x1 - x0) / n for i in range(n)]
    placed = []
    for xm in xs:
        for dx in (0.0, 4.0, -4.0, 8.0, -8.0, 12.0, -12.0):
            x = xm + dx
            sec = V[np.abs(V[:, 0] - x) < 1.0]
            if not len(sec) or abs(x - x0) < BOSS_R + 3 or abs(x1 - x) < BOSS_R + 3:
                continue
            zb = sec[np.abs(sec[:, 1]) < 3.0][:, 2].min() if (np.abs(sec[:, 1]) < 3.0).any() else None
            if zb is None or zb > zs - 10:
                continue
            zc = zb + BOSS_DEPTH / 2 + 0.4
            boss = (Manifold.cylinder(2 * 4.0 + SLIT, BOSS_R, BOSS_R, 48).rotate([-90.0, 0.0, 0.0])
                    .translate([x, -4.0 - SLIT / 2, zc])) ^ scaled(0.3)
            boss = boss - box([x - 20, -SLIT / 2, zs - 300], [x + 20, SLIT / 2, zs])
            d, ins = frame_hit(boss, tree=tree)
            if ins or d < CLEAR:
                continue
            pockets = Manifold.batch_boolean([
                Manifold.cylinder(MAG_T, MAG_D / 2, MAG_D / 2, 48).rotate([-90.0, 0.0, 0.0]).translate([x, sg_y, zc])
                for sg_y in (-SLIT / 2 - MAG_T, SLIT / 2)], OpType.Add)
            W = (W + boss) - pockets
            placed.append(round(x, 1))
            break
    notes.append('magnets at x %s (pairs of 6 x 2 N52 discs across the slit)' % placed if placed else 'no magnet station clears the frame')
    return W, notes, len(placed)


def trim_to_clear(M, tree, clear=CLEAR):
    """Drop the lap wherever the frame is within `clear`: subtract small boxes round each offending frame point."""
    V = np.asarray(M.to_mesh().vert_properties)[:, :3]
    d, i = tree.query(V)
    bad = tree.data[np.unique(i[d < clear + 2.0])]
    if not len(bad):
        return M
    cut = Manifold.batch_boolean([box(p - (clear + 2.0), p + (clear + 2.0)) for p in bad[::3]], OpType.Add)
    return M - cut


def main(out):
    global SOL
    from scipy.spatial import cKDTree
    os.makedirs(out, exist_ok=True)
    parts = S.skin_meshes()
    J = S.LOFTS['_misc']['J']
    Rs = S.LOFTS['_misc']['Rp']
    zs = S.LOFTS['_misc']['zs']
    seams = {k: (np.asarray(v, float), Rs[k] + 1.0) for k, v in J.items()}   # the seam cylinder sits at the drum radius + its gap
    for k, L in S.LOFTS.items():
        if isinstance(L, dict) and 'seams' in L:
            for c, ax, r in L['seams']:
                for jn, (cc, _) in list(seams.items()):
                    if np.allclose(cc, c):
                        seams[jn] = (cc, float(r))
    SOL = [A.Solid(i, p) for i, p in enumerate(F.build()) if p[1] not in ('printed',)]
    tree = cKDTree(frame_points())
    rows = []
    for nm, link, m, mat in parts:
        if not (nm in HOLLOW or nm.startswith(SOLID)) or (os.environ.get('SKIN_PRINT_ONLY') and nm not in os.environ['SKIN_PRINT_ONLY'].split(',')):
            continue
        W = man(m.copy().apply_translation(np.array(F.ORIGIN[link]) * 1e3))
        notes, mags = [], 0
        if nm in HOLLOW:
            axis = 2 if nm in ('turret', 'desk-puck') else 0
            bb = W.bounding_box()
            opens = [('cyl', c, r) for c, r in seams.values()
                     if bb[0] - r < c[0] < bb[3] + r and bb[2] - r < c[2] < bb[5] + r]
            if nm in SLEEVES and '_lip' in S.LOFTS and bb[3] >= S.LOFTS['_lip']['x1'] - 1.0:   # the sleeve carrying the tool lip (wrist; the forearm without J6)
                opens.append(('bore', (S.LOFTS['_misc']['xt'] - 4.0, zs), float(S.LOFTS['_lip']['rb'])))
            W = hollow(W, opens, axis)
        if nm in SLEEVES:
            W, n2, mags = slit_features(W, nm, zs, tree)
            notes += n2
        d, ins = frame_hit(W, tree=tree)
        t = tm(W)
        fn = '%s.stl' % nm
        t.export(os.path.join(out, fn))
        rows.append(dict(part=nm, file=fn, link=link, cm3=round(W.volume() / 1e3, 1), watertight=bool(t.is_watertight),
                         min_frame_gap_mm=round(d, 2), touches_frame=bool(ins), magnets=mags, notes=notes))
        print('%-12s %6.1f cm3  wt %-5s  frame gap %5.2f mm%s  %s' % (nm, rows[-1]['cm3'], t.is_watertight, d,
                                                                    ' INSIDE' if ins else '', '; '.join(notes)))
    json.dump(rows, open(os.path.join(out, 'parts.json'), 'w'), indent=1)


if __name__ == '__main__':
    main(os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, 'skin-stl', 'print-kit', os.environ.get('ROSE_ARM', 'v10') + ('-max' if os.environ.get('ROSE_ARM_TWIN_SH') else ''))))
