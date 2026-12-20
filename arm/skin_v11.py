"""lymb v11 skin: T2 cup joints (study/v11-architecture/T2_SPEC.md), RENDER + CHECKS ONLY.

One mono shell. Each link is a loft of superellipse sections (exponent 3) along its own axis, each section spanning
the side profile's [lo, hi] in depth and w(x) in width (t2_profiles.js, cosine-eased). A link's proximal end is a
knob: the x = 0 section revolved about the joint axis, so it closes as a disc. Its distal end is a cup round the
child's knob: cut by one cylinder coaxial with the joint, r = knob + 3 mm, so the 3 mm gap is the same at every angle.
The cup keeps only the back (120..180 deg about the joint, extensor side, +z) and its lip tapers to a tip over the last
28 mm; the flexor side (-z) is creased open on a straight line from the cup's foot to the profile's crease point.
Roll seams are 3 mm flat cuts (J3 at x 95, J5 at x 115 past the elbow). The shoulder knob sits in a +-13 deg saddle
(r 76) on a short neck over the J1 puck. The orange J7 ring is the one accent; the nub stays metal.

Every number is modelled. Used through skin_v10 when rose_fork.V11 (ROSE_ARM=v10 LYMB_V11=1).
"""
import math
import os

import numpy as np
import trimesh
from manifold3d import CrossSection, Manifold, Mesh

import rose_fork as F

N_SE = float(os.environ.get('LYMB_V11_N', 3.0))   # Cam's pick: the default crown, 3.0
GAP = 3.0        # mm: cup gap round the child knob, and the roll seams
TIP = 28.0       # mm: the lip tapers to its tip over this
TIP_T = 1.5      # mm: the lip's tip thickness past the cup surface
A_TOP = 120.0    # deg: where the cup's lip ends (about the joint, from +x)
SEG = 160        # around each section / revolve
# 2026-12-19 fits (Cam: "nothing pokes through"): T2_SPEC's sizes grown only where a motor needs it (T2_SPEC in brackets)
UPPER_KNOB = (71.0, 100.0, None)    # r, width, crown exponent (None = N_SE)
FORE_KNOB = (59.0, 94.0, 4.0)       # [57, 88, 3]: J4 RS03's can corner and its back plate; the crown flattens to 4, easing
                                    # back to 3 by the neck (66 mm)
WRIST_KNOB = (44.0, 84.0, 4.0)      # [40, 78, 3]: J6 RS02 and its back plate
FORE_NL, WRIST_NL = 66.0, 62.0      # the flatter crown eases back to 3 by the forearm's neck / just past the wrist's waist
BELLY = (46.0, 84.0)                # [45, 82]: J5 RS02
WR_END = (32.5, 69.0)               # [31, 66]: J7 RS00
SADDLE_GAP = 5.0                    # T2_SPEC's saddle r 76 on the knob's centreline, following its crown
NECK_B = 50.0                       # [40]: the neck as deep (y) as the knob, so the towers (y +-35) stay inside it
BULGE_W = 114.0                     # [100 -> 93]: J3 RS03 (107) + its 108 flange, over x 90..165, eased out over 40 mm


def bump(x, a, b, L):
    """1 on [a, b], cosine-eased to 0 over L either side."""
    if a <= x <= b:
        return 1.0
    d = (a - x) if x < a else (x - b)
    return 0.0 if d >= L else (1 + math.cos(math.pi * d / L)) / 2


RHO, WALL = 1010.0, 0.0012   # PA12 (MJF), 1.2 mm wall over the shell's area (the v10 skin rule)


def interp(P):
    """t2_profiles.js interp(): cosine-eased between knots, flat past the ends. P = [(x mm, v mm)]."""
    xs = np.array([p[0] for p in P], float)
    vs = np.array([p[1] for p in P], float)

    def f(x):
        if x <= xs[0]:
            return vs[0]
        if x >= xs[-1]:
            return vs[-1]
        i = int(np.searchsorted(xs, x))
        t = (x - xs[i - 1]) / (xs[i] - xs[i - 1])
        return vs[i - 1] + (vs[i] - vs[i - 1]) * (1 - math.cos(math.pi * t)) / 2
    return f


def _man(t):
    if t.volume < 0:
        t.invert()
    return Manifold(Mesh(vert_properties=np.asarray(t.vertices, np.float32), tri_verts=np.asarray(t.faces, np.uint32)))


def _tm(M):
    g = M.to_mesh()
    t = trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts), process=True)
    t.merge_vertices(digits_vertex=5)
    ps = t.split(only_watertight=False)              # drop the zero-volume slivers the knob / loft union leaves
    return max(ps, key=lambda p: abs(p.volume)) if len(ps) > 1 else t


def _se(a, b, k=SEG, n=None):
    n = n or N_SE
    t = np.linspace(0, 2 * np.pi, k, endpoint=False)
    c, s = np.cos(t), np.sin(t)
    return a * np.sign(c) * np.abs(c) ** (2 / n), b * np.sign(s) * np.abs(s) ** (2 / n)


def n_blend(n0, L):
    """Section exponent: n0 at a knob (x <= 0), easing to N_SE over L mm (a flatter crown only where a motor needs it)."""
    return lambda x: N_SE + (n0 - N_SE) * (1 + math.cos(math.pi * min(max(x / L, 0.0), 1.0))) / 2 if L > 0 else n0


def loft(xs, hi, lo, w, nf=None):
    """A closed loft along +x: at each x a superellipse, depth [lo(x), hi(x)] in z, width w(x) in y (mm)."""
    rings = []
    for x in xs:
        h, l, ww = hi(x), lo(x), w(x)
        y, z = _se(ww / 2, (h - l) / 2, n=nf(x) if nf else None)
        rings.append(np.c_[np.full_like(y, x), y, z + (h + l) / 2])
    k, n = SEG, len(rings)
    V = np.concatenate(rings + [[[xs[0], 0, (hi(xs[0]) + lo(xs[0])) / 2]], [[xs[-1], 0, (hi(xs[-1]) + lo(xs[-1])) / 2]]])
    Fc = []
    for i in range(n - 1):
        for j in range(k):
            a, b, c, d = i * k + j, i * k + (j + 1) % k, (i + 1) * k + j, (i + 1) * k + (j + 1) % k
            Fc += [(a, c, b), (b, c, d)]
    c0, c1 = n * k, n * k + 1
    for j in range(k):
        Fc += [(c0, j, (j + 1) % k), (c1, (n - 1) * k + (j + 1) % k, (n - 1) * k + j)]
    return _man(trimesh.Trimesh(V, np.array(Fc), process=True))


def knob_r(r0, w0, n=None):
    """The knob's radius at y: its x = 0 section, a superellipse r0 x w0/2."""
    n = n or N_SE
    return lambda y: r0 * max(1 - abs(2 * y / w0) ** n, 0.0) ** (1 / n)


def knob(r0, w0, n=None):
    """The x = 0 section (superellipse r0 x w0/2) revolved about the joint axis (y): a closed disc, x <= 0.5 kept."""
    y = np.linspace(-w0 / 2, w0 / 2, 81)
    rk = knob_r(r0, w0, n)
    cs = CrossSection([ccw(np.c_[[rk(v) for v in y], y])])
    M = Manifold.revolve(cs, SEG).rotate([90, 0, 0])      # revolve axis z -> y
    return M ^ Manifold.cube([2 * r0 + 1, w0 + 2, 2 * r0 + 2], False).translate([-2 * r0 + 0.5 - 1, -w0 / 2 - 1, -r0 - 1])


def knob_cut(xc, r0, w0, n=None, gap=GAP):
    """The cutter a child's knob leaves in its parent: the knob grown by `gap` everywhere (its crown followed, so the
    gap is the same 3 mm at every y and every angle), revolved about the joint axis at x = xc."""
    rk = knob_r(r0, w0, n)
    y = np.linspace(-w0 / 2, w0 / 2, 121)
    prof = [(0.0, -w0 / 2 - gap)] + [(rk(v) + gap, v) for v in y] + [(0.0, w0 / 2 + gap)]
    return Manifold.revolve(CrossSection([ccw(prof)]), SEG * 2).rotate([90, 0, 0]).translate([xc, 0, 0])


def ycyl(xc, zc, r, L=600.0):
    return Manifold.cylinder(L, r, r, SEG * 2, True).rotate([90, 0, 0]).translate([xc, 0, zc])


def ccw(poly):
    p = np.asarray(poly, float)
    a = np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1])
    return (p if a > 0 else p[::-1]).tolist()


def xz_prism(poly, L=600.0):
    """A prism along y over an x-z polygon."""
    poly = ccw(poly)
    return Manifold.extrude(CrossSection([poly]), L).translate([0, 0, -L / 2]).rotate([90, 0, 0])


def box(x0, x1):
    return Manifold.cube([x1 - x0, 1000.0, 1000.0], False).translate([x0, -500.0, -500.0])


def cup_link(top, bot, wid, xe, child, cx, nf=None, step=2.0, xa_min=None):
    """t2_profiles link(): knob at 0, cup round the child's knob (child = (r0, w0, n)) about xe, 3 mm clear on its crown,
    crease from the cup's foot (xe - rI, 0) to (cx, -bot(cx)). rI = the child's r0 + 3."""
    rI = child[0] + GAP
    xt = xe + rI * math.cos(math.radians(A_TOP))
    tip = rI * math.sin(math.radians(A_TOP)) + TIP_T

    def hi(x):
        h = top(x)
        if x > xt - TIP:
            s = (1 - math.cos(math.pi * (x - (xt - TIP)) / TIP)) / 2
            h = h + (min(h, tip) - h) * s
        return h
    # v11 polish: the underside lifts to the cup's foot on a cosine ease INSIDE the loft (every section stays a superellipse),
    # so the rise is one smooth belly at every y - a planar cut would leave pointed horns where it meets the rounded sides
    xb = xe - rI
    xa = min(cx, xb - 20.0)          # the rise is at least 20 mm long
    if xa_min is not None:
        xa = max(xa, xa_min)         # ...but never starts before the roll seam: the part on the far side of it must not be lifted more than its neighbour
    lift = lambda x: 0.0 if x <= xa else 1.0 if x >= xb else (1 - math.cos(math.pi * (x - xa) / (xb - xa))) / 2
    lo = lambda x: -bot(min(x, cx)) * (1 - lift(x))
    xs = np.unique(np.r_[np.arange(0.0, xt, step), np.linspace(xa, xb, 11), xt])
    M = loft(xs, hi, lo, wid, nf) + knob(top(0.0), wid(0.0), nf(0.0) if nf else None)
    M = M - knob_cut(xe, *child)
    crease = [(xb, 0.0), (xe + rI + 50, 0.0), (xe + rI + 50, -300.0), (xb, -300.0)]
    return M - xz_prism(crease)


def rev_z(prof, zc=0.0):
    """Revolve an (r, z) profile about the z axis."""
    return Manifold.revolve(CrossSection([ccw(prof)]), SEG).translate([0, 0, zc])


def round_drum(r, z0, z1, e):
    """A drum about z, r, z0..z1, its top edge rounded e."""
    a = np.linspace(0, math.pi / 2, 12)
    prof = [(0.0, z0), (r, z0)] + [(r - e + e * math.cos(t), z1 - e + e * math.sin(t)) for t in a] + [(0.0, z1)]
    return rev_z(prof)


ROUND = float(os.environ.get('LYMB_V11_ROUND', 2.0))   # mm: every edge of the shell rounded (Cam: "remove all right angles"); 0 = off
ROUND_RING = 0.6       # the J7 ring is 2.2 mm thick: a smaller round
PITCH = 0.5            # mm, the rounding's voxel grid
CACHE = os.environ.get('LYMB_V11_CACHE', os.path.expanduser('~/.cache/lymb-v11'))


def _sdf(S, p):
    """Signed distance (mm, + outside) of a voxel set, measured to the voxel boundaries (half a voxel past the centres)."""
    from scipy import ndimage as nd
    return np.where(S, -(nd.distance_transform_edt(S) * p - p / 2), nd.distance_transform_edt(~S) * p - p / 2).astype(np.float32)


def rounded(m, r, p=PITCH):
    """m with every edge rounded r: a morphological opening (convex edges) then closing (concave edges) by a ball of
    radius r on a p-mm distance field, remeshed by marching cubes, Taubin-smoothed and simplified. Smooth surfaces
    (curvature radius > r) come back where they were, to about a tenth of a mm. Cached on disk by the input mesh."""
    if r <= 0:
        return m
    import hashlib
    key = hashlib.md5(np.round(m.vertices, 3).tobytes() + m.faces.tobytes() + repr((r, p, 3)).encode()).hexdigest()
    fn = os.path.join(CACHE, key + '.ply')
    if os.path.exists(fn):
        return trimesh.load(fn, process=False)
    from scipy import ndimage as nd
    from skimage import draw, measure
    M = _man(m.copy())
    lo = m.bounds[0] - r - 4 * p
    n = tuple(np.ceil((m.bounds[1] + r + 4 * p - lo) / p).astype(int) + 1)
    occ = np.zeros(n, bool)
    for k in range(n[2]):
        for poly in M.slice(lo[2] + k * p).to_polygons():
            P = np.asarray(poly)
            rr, cc = draw.polygon((P[:, 0] - lo[0]) / p, (P[:, 1] - lo[1]) / p, n[:2])
            occ[rr, cc, k] ^= True
    O = _sdf(_sdf(occ, p) < -r, p) < r          # opening: erode, then dilate
    C = _sdf(_sdf(O, p) < r, p) < -r            # closing: dilate, then erode
    f = nd.gaussian_filter(_sdf(C, p), 0.8)
    v, fc, _, _ = measure.marching_cubes(f, 0.0, spacing=(p, p, p))
    t = trimesh.Trimesh(v + lo, fc[:, ::-1], process=True)
    trimesh.smoothing.filter_taubin(t, lamb=0.5, nu=-0.53, iterations=10)
    # away from the edges the rounded surface IS the original one: snap there (no voxel ripples), blend into the rounds
    V = t.vertices
    cd = [trimesh.proximity.closest_point(m, V[i:i + 5000])[:2] for i in range(0, len(V), 5000)]
    c, d = np.concatenate([q[0] for q in cd]), np.concatenate([q[1] for q in cd])
    w = np.clip((d - 0.15) / 0.5, 0.0, 1.0)
    w = (w * w * (3 - 2 * w))[:, None]
    t = trimesh.Trimesh(c + w * (t.vertices - c), t.faces, process=False)
    t = _tm(_man(t).simplify(0.02))
    os.makedirs(CACHE, exist_ok=True)
    t.export(fn)
    return t


def skin_parts():
    zs = F.Z_SH * 1e3
    U, Wx = F.UPPER * 1e3, F.W * 1e3
    S = F.stations()
    xt = S['xt'] * 1e3
    o = lambda l: np.array(F.ORIGIN[l]) * 1e3
    out = []

    def put(nm, link, M, dx, mat='skin'):
        m = rounded(_tm(M), ROUND_RING if mat == 'accent' else ROUND).apply_translation([dx, 0.0, zs] - o(link))
        out.append((nm, link, m, mat))

    # ---- J1 puck (base) + collar and neck (turret): the saddle r 76 about the shoulder, +-13 deg
    zo = (F.T_FOOT + F.J1M['L']) * 1e3                     # J1 output face
    R1 = F.J1M['d'] * 1e3 / 2 + 14.0                        # 74: over the J1 can and its printed ring (r 70)
    # v11 polish: the puck is a tulip - the pedestal's wall sweeps up from its plate rim into the J1 drum, no cage showing
    ph, top, rr = F.PED_H * 1e3, F.T_FOOT * 1e3, 4.0
    rb = max(R1 + 4.0, math.hypot(F.PED_S / 2, F.PED_S / 2) * 1e3 + 3.0, F.PED_RB * 1e3 + 5.0)
    zt, z0 = zo - 1.0, top - 6.0
    prof = [(0.0, -ph), (rb - rr, -ph)] + [(rb - rr + rr * math.sin(math.radians(a)), -ph + rr - rr * math.cos(math.radians(a))) for a in np.linspace(0, 90, 8)]
    for t in np.linspace(0.0, 1.0, 40):
        e = t * t * (3 - 2 * t)
        prof.append((rb - (rb - R1) * e, z0 + (zt - rr - z0) * t))
    prof += [(R1 - rr + rr * math.cos(math.radians(a)), zt - rr + rr * math.sin(math.radians(a))) for a in np.linspace(0, 90, 10)] + [(0.0, zt)]
    puck = rev_z(prof)
    out.append(('j1', 'base', rounded(_tm(puck), ROUND).apply_translation(-o('base')), 'skin'))
    z_col = zs - 86.0                                       # the neck's foot (COL: +-42 at -86)
    collar = round_drum(R1, zo, z_col, 3.0)
    ax = interp([(-86.0, 42.0), (-74.0, 17.0)])
    zz = np.arange(-86.0, -69.9, 1.0)
    rings = []
    for z in zz:
        a, b = _se(ax(z), NECK_B)
        rings.append(np.c_[a, b, np.full_like(a, z)])
    neck = Manifold.hull_points(np.concatenate(rings).astype(np.float32))   # convex in every section: the hull is the loft
    neck = (neck - knob_cut(0.0, *UPPER_KNOB, gap=SADDLE_GAP)).translate([0, 0, zs])   # the saddle: the knob's crown + 5 (r 76)
    put_t = rounded(_tm(collar + neck), ROUND).apply_translation(-o('turret'))
    out.append(('turret', 'turret', put_t, 'skin'))

    # ---- upper arm: knob r 71 at J2, the J3 bulge, cup rI 62 round the forearm's r 59 knob, seam at J3 x 95
    ut = interp([(0, 71), (70, 66), (160, 63), (275, 62)])
    ub = interp([(0, 71), (50, 64), (150, 55), (200, 47)])
    uw0 = interp([(0, 100), (275, 93)])
    uw = lambda x: uw0(x) + (BULGE_W - uw0(x)) * bump(x, 90.0, 165.0, 40.0)   # v11 fits: the J3 RS03 bulge, 114 over x 90..165
    M = cup_link(ut, ub, uw, U, FORE_KNOB, 200.0)
    xs3 = float(os.environ.get('LYMB_V11_SEAM3', 156.3))
    put('upper', 'upper', M ^ box(-200, xs3 - GAP / 2), 0.0)
    put('upperd', 'upperd', M ^ box(xs3 + GAP / 2, 1000), 0.0)

    # ---- forearm: knob r 59 at J4 (holds J4), belly at J5, cup rI 47 round the wrist's r 44 knob, seam at J5 x 115
    fr = interp([(0, FORE_KNOB[0]), (66, 40), (115, BELLY[0]), (160, 38), (180, 40)])
    fw = interp([(0, FORE_KNOB[1]), (66, 76), (115, BELLY[1]), (160, 74), (180, 80)])
    xs5 = float(os.environ.get('LYMB_V11_SEAM5', 136.0))
    M = cup_link(fr, fr, fw, Wx - U, WRIST_KNOB, 155.0, n_blend(FORE_KNOB[2], FORE_NL), xa_min=xs5 + GAP / 2 + 1.5)
    put('fore', 'fore', M ^ box(-200, xs5 - GAP / 2), U)
    put('yoke', 'yoke', M ^ box(xs5 + GAP / 2, 1000), U)

    # ---- wrist: knob r 40 at J6 (holds J6), 27 @ 42, 31 @ 62, on over J7 to the tool flange, then the orange ring
    wr = interp([(0, WRIST_KNOB[0]), (30, 35), (50, 30.5), (70, WR_END[0])])   # v11 polish: the waist eases in over 48 mm, no pinch
    ww = interp([(0, WRIST_KNOB[1]), (30, 72), (50, 65), (70, WR_END[1])])
    nw = n_blend(WRIST_KNOB[2], WRIST_NL)
    xe = xt - Wx                                            # the tool flange, past J6
    xs = np.unique(np.r_[np.arange(0.0, xe - 3.0, 2.0), xe - 3.0])
    Mw = loft(xs, wr, lambda x: -wr(x), ww, nw) + knob(wr(0.0), ww(0.0), nw(0.0))
    ring = loft(np.array([xe - 2.6, xe - 0.4]), lambda x: wr(x) + 0.4, lambda x: -wr(x) - 0.4, lambda x: ww(x) + 0.8)
    Mw = Mw - box(xe - 3.0, xe)                             # the ring sits in its own 3 mm; past it the nub is bare metal
    put('wrist', 'wrist', Mw, Wx)
    put('ring-J7', 'wrist', ring, Wx, 'accent')
    return out


def skin_mass():
    """[(link, kg, x_m, name)]: 1.2 mm PA12 over each shell's area (the cup and crease faces are the shell's own
    surface; the seam faces are counted too, a small over-count) + 2 clips and a magnet pair per part."""
    rows = []
    for nm, link, m, mat in skin_parts():
        c = m.vertices.mean(0) / 1e3 + np.array(F.ORIGIN[link])
        rows.append((link, RHO * WALL * m.area * 1e-6, float(c[0]), nm))
        rows.append((link, 4 * 0.0004 + 2 * 0.00064, float(c[0]), 'fastening'))
    return rows
