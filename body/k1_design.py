"""MINI humanoid, our own look on the K1's joint layout: every joint a rounded coaxial housing around OUR
RobStride (graphite caps in both ends), every link a bone lofted between its joints' housings (slimmer
than the joints, a swell for thigh / calf / forearm), the hip pitch-roll-yaw cluster merged into one lobe,
our own chest + pelvis blocks with the accent waist, an egg helmet with a visor band, shoes, mittens.
K1 frame: x fore, y left, z up (mm). Joint positions + axes from the K1 URDF (arms lowered)."""
import math
import os
import numpy as np
import k1_structure as KS, trimesh
from manifold3d import CrossSection, FillRule, Manifold, Mesh, OpType, JoinType
import k1 as K, k1_teardown as KT, quad as Q
from design import ring, tm, M_, cyl

PAD, FIL = 4.0, 7.0          # housing: motor + 4 mm wall, 7 mm edge round


def unit(v):
    v = np.asarray(v, float); return v / np.linalg.norm(v)


def perp(a):
    t = np.array([0, 0, 1.0]) if abs(a[2]) < 0.9 else np.array([1.0, 0, 0])
    v = unit(np.cross(a, t)); return v, np.cross(a, v)


def housing(p, ax, mot, pad=PAD, fil=FIL, extra_len=6.0):
    """a rounded drum around a motor: hull of a full-radius ring set back from each face + a smaller one at it."""
    m = Q.MOTORS[mot]
    a = unit(ax); v, w = perp(a)
    r, L = m['D'] / 2 + pad, m['L'] + extra_len
    pts = []
    for s in (-1, 1):
        pts.append(ring(np.asarray(p) + a * s * (L / 2 - fil), v, w, r, r, n=2.0, k=72))
        pts.append(ring(np.asarray(p) + a * s * (L / 2 - fil * 0.3), v, w, r - fil * 0.55, r - fil * 0.55, n=2.0, k=72))
        pts.append(ring(np.asarray(p) + a * s * (L / 2), v, w, r - fil, r - fil, n=2.0, k=72))
    body = Manifold.hull_points(np.concatenate(pts).astype(np.float32))
    caps = [cyl(np.asarray(p) + a * s * (L / 2 + 0.3), a, (r - fil) * 0.82, 1.6) for s in (-1, 1)]
    return tm(body), trimesh.util.concatenate(caps), r, L


def SHOULDER_FLANK():
    """half-width of the chest at the shoulder line: the shoulder-pitch disc sits flush in it (full-size H2/T2 language)."""
    return 124.0 * KS.R() * KS.V.get('ky', 1.0)


def _circle(c, u, v, r, n=48):
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return c[None, :] + r * (np.cos(t)[:, None] * u[None, :] + np.sin(t)[:, None] * v[None, :])


def hull_rings(rings, **meta):
    """the shell = hull of its section rings; the rings ride along (metadata) so exporters can loft them natively."""
    m = tm(Manifold.hull_points(np.concatenate(rings).astype(np.float32)))
    m.metadata['loft'] = [np.asarray(r, float) for r in rings]
    m.metadata.update(meta)
    return m


HAND_SPEC = {}                         # the U-joint hand per side ('l'/'r'), for hand_grasp.py
JOINT_CAPS = False                     # the orange joint caps (pucks); off since 2026-10-20
GROOVE_D, GROOVE_W = 1.2, 1.6          # parting lines: depth into the skin, width


def inset_rings(rings, d):
    """each section ring pulled in by d on both of its half-axes (an inset copy of a ring-built shell)."""
    out = []
    for r in rings:
        r = np.asarray(r, float); c = r.mean(0)
        _, _, vt = np.linalg.svd(r - c)
        u, v = vt[0], vt[1]
        x, y = (r - c) @ u, (r - c) @ v
        hx, hy = max(np.abs(x).max(), d + 0.5), max(np.abs(y).max(), d + 0.5)
        out.append(c + np.outer(x * (hx - d) / hx, u) + np.outer(y * (hy - d) / hy, v))
    return out


def _axes(a):
    """(axis, u, v) world unit vectors for a band along axis index a."""
    E = np.eye(3)
    return E[a], E[(a + 1) % 3], E[(a + 2) % 3]


def band_manifold(spec):
    """the region a parting line runs through: ('frame', axis, centre, half_u, half_v, rc) = a rounded-rect outline
    GROOVE_W wide, as a prism right through the part along axis; ('slab', axis, at) = a GROOVE_W slab across it."""
    if spec[0] == 'slab':
        _, a, at = spec
        lo = np.full(3, -1e3); sz = np.full(3, 2e3); lo[a] = at - GROOVE_W / 2; sz[a] = GROOVE_W
        return Manifold.cube(list(sz)).translate(list(lo))
    _, a, c, hu, hv, rc = spec
    ax, u, v = _axes(a)
    def prism(hu_, hv_, rc_):
        pts = rrect(np.zeros(3), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), hu_, hv_, rc_)[:, :2]
        cs = __import__('manifold3d').CrossSection([pts.tolist()])
        m = Manifold.extrude(cs, 600.0).translate([0, 0, -300.0])
        R = np.column_stack([u, v, ax])                    # local (u, v, axis) -> world
        return m.transform(np.hstack([R, np.asarray(c, float).reshape(3, 1)]))
    return prism(hu, hv, rc) - prism(hu - GROOVE_W, hv - GROOVE_W, max(rc - GROOVE_W, 1.0))


def cut_shell(m, cuts):
    """pocket cuts into a ring-built shell (vent slots, a mounting hole): boxes and x-axis cylinders, kept as loon cuts."""
    out_m = M_(m)
    for c in cuts:
        if c[0] == 'box':
            out_m = out_m - Manifold.cube(list(c[2])).translate(list(c[1]))
        elif c[0] == 'ycyl':                                    # ('ycyl', centre, radius[, half length]): a bore along y
            p, r = c[1], c[2]; hl = c[3] if len(c) > 3 else r
            out_m = out_m - Manifold.cylinder(2 * hl, r, r, 72).rotate([-90, 0, 0]).translate([p[0], p[1] - hl, p[2]])
        else:                                                   # ('xcyl', centre on the face, radius, depth)
            _, p, r, dep = c
            out_m = out_m - Manifold.cylinder(dep * 2, r, r, 48).rotate([0, 90, 0]).translate([p[0] - dep, p[1], p[2]])
    o = tm(out_m)
    o.metadata = dict(m.metadata, cut=list(m.metadata.get('cut', [])) + list(cuts))
    return o


def grooved(m, specs):
    """cut parting lines into a ring-built shell: shell minus (bands ^ skin), skin = shell minus its inset copy."""
    rings = m.metadata['loft']
    L = M_(m)
    skin = L - Manifold.hull_points(np.concatenate(inset_rings(rings, GROOVE_D)).astype(np.float32))
    bands = Manifold.batch_boolean([band_manifold(s) for s in specs], OpType.Add)
    out = tm(L - (bands ^ skin))
    out.metadata = dict(m.metadata, grooves=list(specs))
    return out


def rrect(c, v, w, a, b, rc, k=10):
    """a rounded rectangle section: flat sides, corner radius rc."""
    rc = min(rc, a * 0.98, b * 0.98)
    pts = []
    for sx, sy, t0 in ((1, 1, 0.0), (-1, 1, 0.5 * np.pi), (-1, -1, np.pi), (1, -1, 1.5 * np.pi)):
        t = np.linspace(t0, t0 + 0.5 * np.pi, k)
        x = sx * (a - rc) + rc * np.cos(t); y = sy * (b - rc) + rc * np.sin(t)
        pts.append(c[None, :] + x[:, None] * v[None, :] + y[:, None] * w[None, :])
    return np.concatenate(pts)


def bone(p0, r0, p1, r1, swell=1.0, flat=1.0, lateral=(0, 1.0, 0), n=2.2, half_w=None, depth=None):
    """a link lofted from a section at p0 to one at p1 (radii r0, r1), with a swell at 40 %.
    depth=[(t, r), ...] sculpts it instead: the fore/aft depth follows that profile, the width stays at half_w."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    u = unit(p1 - p0)
    v = unit(np.asarray(lateral, float) - u * (np.asarray(lateral) @ u)); w = np.cross(u, v)
    rings = []
    if depth:
        L_ = np.linalg.norm(p1 - p0)
        for t, r in depth:
            a = half_w if half_w is not None else r * flat
            rings.append(rrect(p0 + u * t * L_, v, w, a, r, 0.4 * min(a, r)))
        return hull_rings(rings)
    for t, k in ((0.0, 1.0), (0.18, 1.0 + 0.6 * (swell - 1)), (0.42, swell), (0.7, 1.0 + 0.5 * (swell - 1)), (1.0, 1.0)):
        r = r0 + (r1 - r0) * t
        a = r * k * flat if half_w is None else min(r * k * flat, half_w)   # never wider than the joint drums' faces
        rings.append(rrect(p0 + u * t * np.linalg.norm(p1 - p0), v, w, a, r * k, 0.4 * min(a, r * k)))
    return hull_rings(rings)


def block(x0, x1, y, z0, z1, n=2.8, taper=(1.0, 1.0), dome=0.0, RC=22.0, taper_top=None, trap=None, flare=None):
    """a rounded torso block: superellipse sections (x fore, y side) stacked up z, tapered."""
    rings = []
    for t in np.linspace(0, 1, 9):
        z = z0 + (z1 - z0) * t
        tt = t if taper_top is None else min(1.0, (z - z0) / (taper_top - z0))     # taper_top: full width from here up
        k = taper[0] + (taper[1] - taper[0]) * tt
        if flare:                                               # broad shoulders: the flanks flare out to the shoulder line
            zf0, zf1, kf = flare
            ks = 1.0 + (kf - 1.0) * min(1.0, max(0.0, (z - zf0) / (zf1 - zf0)))
        else:
            ks = 1.0
        rings.append(rrect(np.array([(x0 + x1) / 2, 0, z]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), y * k * ks, (x1 - x0) / 2 * (0.94 + 0.06 * k), RC))
    if dome:
        for f, d in ((0.9, 0.4), (0.7, 0.75), (0.4, 1.0)):
            fy = f if trap is None else f * trap               # trapezius: the top slopes down to the shoulders
            rings.append(rrect(np.array([(x0 + x1) / 2, 0, z1 + dome * d]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), y * taper[1] * fy * (flare[2] if flare else 1.0), (x1 - x0) / 2 * f, RC * f))
    return hull_rings(rings)


def column_chest(zb, z1, zs, yc, xs, wcol, r_collar, rb):
    """the full's chest (Cam 2026-12-18, T2 study): a rounded column as wide as the shoulders allow -- sides 3 % in from
    the shoulders to the armpit, a round U hem, a lightly domed top -- and a collar round each shoulder axis. Shoulders /
    chest = 2.1 (T2 1.9); the old slim taper read as big arms on a thin trunk (3.1)."""
    sm = lambda u: u * u * (3 - 2 * u)
    H = z1 - zb; ta = (zs - rb - 10.0 - zb) / H
    def st(z):
        t = (z - zb) / H
        w = yc * (wcol + (1 - wcol) * sm(min(1.0, max(0.0, (t - ta) / (1.0 - ta - 0.10)))))
        xa, xb = xs[0] * (0.90 + 0.10 * t), xs[1] * (0.86 + 0.14 * sm(min(1.0, t / 0.7)))
        if t < 0.20:                                                   # the U hem
            f = 0.38 + 0.62 * math.sqrt(max(0.0, 1 - ((0.20 - t) / 0.20) ** 2)); w *= f; xa *= 0.7 + 0.3 * f; xb *= 0.7 + 0.3 * f
        if t > 0.84:                                                   # the domed top
            f = 1.0 - 0.42 * ((t - 0.84) / 0.16) ** 2; w *= f; xa *= 0.6 + 0.4 * f; xb *= 0.6 + 0.4 * f
        n = 2.6 + 0.6 * min(1.0, 2 * t); k = 96
        a = np.linspace(0, 2 * np.pi, k, endpoint=False); c, s_ = np.cos(a), np.sin(a)
        return np.c_[(xa + xb) / 2 + (xb - xa) / 2 * np.sign(c) * np.abs(c) ** (2 / n), w * np.sign(s_) * np.abs(s_) ** (2 / n), np.full(k, z)]
    R = [st(z) for z in np.linspace(zb, z1, 80)]; k = len(R[0])
    V = np.vstack(R + [R[0].mean(0)[None], R[-1].mean(0)[None]]); F = []
    for i in range(len(R) - 1):
        for j in range(k):
            a, b, c, d = i * k + j, i * k + (j + 1) % k, (i + 1) * k + (j + 1) % k, (i + 1) * k + j
            F += [(a, b, c), (a, c, d)]
    n0 = len(R) * k
    for j in range(k):
        F += [(n0, (j + 1) % k, j), (n0 + 1, (len(R) - 1) * k + j, (len(R) - 1) * k + (j + 1) % k)]
    m = trimesh.Trimesh(V, np.array(F), process=False)
    if m.volume < 0:
        m.invert()
    col = M_(m)
    collars = Manifold.cylinder(2 * yc - 1.2, r_collar, r_collar, 128).rotate((-90.0, 0, 0)).translate((0.0, -yc + 0.6, zs))   # stops 0.6 short of the flank: the turret's face
    # Cam 2026-12-19: no actuator circles on the back -- the shoulders are one hull over the collars and the column's top,
    # so the round J1 drums disappear into a smooth yoke
    zc = zs - r_collar - 25.0
    top = col ^ Manifold.cube([1e3, 1e3, 1e3]).translate([-500.0, -500.0, zc])
    yoke = Manifold.hull_points(np.concatenate([np.asarray((top + collars).to_mesh().vert_properties)[:, :3]]).astype(np.float32))
    return tm(col + yoke)


def ring_loft(R):
    """closed mesh through equal-length rings (bottom to top), capped."""
    k = len(R[0]); V = np.vstack(list(R) + [R[0].mean(0)[None], R[-1].mean(0)[None]]); F = []
    for i in range(len(R) - 1):
        for j in range(k):
            a, b, c, d = i * k + j, i * k + (j + 1) % k, (i + 1) * k + (j + 1) % k, (i + 1) * k + j
            F += [(a, b, c), (a, c, d)]
    n0 = len(R) * k
    for j in range(k):
        F += [(n0, (j + 1) % k, j), (n0 + 1, (len(R) - 1) * k + j, (len(R) - 1) * k + (j + 1) % k)]
    m = trimesh.Trimesh(V, np.array(F), process=False)
    if m.volume < 0:
        m.invert()
    return m


R_BARREL, X_BARREL = 84.0, 42.0                                 # lymb full: the roll barrel, r about the roll axis and half-length


def roll_barrel(rc):
    """the waist-roll barrel as a body of revolution about the roll axis (x): r 84 -- it clears the W2 bracket's swing
    (r 78) and meets the abdomen's top -- with 8 mm round ends. Rolling never changes its shape."""
    xs = np.linspace(-X_BARREL, X_BARREL, 41); t = np.linspace(0, 2 * np.pi, 96, endpoint=False)
    R = []
    for x in xs:
        e = max(0.0, abs(x) - (X_BARREL - 8.0)); r = R_BARREL - 8.0 + math.sqrt(max(64.0 - e * e, 0.0)) if e else R_BARREL
        R.append(np.c_[np.full(96, rc[0] + x), rc[1] + r * np.cos(t), rc[2] + r * np.sin(t)])
    return ring_loft(R)


def abdomen(z0, rc, mw, n=2.6):
    """Cam 2026-12-19: the full's waist as one form with the pelvis. The yaw shell starts on the pelvis top's own outline
    (x 64, y 82), draws in a little at the yaw can's top, and rises into the roll barrel: at the roll axis it is the
    barrel's width (+1.5 mm lip), so from the front the pelvis, waist and barrel read as one smooth column. Its depth
    stays over the yaw can (r 60) and closes to the barrel's length above it."""
    sm = lambda u: (lambda v: v * v * (3 - 2 * v))(min(1.0, max(0.0, u)))
    zs = np.linspace(z0, rc[2], 40); t = np.linspace(0, 2 * np.pi, 96, endpoint=False); c, s_ = np.cos(t), np.sin(t)
    R = []
    for z in zs:
        u = (z - z0) / (rc[2] - z0)
        y = 82.0 - 8.0 * math.sin(math.pi * min(1.0, u / 0.75)) * (1 - sm((u - 0.5) / 0.5)) + (R_BARREL + 1.5 - 82.0) * sm((u - 0.45) / 0.55)
        y = max(y, math.sqrt(max(81.0 ** 2 - (rc[2] - z) ** 2, 0.0)))          # the W2 bracket's roll swing (r 78) + 3
        x = 64.0 - (64.0 - X_BARREL) * sm((z - 92.0) / (rc[2] - 92.0))        # over the yaw can (to z 87), then the barrel's length
        R.append(np.c_[x * np.sign(c) * np.abs(c) ** (2 / n), y * np.sign(s_) * np.abs(s_) ** (2 / n), np.full(96, z)])
    w = M_(ring_loft(R)) - M_(roll_barrel(rc))                 # the barrel sits in it, coaxial
    hub = Manifold.cylinder(2 * 82.0, mw['D'] / 2 + 12.0, mw['D'] / 2 + 12.0, 128).rotate((90.0, 0, 0)).translate((0.0, 82.0, rc[2] + mw['D'] + 12.0))
    b = M_(roll_barrel(rc)) - hub                              # under the chest's pitch hub: 2 mm clear of it
    return tm(w), tm(b)


def pelvis_top_z():
    """the H2-style waist: the pelvis top sits just over the yaw can (its output disc turns flush in it)."""
    W = KS.waist_layout(); m = KS.WAIST()
    return W['yaw'][0][2] + m['L'] / 2 + KS.G + KS.T


def diff_abdomen(z0, W, mw, n=2.6):
    """the differential waist's yaw shell: from the pelvis top's outline (x 64, y 82) out to the pair's width at the lean
    centre, then a drum about y over the pair (r D/2 + 5, 10 mm round ends). It turns in yaw only, so it is the one shape the
    chest has to clear as it rolls and pitches."""
    c = W['pitch'][0]; yw = W['ym'] + mw['L'] / 2 + KS.G + KS.T + 4.0; r = mw['D'] / 2 + 7.0
    sm = lambda u: (lambda v: v * v * (3 - 2 * v))(min(1.0, max(0.0, u)))
    zs = np.linspace(z0, c[2], 30); t = np.linspace(0, 2 * np.pi, 96, endpoint=False); co, si = np.cos(t), np.sin(t)
    R = []
    for z in zs:
        u, uy = sm((z - z0) / (c[2] - z0)), sm((z - z0) / (0.45 * (c[2] - z0)))       # out to the pair's width by the W0 plate
        x, y = 64.0 + (r - 64.0) * u, 82.0 + (yw - 82.0) * uy
        R.append(np.c_[x * np.sign(co) * np.abs(co) ** (2 / n), y * np.sign(si) * np.abs(si) ** (2 / n), np.full(96, z)])
    ys = np.linspace(-yw, yw, 41); D_ = []
    for y in ys:
        e = max(0.0, abs(y) - (yw - 10.0)); rr = r - 10.0 + math.sqrt(max(100.0 - e * e, 0.0)) if e else r
        D_.append(np.c_[c[0] + rr * co, np.full(96, y), c[2] + rr * si])
    return tm(M_(ring_loft(R)) + M_(ring_loft(D_)))


def elegant_pelvis(pel, r=7.0, h=1.0, keep=0.5):
    """Cam 2026-12-19: the carved pelvis, smoothed. The leg-sweep, bracket and drum cuts leave sharp scoops; blur the
    solid (gaussian, sigma r mm on an h mm grid) and re-surface it, so every cut edge rolls over into one soft,
    biomimetic form. keep > 0.5 erodes slightly: the smoothing rounds edges in, never out into the legs' sweeps."""
    from scipy.ndimage import gaussian_filter
    from skimage.measure import marching_cubes
    m = tm(pel); lo = m.bounds[0] - 4 * r; hi = m.bounds[1] + 4 * r
    ax = [np.arange(lo[k], hi[k] + h, h) for k in range(3)]
    import shapely
    from shapely.geometry import Polygon as P_
    X, Y = np.meshgrid(ax[0], ax[1], indexing='ij')
    occ = np.zeros((len(ax[0]), len(ax[1]), len(ax[2])), np.float32)
    for k, z in enumerate(ax[2]):                              # occupancy, slice by slice (even-odd over the section loops)
        for p_ in pel.slice(float(z)).to_polygons():
            if len(p_) > 2:
                occ[:, :, k] = np.logical_xor(occ[:, :, k] > 0, shapely.contains_xy(P_(np.asarray(p_)), X, Y))
    fld = gaussian_filter(occ, r / h)
    for st in (2, 3, 4):                                    # resurface on a coarser grid: under vcad_export's 20k-face limit, past
        v, f, _, _ = marching_cubes(fld[::st, ::st, ::st], keep, spacing=(h * st,) * 3)   # which it snaps vertices to 0.8 mm
        if len(f) < 60000:
            break
    out = trimesh.Trimesh(v + lo, f[:, ::-1], process=True)
    if out.volume < 0:
        out.invert()
    trimesh.smoothing.filter_taubin(out, lamb=0.5, nu=-0.53, iterations=30)
    sm_ = M_(out) ^ pel                                      # never past the carved shell: the legs, brackets and drums keep their room
    grow = (M_(out) - pel).volume() / 1e3                          # where the blur filled a cut back in
    if os.environ.get('ROSE_PELVIS_DEBUG'):
        print('elegant_pelvis: %d tris, %.1f cc past the carved shell' % (sm_.num_tri(), grow))
        from scipy.ndimage import distance_transform_edt
        d = distance_transform_edt(occ < 0.5) * h; gv = np.asarray((M_(out) - pel).to_mesh().vert_properties)[:, :3]
        ij = np.clip(np.round((gv - lo) / h).astype(int), 0, np.array(occ.shape) - 1)
        dd = d[ij[:, 0], ij[:, 1], ij[:, 2]]; print('  depth past the cuts: p50 %.1f p95 %.1f max %.1f mm' % (np.median(dd), np.percentile(dd, 95), dd.max()), 'deepest >3 mm at', gv[dd > 3].round(0).tolist()[:8])
    m_ = tm(sm_); m_.metadata['smooth'] = True                # vcad_export: keep the mesh, no 0.8 mm vertex grid
    return M_(m_), m_


def torso_shell(lo, hi, CH, z0, z_ch, zc1, zs, flank, Rk, r_corner=0.0):
    """the sleek one-piece torso (head language): near-vertical sides that funnel out late to the shoulder line,
    big plan radii and a head-style crown fillet. Piecewise hulls, so the concave flanks survive (export lofts the rings)."""
    ss = lambda a, b, z: (lambda u: u * u * (3 - 2 * u))(min(1.0, max(0.0, (z - a) / (b - a))))
    zf = zs - max(40.0 * Rk, r_corner)                         # the armpit: the flare ends at the shoulder drum's bottom edge
    def sec(z):
        # torso pass 2026-10-28 (K1-sleek): one straight, slightly full taper from the waist to the shoulder drums -- a
        # trapezoid like the K1's -- in place of a pinched waist and a concave funnel flaring late
        u = min(1.0, max(0.0, (z - z0) / (zf - z0)))
        k = 0.56 + (flank / CH - 0.56) * u ** 1.9             # an athletic V: a narrow waist, the lats flaring to broad shoulders
        x0 = lo[0] + 10 - 6 * ss(z0, z_ch, z); x1 = hi[0] - 12 + 6 * ss(z0, z_ch, z)
        lean = KS.V.get('torso_lean', 0.0) * ss(zs - 30.0 * Rk, zc1 + 10.0 * Rk, z)   # front + back lean in toward the top
        xm, h = (x0 + x1) / 2, (x1 - x0) / 2
        d0, d1 = KS.SHELL_DEPTH.get(KS.V['name'], (1.0, 1.0))
        if KS.V.get('arms') == 'lymb-mini':                    # the chest corner houses J1 (RS03, Ø107): full depth at the shoulder
            d1 = 1.0
        h *= d0 + (d1 - d0) * u                               # shallower front to back: thin at the waist, fuller chest
        return xm, CH * k, h * (1 - lean)
    rf = 18.0 * Rk                                              # crown fillet (torso pass: crisper planes, not a pillow)
    zt = zc1 + 10.0 * Rk
    rings = []
    rbt = 14.0 * Rk                                             # bottom round-off
    rpl = 18.0 * Rk                                             # plan corner radius (was 24): flat front, sides and back meet crisply
    xc, a_, b_ = sec(z0 + rbt)
    for th in np.linspace(0, np.pi / 2, 7)[:-1]:
        d_ = rbt * (1 - math.sin(th))
        rings.append(rrect(np.array([xc, 0, z0 + rbt - rbt * math.cos(th)]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), a_ - d_, b_ - d_, max(rpl - d_, 3.0), k=14))
    for z_ in np.linspace(z0 + rbt, zt - rf, 16):
        xc, a_, b_ = sec(z_)
        rings.append(rrect(np.array([xc, 0, z_]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), a_, b_, rpl, k=14))
    xc, a_, b_ = sec(zt - rf)
    for th in np.linspace(0, np.pi / 2, 7)[1:]:
        d_ = rf * (1 - math.cos(th))
        rings.append(rrect(np.array([xc, 0, zt - rf + rf * math.sin(th)]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), a_ - d_, b_ - d_, max(rpl - d_, 3.0), k=14))
    # concave sides: a hull of each ring pair (a hull of all of them would fill the funnel back to a V)
    m = tm(Manifold.batch_boolean([Manifold.hull_points(np.concatenate([a, b]).astype(np.float32)) for a, b in zip(rings, rings[1:])], OpType.Add))
    m.metadata['loft'] = [np.asarray(r, float) for r in rings]
    return m


def hullof_(m_):
    """the convex hull of a Manifold: one smooth cut instead of a faceted sweep."""
    return Manifold.hull_points(np.asarray(m_.to_mesh().vert_properties[:, :3], np.float32))


def roll_arch(mesh, c, rng, shell, rmin=0.0):
    """a wheel arch about the hip-roll axis (x): the annular sector the drum sweeps over `rng` (deg), +3 mm each way,
    extruded through the shell's depth -- one smooth cylindrical cut instead of a faceted sweep."""
    v = np.asarray(mesh.vertices) - np.asarray(c)
    r = np.hypot(v[:, 1], v[:, 2]); th = np.degrees(np.arctan2(v[:, 2], v[:, 1]))
    th0, th1 = th.min() + rng[0] - 2.0, th.max() + rng[1] + 2.0
    r0, r1 = max(r.min() - 3.0, rmin, 1.0), r.max() + 3.0
    a = np.radians(np.linspace(th0, th1, 96))
    pts = [(r1 * math.cos(t), r1 * math.sin(t)) for t in a] + [(r0 * math.cos(t), r0 * math.sin(t)) for t in a[::-1]]
    bb = (shell if isinstance(shell, Manifold) else M_(shell)).bounding_box()
    xlo, xhi = bb[0] - 5.0, bb[3] + 5.0
    sec = CrossSection([pts], FillRule.EvenOdd)
    return sec.extrude(xhi - xlo).transform(np.array([[0, 0, 1.0, xlo], [1.0, 0, 0, 0], [0, 1.0, 0, 0]])).translate([0, c[1], c[2]])


def sweep_union(parts, center, axes_ranges, scale=1.0, step=5.0):
    """union of `parts` (Manifold) rotated about `center` over a grid of (axis, lo, hi) ranges, dilated by `scale` about the centre."""
    import itertools
    P = parts.translate(list(-np.asarray(center))).scale([scale] * 3).translate(list(center)) if scale != 1.0 else parts
    grids = [[(np.asarray(a, float), d) for d in np.arange(lo, hi + 1e-6, step)] for a, lo, hi in axes_ranges]
    out = []
    for combo in itertools.product(*grids):
        Tm = np.eye(4)
        for a, d_ in combo:
            Tm = trimesh.transformations.rotation_matrix(np.radians(d_), a, center) @ Tm
        out.append(P.transform(Tm[:3]))
    return Manifold.batch_boolean(out, OpType.Add)


def rounded(m, r, pitch=0.5):
    """m with every convex edge rounded to radius r: a morphological opening (erode, then dilate, by a ball) on a voxel
    grid, meshed back with marching cubes. Opening only removes material, so a clearance cut stays clear."""
    from scipy import ndimage
    from skimage import measure
    lo = m.bounds[0] - 2 * r - 2 * pitch
    vox = m.voxelized(pitch).fill()
    g = np.pad(vox.matrix, int(2 * r / pitch) + 2)
    k = int(round(r / pitch)); z, y, x = np.ogrid[-k:k + 1, -k:k + 1, -k:k + 1]; ball = x * x + y * y + z * z <= k * k
    g = ndimage.binary_dilation(ndimage.binary_erosion(g, ball), ball)
    g = ndimage.gaussian_filter(g.astype(np.float32), 1.2)            # ~0.6 mm of blur: no voxel ripple
    v, f, _, _ = measure.marching_cubes(g, 0.5)
    org = vox.transform[:3, 3] - (int(2 * r / pitch) + 2) * pitch
    out = trimesh.Trimesh(v * pitch + org, f[:, ::-1], process=True)
    return tm(M_(out).simplify(0.1))


WAIST_BALL = (58.0, 40.0)                                       # radius about the lean centre, and how far below it the dome stops


def waist_ball(c, grow=0.0):
    """the dome atop the waist sleeve: a sphere zone about the lean centre, so the chest's lean turns it in place.
    Cam 2026-12-19: closes the chest's floor -- you look up into a smooth dome, not the bevel set."""
    R, h = WAIST_BALL
    s = Manifold.sphere(R + grow, 128).translate(list(c))
    return s ^ Manifold.cube([500.0, 500.0, 500.0]).translate([c[0] - 250.0, c[1] - 250.0, c[2] - h + grow - 500.0])


def relief(shell, mover):
    """shell minus a neighbour's swept path: the clearance cut a moving joint needs."""
    return tm((M_(shell) - mover).simplify(0.4))                # sweeps leave thousands of facets; 0.4 mm is invisible


def design():
    J, M = KS.world()
    out = []
    add = lambda n, m: out.append((n, m))
    for side, s in (('Left', 1), ('Right', -1)):
        tag = side[0].lower()
        jp = lambda n: J[n]['p']; ja = lambda n: J[n]['axis']
        # ---- leg: hip lobe (pitch + roll + yaw), thigh, knee, calf (holds the 2 ankle motors), ankle, shoe
        hp, hr, hy, kn, an = (f'{side}_Hip_Pitch', f'{side}_Hip_Roll', f'{side}_Hip_Yaw', f'{side}_Knee_Pitch', f'{side}_Ankle_Pitch')
        lay = KS.layout(J, side)                       # drums sit on the plate structure's motors, not the K1's frames
        Hp, cp, rp, Lp = housing(lay['pitch'][0], ja(hp), KS.V['big'], extra_len=26.0)
        Hy, cy_, ry_, Ly = housing(lay['yaw'][0], ja(hy), KS.V['yaw'], pad=3.0)
        # the hip: one drum under the pelvis flank, the same language as the knee; the roll motor hides inside the pelvis
        pod = Hp
        if KS.V['name'] != 'mini':                             # tiny: the pitch drum sits right under the roll can -- clear its swing
            rc_ = lay['roll'][0]; Lr_ = KS.BIG()['L'] + 12.0
            pod = tm(M_(pod) - Manifold.cylinder(Lr_, KS.BIG()['D'] / 2 + 1.5, KS.BIG()['D'] / 2 + 1.5, 96).rotate([0, 90, 0]).translate([rc_[0] - Lr_ / 2, rc_[1], rc_[2]]))
        add(f'cover-hip.{tag}l', pod)
        if KS.V.get('waist_diff'):                             # the roll can shows in the pelvis's drum arch: a sleeve
            rc_ = lay['roll'][0]; mb = KS.BIG(); xf = rc_[0] + mb['L'] / 2          # that turns with the leg (coaxial: it never rubs)
            add(f'cover-hip.{tag}lface', cyl(np.array([xf - mb['L'] / 2 - 0.5, rc_[1], rc_[2]]), [1.0, 0, 0], mb['D'] / 2 + 3.0, mb['L'] + 2.0))
        add(f'puck-hip.{tag}l', cp)
        add(f'cover-hipyaw.{tag}l', Hy)
        z_pb, z_yt = pod.bounds[0][2], lay['yaw'][0][2] + Ly / 2
        add(f'cover-hipneck.{tag}l', cyl(np.array([lay['yaw'][0][0], lay['yaw'][0][1], z_yt - 4]), [0, 0, 1.0], ry_ - 1.0, z_pb - z_yt + 16))   # pod into the yaw collar
        yaw_bot = lay['yaw'][0] - unit(ja(hy)) * (Ly / 2) * np.sign(unit(ja(hy))[2])
        Lg = dict(KS.leg(J, side)); kcy = jp(kn)[1]
        reach = lambda names: max(abs(v - kcy) for n_ in names for v in Lg[f'{n_}.{tag}l'].bounds[:, 1])
        xl = 34.0 if KS.V['name'] == 'mini' else 2 * (reach(('thigh-inner', 'thigh-outer')) + 2.5 + FIL) - KS.BIG()['L']
        kshift = np.zeros(3)
        if KS.V['name'] != 'mini':                             # tiny: the plates reach further outboard -- shift the drum out, thin inboard
            r_in = max(abs(v - kcy) for n_ in ('thigh-inner', 'shin-inner') for v in Lg[f'{n_}.{tag}l'].bounds[:, 1] if (v - kcy) * s < 0)
            r_out = reach(('thigh-outer',))
            kshift = np.array([0, s * (r_out - r_in) / 2, 0]); xl = (r_in + r_out) + 2 * (2.5 + FIL) - KS.BIG()['L']
        Hk, ck, rk, Lk = housing(jp(kn) + kshift, ja(kn), KS.V['big'], extra_len=xl)    # encloses the thigh plate pair (the clevis cheeks)
        add(f'cover-knee.{tag}l', Hk); add(f'puck-knee.{tag}l', ck)
        add(f'trim-yawring.{tag}l', cyl(yaw_bot, [0, 0, 1.0], ry_ - 2, 4.0))
        thigh = bone(yaw_bot + np.array([0, 0, 12.0]), ry_ * 0.92, jp(kn), rk * 0.86, swell=1.16 if KS.V['name'] == 'full' else 1.0, flat=KS.V['flat'], n=3.0, half_w=Lk / 2)   # full: a quad swell
        ank = jp(an)
        # the calf nests between the thigh plates (a clevis knee): narrower, centred on the shin plates
        if KS.V['name'] == 'mini':
            cyo, chw = 4.5, 34.5
        else:                                                  # centred on the shin plates, 3 mm over them
            ys_ = [v - kcy for n_ in ('shin-inner', 'shin-outer') for v in Lg[f'{n_}.{tag}l'].bounds[:, 1]]
            cyo, chw = s * (max(ys_) + min(ys_)) / 2, (max(ys_) - min(ys_)) / 2 + 3.0
        yo = np.array([0, s * cyo, 0])
        ck0 = 0.84 if KS.V['name'] == 'mini' else 0.98       # tiny: the first ankle can sits right under the knee
        r0c = rk * ck0
        # mini: a sculpted calf -- full just under the knee, slim at the ankle; never thinner than the ankle cans need
        cdep = [(0.0, r0c), (0.16, r0c * 1.14), (0.40, r0c * 0.98), (0.68, r0c * 0.82), (1.0, 26.0)] if KS.V['name'] == 'mini' else None
        if KS.V['name'] == 'full':                             # design pass 2026-10-28: the full gets a calf too, ending over the ankle cans
            r_an = max(30.0 * max(1.0, KS.R()), KS.ANK()['D'] / 2 + 2.0)
            cdep = [(0.0, r0c), (0.18, r0c * 1.12), (0.42, r0c * 1.02), (0.72, max(r0c * 0.86, r_an)), (1.0, r_an)]
        calf = bone(jp(kn) + yo, r0c, ank + yo + np.array([0, 0, 14.0 * max(1.0, KS.R())]), max(30.0 * max(1.0, KS.R()), KS.ANK()['D'] / 2 + 2.0 if KS.R() > 1.5 else 0.0), flat=KS.V['flat'], n=3.0, half_w=chw, depth=cdep)
        cmid = (jp(kn) + ank) / 2 + yo
        add(f'cover-calf.{tag}l', grooved(calf, [('frame', 0, cmid + np.array([0, 0, 18.0]), chw - 9.0, 0.30 * np.linalg.norm(jp(kn) - ank), 10.0)]))   # a shin panel, front and back
        calf_fat = M_(bone(jp(kn) + yo, rk * ck0 + 3, ank + yo + np.array([0, 0, 14.0 * max(1.0, KS.R())]), max(33.0 * max(1.0, KS.R()), KS.ANK()['D'] / 2 + 5.0 if KS.R() > 1.5 else 0.0), flat=KS.V['flat'], n=3.0, half_w=chw + 3.0,
                           depth=[(t, r + 3.0) for t, r in cdep] if cdep else None))
        if KS.V['name'] in ('mini', 'full'):                 # long thighs: the full fold cut
            add(f'cover-thigh.{tag}l', relief(thigh, sweep_union(calf_fat, jp(kn), [(ja(kn), -2, 130)], step=4.0)))
        else:                                                  # tiny: a 35 mm thigh, relieved for the fold (no clevis room)
            add(f'cover-thigh.{tag}l', relief(thigh, sweep_union(M_(calf), jp(kn), [(ja(kn), -2, 102)], scale=1.02, step=4.0)))
        Ha, ca, ra, La = housing(ank, ja(an), KS.V['ankle'], pad=-8.0, fil=5.0, extra_len=26.0)     # the ankle U-joint: a small drum, no motor in it
        add(f'trim-ankle.{tag}l', Ha)
        F = M[f'{side.lower()}_foot_link']
        lo, hi = F.bounds
        z0 = lo[2] - KS.V['foot_drop']
        rings, sole = [], []
        for t in np.linspace(0, 1, 16):
            x = lo[0] - 2 + t * (hi[0] - lo[0] + 4)
            h = 22 + 22 * math.exp(-((t - 0.34) / 0.2) ** 2) - 6 * t
            a = (hi[1] - lo[1]) / 2 * (0.8 + 0.2 * math.sin(math.pi * min(1.0, t / 0.82)))
            if t in (0.0, 1.0):
                a *= 0.75; h *= 0.85
            yc = (lo[1] + hi[1]) / 2
            # design pass 2026-10-28: toe spring (the last 25 % lifts) and a rounded heel (the first 12 % lifts), so it can roll
            lift = 7.0 * max(0.0, (t - 0.75) / 0.25) ** 2 * KS.R() + 4.0 * max(0.0, (0.12 - t) / 0.12) ** 2 * KS.R()
            rings.append(ring(np.array([x, yc, z0 + 7 + h / 2 + lift]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), a, h / 2, n=3.0))
            sole.append(ring(np.array([x, yc, z0 + 3.5 + lift]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), a + 1.5, 3.5, n=5.0))
        shoe = tm(Manifold.hull_points(np.concatenate(rings).astype(np.float32)))
        lower = (M_(calf) + M_(Ha)) ^ Manifold.cube([400, 400, 200]).translate([ank[0] - 200, ank[1] - 200, ank[2] - 40])
        add(f'cover-shoe.{tag}l', relief(shoe, sweep_union(lower, ank, [(ja(an), -52, 52), ([1.0, 0, 0], -22, 22)], scale=1.07, step=6.0)))   # instep pocket for the ankle
        add(f'sole.{tag}l', hull_rings(sole))
        # ---- arm: shoulder roll drum, upper arm (through the upper-arm rotation drum), elbow, forearm, mitten
        sp, sr, ep, ey = (f'A{side}_Shoulder_Pitch', f'{side}_Shoulder_Roll', f'{side}_Elbow_Pitch', f'{side}_Elbow_Yaw')
        U = KS.upper_layout(J, side)                   # arm drums on the structure's motors
        Hsr, csr, rsr, Lsr = housing(U['sr'][0] + np.array([3.0, 0, 0]), U['sr'][1], KS.V['arm'], extra_len=22.0)   # long enough to hold the yoke + upper-arm plates
        add(f'cover-shoulder.{tag}a', Hsr); add(f'puck-shoulder.{tag}a', csr)
        Hue, cue, rue, Lue = housing(U['ep'][0] + np.array([2.0, 0, -6.0]), U['ep'][1], KS.V['arm'], pad=6.0, extra_len=20.0)
        Hel, cel, rel, Lel = housing(U['ey'][0], U['ey'][1], KS.V['arm'], extra_len=14.0)   # room for the elbow + forearm plates
        add(f'trim-upperarm.{tag}a', Hue)              # the upper-arm rotation: a gunmetal drum mid-arm
        add(f'cover-elbow.{tag}a', Hel); add(f'puck-elbow.{tag}a', cel)
        epc = U['ep'][0]
        add(f'cover-upperarm.{tag}a', bone(U['sr'][0] + np.array([0, 0, -rsr * 0.5]), rsr * 0.8, epc, rue * 0.9, swell=1.12, lateral=(0, 1.0, 0), half_w=Lsr / 2 - 8))   # design pass 2026-10-28: a bicep swell
        ey_ = U['ey'][0]
        tip = ey_ + KS.hang(J, M, side)
        wrist = ey_ + (tip - ey_) * 0.62
        ma_ = KS.ARM(); g_, t_ = KS.G, KS.T
        f_in, f_out = -(ma_['L'] / 2 + g_) + 3.5, ma_['L'] / 2 + g_ + t_ + 3.3      # clear of E2 inboard, over F1 outboard
        fo = np.array([0, s * (f_in + f_out) / 2, 0]); f_half = (f_out - f_in) / 2  # forearm rides outboard of the inner elbow plate
        r0f = rel * 0.8
        fdep = [(0.0, r0f), (0.2, r0f * 1.12), (0.55, r0f * 0.92), (1.0, 15.0)]            # full under the elbow, slim at the wrist
        Wr = KS.wrist_layout(J, side, M)
        if Wr is not None:                                     # 7-DoF arm: the forearm ends round over the wrist-roll can
            mw = KS.WRIST(); rcw, pcw, ycw = Wr['roll'][0], Wr['pitch'][0], Wr['yaw'][0]
            r_sl = Wr['r_sl']                                  # sleeve: holds R0/R1 + the pitch can's ends
            f_half = r_sl; fo = np.array([0, rcw[1] - ey_[1], 0])      # same inboard face, wider outboard
            wrist = np.array([ey_[0], ey_[1], rcw[2] - mw['L'] / 2])
            fdep = [(0.0, r0f), (0.2, r0f * 1.12), (0.6, max(r0f * 0.9, r_sl + 2.0)), (1.0, r_sl)]
        fore = bone(ey_ + fo, r0f, wrist + fo, 18.0 if Wr is None else r_sl, lateral=(0, 1.0, 0), half_w=f_half, depth=fdep)
        add(f'cover-forearm.{tag}a', fore)
        # lower upper arm: rotation drum down to the elbow, full width, with the forearm's fold cut out of it (a clevis, like the knee)
        low = bone(np.array([epc[0], epc[1], Hue.bounds[0][2] - 1.0]), rue * 0.9, ey_, rel * 0.85, flat=1.25, lateral=(0, 1.0, 0), half_w=ma_['L'] / 2 + g_ + t_ + 3.3)
        fat = M_(bone(ey_ + fo, rel * 0.8 + 3, wrist + fo, 21.0, lateral=(0, 1.0, 0), half_w=f_half + 1.5, depth=[(t, r + 3.0) for t, r in fdep]))
        # design pass 2026-10-28: the forearm's full 142 deg fold stays; its cut's edges are rounded (a 4 mm morphological
        # opening: only removes material, so the clearance holds)
        add(f'cover-elbowfork.{tag}a', rounded(relief(low, hullof_(sweep_union(fat, ey_, [(U['ey'][1], -142, 2)], step=4.0))), 4.0))
        u = unit(tip - wrist); v = unit(np.cross(u, [0, 1.0, 0])) if abs(u[1]) < 0.9 else unit(np.cross(u, [1.0, 0, 0])); w = np.cross(u, v)
        bar = lambda segs, n_=2.4: M_(hull_rings([ring(c_, w, v, a_, b_, n=n_) for c_, a_, b_ in segs]))   # a rounded bar through sections
        if Wr is None:                                         # design pass 2026-10-28: a parallel gripper -- a palm block and two jaws
            # hands pass 2026-10-28: a parallel gripper that reads as one -- a palm block, a slide rail across its foot, and
            # two wide flat pads that close along it (faces 18 apart), each with a raised grip face on the inside
            body_ = bar([(wrist + u * t, 15 * f, 24 * f) for t, f in ((4, 0.9), (14, 1.0), (32, 1.0), (36, 0.94))])
            rail = bar([(wrist + u * 38.0 + v * sg * 26.0, 7.0, 4.0) for sg in (1, -1)], n_=3.0)
            jaws = []
            for sg in (1, -1):
                jaws.append(bar([(wrist + u * t + v * sg * 15.0, a_, 5.0) for t, a_ in ((34, 15.0), (44, 15.0), (76, 13.0), (82, 9.0))], n_=4.0))
                jaws.append(bar([(wrist + u * t + v * sg * 9.6, a_, 1.2) for t, a_ in ((50, 11.0), (76, 10.0))], n_=6.0))   # grip face
            jaws = Manifold.batch_boolean(jaws, OpType.Add); jaws = [jaws, rail]
            add(f'cover-hand.{tag}a', tm(body_ + jaws[0] + jaws[1]))
            add(f'trim-wrist.{tag}a', cyl(wrist, u, 15.0, 5.0))
        elif Wr.get('ujoint'):                                 # hands pass 2026-10-28: the U-joint wrist, nothing but actuators in the palm
            WS = dict(KS.wrist(J, side, M))
            wc = Wr['pitch'][0]; wz = wc[2]
            z_sl0, z_sl1 = rcw[2] + mw['L'] / 2 + 1.0, wz + 30.0              # the sleeve: roll can + the differential pair, to above the U-joint
            add(f'cover-wristsleeve.{tag}a', cyl(np.array([rcw[0], rcw[1], (z_sl0 + z_sl1) / 2]), [0, 0, 1.0], r_sl, z_sl0 - z_sl1))
            add(f'trim-wristpitch.{tag}a', cyl(np.array([rcw[0], rcw[1], z_sl1 + 2.0]), [0, 0, 1.0], r_sl + 0.8, 4.0))   # the cuff's lip
            # a ribbed rubber boot over the U-joint and the rods, sleeve to hand (it flexes; drawn at rest)
            zb0, zb1 = z_sl1 + 0.5, wz - 36.0                                 # down into the hand: over its frame plate
            boot = [rrect(np.array([wc[0] - 4.0, wc[1], z_]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), r_, r_ * 0.86, r_ * 0.8, k=12)
                    for z_, r_ in [(zb0 + (zb1 - zb0) * t_, (r_sl - 4.0) - 8.0 * t_ + (2.0 if i_ % 2 else 0.0)) for i_, t_ in enumerate(np.linspace(0, 1, 9))]]
            add(f'cover-wristboot.{tag}a', tm(Manifold.batch_boolean([Manifold.hull_points(np.concatenate([a_, b_]).astype(np.float32)) for a_, b_ in zip(boot, boot[1:])], OpType.Add)))
            cw = np.array([wc[0] + 4.0, wc[1], 0])
            zt = tip[2] - 50.0
            Lh = wz - zt; zk = wz - 0.50 * Lh                               # the knuckle line (matches KS.ujoint_wrist)
            # the palm, no can in it: a 26 mm dome over the U-joint, then the back of the hand at 21 half-thick over the frame
            # and the six actuators, thinning to the knuckles
            dome = [(wz + 26.0 * math.cos(th), max(26.0 * math.sin(th), 6.0), max(26.0 * math.sin(th), 6.0)) for th in np.linspace(0.15, 1.45, 6)]
            body_ = [(wz - 0.16 * Lh, 21.0, 40.0), (wz - 0.30 * Lh, 21.0, 44.0), (zk + 0.08 * Lh, 18.0, 44.0), (zk, 14.0, 42.0)]
            palm = [ring(np.array([cw[0], cw[1], z_]), w, v, a_, b_, n=2.4) for z_, a_, b_ in dome + body_]
            curl = -s * 1.0
            fingers, phal = [], []
            for fx, fl, fw in ((28.0, 0.90, 0.92), (9.5, 1.0, 1.0), (-9.5, 0.96, 0.97), (-28.0, 0.78, 0.86)):
                Lf = 0.56 * Lh * fl
                phal.append([])
                for k_, (t0, t1, c0, c1) in enumerate([(0.0, 0.44, 0.0, 10.0), (0.46, 0.74, 5.0, 14.0), (0.76, 1.0, 14.0, 22.0)]):
                    r0 = fw * (10.2 - 1.8 * k_); r1 = fw * (9.5 - 1.8 * k_ - (1.8 if k_ == 2 else 0.0))
                    p0 = np.array([cw[0] + fx * (1 + 0.04 * t0), cw[1] + curl * c0, zk + 4.0 - Lf * t0])
                    p1 = np.array([cw[0] + fx * (1 + 0.04 * t1), cw[1] + curl * c1, zk + 4.0 - Lf * t1])
                    fingers.append(bar([(p0, r0 * 1.15, r0), ((p0 + p1) / 2, r0 * 1.12, r0 * 0.98), (p1, r1 * 1.1, r1)], n_=2.2))
                    phal[-1].append((p0, p1, r0, r1))
            th0 = np.array([cw[0] + 34.0, cw[1] - s * 2.0, wz - 0.30 * Lh])
            th1 = th0 + np.array([12.0, curl * 8.0, -0.20 * Lh]); th2 = th1 + np.array([2.0, curl * 16.0, -0.16 * Lh])
            fingers.append(bar([(th0, 11.0, 11.0), (th1, 9.5, 9.0)], n_=2.2))
            fingers.append(bar([(th1 + (th2 - th1) * 0.08, 8.5, 8.0), (th2, 6.5, 6.0)], n_=2.2))
            # the hand pitches +-45 and yaws +-30 about the U-joint: carve what the sleeve, its lip and the forearm pair sweep
            fore = M_(cyl(np.array([rcw[0], rcw[1], (z_sl1 + wz + 80.0) / 2 + 2.0]), [0, 0, 1.0], r_sl + 1.5, 80.0 - z_sl1 + wz + 6.0))
            for k in ('wrist-R1laa', 'wrist-R1lab', 'wrist-R1roda', 'wrist-R1rodb'):
                fore = fore + M_(WS[f'{k}.{tag}a'])
            hand = M_(hull_rings(palm)) - hullof_(sweep_union(fore, wc, [((0, 1.0, 0), -45, 45), ((1.0, 0, 0), -30, 30)], scale=1.02, step=7.5))
            HAND_SPEC[tag] = dict(palm=tm(hand), phalanges=phal, thumb=[(th0, th1, 11.0, 9.5), (th1 + (th2 - th1) * 0.08, th2, 8.5, 6.5)],
                                  s=s, cw=cw, zk=zk, wc=wc, w=w, v=v, Lh=Lh)   # hand_grasp.py articulates these
            hand = Manifold.batch_boolean([hand] + fingers, OpType.Add)
            add(f'cover-hand.{tag}a', tm(hand))
        else:                                                  # (pre-2026-10-28) round sleeve (rolls) -> gunmetal pitch drum -> a hand around the yaw can
            WS = dict(KS.wrist(J, side, M)); g = lambda k: M_(WS[f'{k}.{tag}a'])
            z_sl0, z_sl1 = rcw[2] - mw['L'] / 2 - 1.0, pcw[2] + mw['D'] / 2 + 1.0
            add(f'cover-wristsleeve.{tag}a', cyl(np.array([rcw[0], rcw[1], (z_sl0 + z_sl1) / 2]), [0, 0, 1.0], r_sl, z_sl0 - z_sl1 if z_sl0 > z_sl1 else z_sl1 - z_sl0))
            drum = M_(cyl(pcw, [0, 1.0, 0], mw['D'] / 2 + 3.0, mw['L'] + 2 * (KS.G + KS.T) + 2.0))
            # hands pass 2026-10-28: cheek discs over the wrist plates' outer faces, coaxial with the pitch axis (so the hand
            # pitches clean), 1 mm under the sleeve's bottom -- the bolt faces stop showing between forearm and hand
            yp = max(abs(v_ - pcw[1]) for k in ('wrist-P0', 'wrist-P1') for v_ in WS[f'{k}.{tag}a'].bounds[:, 1])
            r_ch = (z_sl1 - pcw[2]) - 1.0
            cheeks = Manifold.batch_boolean([M_(cyl(np.array([pcw[0], pcw[1] + sg * (yp + 1.6), pcw[2]]), [0, 1.0, 0], r_ch, 2.4)) for sg in (1, -1)], OpType.Add)
            add(f'trim-wristpitch.{tag}a', tm(drum + cheeks - sweep_union(g('wrist-P0'), pcw, [((0, 1.0, 0), -75, 75)], scale=1.04, step=5.0)))
            rd = (pcw[2] - mw['D'] / 2 - 3.0) - ycw[2] - 2.0          # the hand's crown: a dome about the yaw axis, under the pitch drum
            cw = np.array([ycw[0] + 4.0, ycw[1], 0])
            crown = [(ycw[2] + rd * math.cos(th), max(rd * math.sin(th), 6.0)) for th in np.linspace(0.0, 1.35, 6)]
            zt = tip[2]
            # design pass 2026-10-28: a hand, not a capsule -- the crown and back of the hand still wrap the yaw can, then a palm
            # that thins to the knuckles, four fingers with a slight curl toward the palm, and an opposed thumb on the front
            # hands pass 2026-10-28: human-sized (the tip 50 mm lower: ~165 mm wrist to fingertip, was ~110), fingers in three
            # phalanges with a 1.2 mm knuckle gap and a taper, the thumb round and opposed (its tip turned in over the palm)
            zt = tip[2] - 50.0
            Lh = ycw[2] - zt; zk = ycw[2] - 0.46 * Lh                # the knuckle line
            body_ = [(ycw[2] - 0.20 * Lh, 33.0), (zk + 0.10 * Lh, 22.0), (zk, 16.0)]
            palm = [ring(np.array([cw[0], cw[1], z_]), w, v, a_, (40.0 * min(1.0, a_ / 30.0 + 0.3) if z_ > ycw[2] - 0.18 * Lh else 44.0), n=2.4) for z_, a_ in crown + body_]
            curl = -s * 1.0                                         # +y toward the palm (the body side) per unit curl
            fingers = []
            for fx, fl, fw in ((28.0, 0.90, 0.92), (9.5, 1.0, 1.0), (-9.5, 0.96, 0.97), (-28.0, 0.78, 0.86)):
                Lf = 0.56 * Lh * fl
                segs = [(0.0, 0.44, 0.0, 10.0), (0.46, 0.74, 5.0, 14.0), (0.76, 1.0, 14.0, 22.0)]   # phalanges: t0, t1, curl at each end
                for k_, (t0, t1, c0, c1) in enumerate(segs):
                    r0 = fw * (10.2 - 1.8 * k_); r1 = fw * (9.5 - 1.8 * k_ - (1.8 if k_ == 2 else 0.0))
                    p0 = np.array([cw[0] + fx * (1 + 0.04 * t0), cw[1] + curl * c0, zk + 4.0 - Lf * t0])
                    p1 = np.array([cw[0] + fx * (1 + 0.04 * t1), cw[1] + curl * c1, zk + 4.0 - Lf * t1])
                    fingers.append(bar([(p0, r0 * 1.15, r0), ((p0 + p1) / 2, r0 * 1.12, r0 * 0.98), (p1, r1 * 1.1, r1)], n_=2.2))
            th0 = np.array([cw[0] + 34.0, cw[1] - s * 2.0, ycw[2] - 0.26 * Lh])   # the thumb's root on the front of the palm
            th1 = th0 + np.array([12.0, curl * 8.0, -0.20 * Lh])
            th2 = th1 + np.array([2.0, curl * 16.0, -0.16 * Lh])                 # turned in, over the palm
            fingers.append(bar([(th0, 11.0, 11.0), (th1, 9.5, 9.0)], n_=2.2))
            fingers.append(bar([(th1 + (th2 - th1) * 0.08, 8.5, 8.0), (th2, 6.5, 6.0)], n_=2.2))
            hand = M_(hull_rings(palm)) - sweep_union(g('wrist-P1') + g('wrist-P0'), ycw, [((1.0, 0, 0), -45, 45)], scale=1.04, step=5.0)
            hand = Manifold.batch_boolean([hand] + fingers, OpType.Add)
            add(f'cover-hand.{tag}a', tm(hand))
                # shoulder yoke: the shoulder-pitch drum, out of the chest flank into the shoulder drum (the arm hangs from it)
        # shoulder, full-size humanoid language (H2/T2): a round pitch disc flush on the chest flank, a deltoid that
        # belongs to the arm (wraps the roll drum, flows into the upper arm), the chest top sloping down to meet it
        spc, src = U['sp'][0], U['sr'][0]
        # to the deltoid's inner face (the roll drum's RADIUS + 3 mm: the roll axis runs fore/aft), less a running gap that grows with size
        y_in = min(SHOULDER_FLANK() - 14.0, abs(spc[1]) + KS.ARM()['L'] / 2 + KS.G - 2.0)
        if True:                                              # the drum wraps the whole pitch can (the shell's crown fillet no longer hides it)
            y_in = abs(spc[1]) - KS.ARM()['L'] / 2 - 2.0   # from the pitch output face (covers the yoke plates)
        y_out = abs(src[1]) - (rsr + 3.0) - 2.0 * max(1.0, KS.R())
        r_disc = 42.0 * max(KS.R(), 0.8)                                     # covers the yoke plates (40 mm from the axis)
        dmid = np.array([spc[0], s * (y_in + y_out) / 2, spc[2]])
        disc, _, _, _ = housing(dmid, [0, s * 1.0, 0], KS.V['arm'], pad=r_disc - KS.ARM()['D'] / 2, fil=14.0, extra_len=(y_out - y_in) - KS.ARM()['L'])   # design pass: rounder, a shoulder not a puck (fil was 8)
        add(f'cover-shoulderyoke.{tag}a', disc)                              # coaxial with the pitch axis: turns in place
        ua_m = dict(out)[f'cover-upperarm.{tag}a']
        ax_ = np.asarray(U['sr'][1], float); c_ = U['sr'][0] + np.array([3.0, 0, 0])
        vv, ww = np.array([0, 1.0, 0]), np.array([0, 0, 1.0])
        rr_ = rsr + 3.0                                                       # the roll drum, 3 mm proud: coaxial, so it rolls clean
        shell_pts = np.concatenate([_circle(c_ + ax_ * t_, vv, ww, rr_ - fr_, 160) for t_, fr_ in
                                    [(s_ * (Lsr / 2 - 8.0 + 8.0 * np.sin(a_)), 8.0 * (1 - np.cos(a_))) for s_ in (-1, 1) for a_ in np.linspace(0, np.pi / 2, 7)]])
        top = np.concatenate(ua_m.metadata['loft'][:2])                      # the upper arm's top sections
        add(f'cover-deltoid.{tag}a', tm(Manifold.hull_points(np.concatenate([shell_pts, top]).astype(np.float32))))
    # ---- torso: chest, accent waist, pelvis (inside the K1's trunk envelope, our own blocks)
    T = M['Trunk']; lo, hi = T.bounds
    zs = J['ALeft_Shoulder_Pitch']['p'][2]
    Hl0 = KS.head_layout(J); z_d1 = Hl0['yaw'][0][2] - 25.5 - KS.G - KS.T
    zc1 = max(zs + 28 * KS.R(), z_d1 + KS.T + 3.0)                # the chest closes over the neck-yaw deck
    # torso in three: a chest that narrows to the waist (a V, not a box), the orange band at the bottom of the
    # rib cage, a slimmer abdomen down to a pelvis that flares out over the hips
    Rk = KS.R()
    z_ab, z_band, z_ch = 14.0 * Rk, 54.0 * Rk, 76.0 * Rk
    Wl = KS.waist_layout()
    if Wl is not None:                                          # 3-DoF waist: the chest starts at the pitch axis, a slim drum below
        z_ch = Wl['pitch'][0][2] - 0.45 * KS.WAIST()['D']
        if Wl.get('diff'):                                      # differential: the chest starts over the pair's drum
            z_ch = Wl['pitch'][0][2] - 0.55 * KS.WAIST()['D']   # the H2 way: the pair rides in the chest's floor
    if Wl is None:                                              # H2/T2: a chest shell that stops above a narrow dark waist
        z_w1 = z_ab - 2.0                                       # one piece again: from the pelvis line...
        zc1 = zs + 36.0 * Rk                                    # ...up over the shoulder-pitch drums (crown = zc1 + 10)
        y_cap = dict(out)['cover-shoulderyoke.la'].bounds[1][1] + 2.0 if KS.V['name'] == 'mini' else 1.10 * KS.CHEST()   # top corners just over the shoulder drums (tiny: its arms swing too close)
        if KS.V.get('arms'):                                    # lymb mini: J1 on the side plate, its face = the flank
            import lymb_arms
            y_cap = lymb_arms.flank(J)
            r_corner_ = lymb_arms.drum_r() + 3.0                # as on the full: the crown and the armpit clear J1's drum
            zc1 = max(zc1, zs + r_corner_ - 10.0 * Rk)
        chest = torso_shell(lo, hi, KS.CHEST(), z_w1, max(z_ch, z_w1 + 20.0 * Rk), zc1, zs, y_cap, Rk, r_corner_ if KS.V.get('arms') else 0.0)
        if KS.V.get('arms'):                                    # the J1 bore: its fixed drum skin + 1 mm, side plate to flank
            C_ = Manifold(Mesh(vert_properties=np.asarray(chest.vertices, np.float32), tri_verts=np.asarray(chest.faces, np.uint32)))
            yp_ = lymb_arms._plate(J)
            for sy_ in (1.0, -1.0):
                C_ -= Manifold.cylinder(y_cap - yp_ + 2.0, lymb_arms.drum_r() + 1.5, lymb_arms.drum_r() + 1.5, 96).rotate((-90.0 * sy_, 0, 0)).translate((0.0, sy_ * yp_, zs))
            chest = tm(C_)
        z_ch = z_w1                                             # (the panel groove spans the chest)
    else:                                                       # full: the same sleek shell, from the waist-pitch hub up
        y_cap = dict(out)['cover-shoulderyoke.la'].bounds[1][1] + 2.0   # the mini's shaping: corners just over the shoulder drums
        import lymb_arms
        if KS.V.get('arms'):
            y_cap = lymb_arms.flank(J)                          # J1's output face = the flank; J1 on the side plate, no adapter
            r_corner = max(lymb_arms.drum_r(), 85.0) + 3.0      # J1 drum skin and its foot plate (r 85) + skin gap
        else:                                                   # the body's own arms (lymb_check's comparison)
            y_cap, r_corner = 186.6, 85.0 + 3.0
        zc1 = max(zc1, zs + 36.0 * Rk, zs + r_corner - 10.0 * Rk)  # the crown clears it (crown = zc1 + 10)
        chest = torso_shell(lo, hi, KS.CHEST(), z_ch, z_ch + 20.0 * Rk, zc1, zs, y_cap, Rk, r_corner)
        if KS.V.get('arms'):                                    # the T2 study's column (see column_chest)
            chest = column_chest(chest.bounds[0][2], chest.bounds[1][2], zs, y_cap, (-97.0, 117.0), 0.97, r_corner, 72.5)
        for t_, sy_ in (('l', 1.0), ('r', -1.0)):                # lymb v10's J1 output face sits flush on the flank: a gunmetal
            r_j1 = dict(out)['cover-shoulderyoke.la'].bounds[1][2] - zs                    # bezel ring frames it, like the arm's pucks
            add(f'trim-j1ring.{t_}', tm(Manifold.cylinder(1.2, r_j1 + 2.0, r_j1 + 2.0, 96).translate((0, 0, -0.6))
                                        .__sub__(Manifold.cylinder(2.0, r_j1 - 3.0, r_j1 - 3.0, 96).translate((0, 0, -1.0)))
                                        .rotate((-90.0 * sy_, 0, 0)).translate((0.0, sy_ * (y_cap - 0.6), zs))))   # inlaid flush
        # J1 cooling (Cam: no fans): J1 conducts into the chest frame through its foot (gap pad) on the side plate; the arm's open ring on
        # the J1 face breathes through an opening in the flank, framed by the inlaid gunmetal bezel
        r_j1 = dict(out)['cover-shoulderyoke.la'].bounds[1][2] - zs
        cuts_ = []
        for t_, sy_ in (('l', 1.0), ('r', -1.0)):
            cuts_.append(Manifold.cylinder(1.3, r_j1 + 2.05, r_j1 + 2.05, 128).rotate((-90.0 * sy_, 0, 0))      # the bezel's inlay pocket
                         .translate((0.0, sy_ * (y_cap - 1.25), zs)))
            cuts_.append(Manifold.cylinder(54.0, 67.5, 67.5, 128).rotate((-90.0 * sy_, 0, 0))               # the J1 face opening: the arm's
                         .translate((0.0, sy_ * (y_cap - 53.0), zs)))                                          # open ring breathes through it
            cuts_.append(Manifold.cylinder(43.0, 71.0, 71.0, 128).rotate((-90.0 * sy_, 0, 0))               # behind the flank: the arm's J1 drum
                         .translate((0.0, sy_ * (y_cap - 53.0), zs)))                                          # skin (r 70, fixed, |y| 134..173) + 1 mm
        C_ = Manifold(Mesh(vert_properties=np.asarray(chest.vertices, np.float32), tri_verts=np.asarray(chest.faces, np.uint32)))
        chest = tm(C_ - Manifold.batch_boolean(cuts_, OpType.Add))
    zc_mid = z_ch + (zc1 - z_ch) * 0.52
    chest_m = chest                                             # torso pass: no panel groove -- one clean volume, like the K1
    E = KS.ELEC
    if KS.V['name'] == 'mini':
        xb = chest_m.bounds[0][0]
        Mc = M_(chest_m)                                        # exhaust slots through the (leaning) back wall at each slot's height
        cuts = [('box', [Mc.slice(zc).bounds()[0] - 2.0, -33.0, zc - 1.75], [7.0, 66.0, 3.5]) for zc in np.linspace(E['vent_out']['z'][0] + 3, E['vent_out']['z'][1] - 3, 5)]
        if Wl is None:                                          # intake grille, low front
            vy0, vy1 = E['vent_in']['y']; vz0, vz1 = E['vent_in']['z']
            for sy in (1, -1):                                   # one per side bay: the pack blocks the middle
                for zc in np.arange(vz0 + 2.0, vz1 - 1.0, 7.0):  # 3.5 mm slots on a 7 mm pitch: 50 % open
                    bb = Mc.slice(zc).bounds(); xc_ = (bb[0] + bb[2]) / 2     # torso pass: on the flank, under the arm, not the chest
                    cuts.append(('box', [xc_ - (vy1 - vy0) / 2, (bb[3] - 12.0) if sy > 0 else (bb[1] - 2.0), zc - 1.75], [vy1 - vy0, 14.0, 3.5]))
        if E['estop']:
            cuts.append(('xcyl', [xb, 0.0, E['estop']['z'] * KS.R()], 8.1, 6.0))      # e-stop: 16.2 mm hole in the back
        chest_m = cut_shell(chest_m, cuts)
    if Wl is not None and Wl.get('diff'):                       # the chest rolls and pitches over the yaw stage's drum: one arch
        c_ = Wl['pitch'][0]; z_top = pelvis_top_z()             # the yaw stage as the chest sees it: the pelvis top + the column
        ystage = M_(trimesh.creation.box(bounds=[[-76.0, -84.0, z_top - 60.0], [76.0, 84.0, z_top + 3.0]])) + M_(cyl(np.array([0, 0, (z_top + c_[2] - 8.0) / 2]), [0, 0, 1.0], 25.0, c_[2] - 8.0 - z_top))
        ystage = ystage + waist_ball(c_, 2.0)                    # the sleeve's ball turns in its own socket
        mw_ = KS.WAIST(); yd = Wl['ym'] + mw_['L'] / 2 + KS.G + KS.T + 4.0; rd = mw_['D'] / 2 + 5.0   # the pair's drum: round about the
        t_ = np.linspace(0, 2 * np.pi, 96, endpoint=False); R_ = []                                   # pitch axis, so pitching never moves it
        for y_ in np.linspace(-yd, yd, 41):
            e = max(0.0, abs(y_) - (yd - 12.0)); rr = rd - 12.0 + math.sqrt(max(144.0 - e * e, 0.0)) if e else rd
            R_.append(np.c_[c_[0] + rr * np.cos(t_), np.full(96, y_), c_[2] + rr * np.sin(t_)])
        chest_m = tm(M_(chest_m) + M_(ring_loft(R_)))
        chest_m = relief(chest_m, sweep_union(ystage, c_, [((1.0, 0, 0), -25, 25), ((0, 1.0, 0), -45, 25)], scale=1.0, step=2.5))   # the chest's floor: 45 deg forward (need 40)
    elif KS.waist_layout() is not None:                         # the waist-pitch stator plate turns in a thin internal pocket
        Wp_ = KS.waist_layout()['pitch'][0]
        WS_ = dict(KS.waist()); mw_ = KS.WAIST(); rc__ = KS.waist_layout()['roll'][0]
        barrel = M_(roll_barrel(rc__)) if KS.V.get('arms') == 'lymb' else M_(cyl(rc__, [1.0, 0, 0], mw_['D'] / 2 + 9.0, 2 * (mw_['L'] / 2 + KS.G + KS.T + 4.0)))   # the roll stage the chest pitches over
        roll_stage = M_(WS_['waist-W3']) + M_(WS_['waist-W2']) + barrel
        chest_m = relief(chest_m, hullof_(sweep_union(roll_stage, Wp_, [((0, 1.0, 0), -65, 35)], scale=1.04, step=5.0)))   # one clean arch under the chest
    if KS.V['name'] == 'mini':                                  # the back pack's opening (140 x 155): the pack face closes it
        plo, phi = KS.pack_box()                                  # the pack hatch: its back face fills it, flush low, 6 mm in high
        OPEN = [('box', [plo[0] - 100.0, plo[1] - 0.5, plo[2] - 0.5], [100.5, phi[1] - plo[1] + 1.0, phi[2] - plo[2] + 1.0])]
        chest_m = cut_shell(chest_m, OPEN)
    add('cover-chest', chest_m)
    if Wl is None:
        pass                                                    # one-piece torso: no separate waist band
    else:                                                       # H2-style waist: three coaxial pieces, no slots -- each shell turns
        mw = KS.WAIST(); pc_, rc_ = Wl['pitch'][0], Wl['roll'][0]   # about its own joint axis, so nothing needs cutting away
        WS = dict(KS.waist())
        r_d = math.hypot(mw['L'] / 2 + KS.G + KS.T + 2.0, mw['D'] / 2) + 4.0
        z_d = KS.Z_D0() + KS.T + 1.0                              # on the pelvis top, clear of the deck
        # yaw stage (design pass 2026-10-28): an abdomen, not a bare can -- full and wide over the pelvis, waisting up to the
        # roll axis; it turns as one piece on the pelvis top (flat, with a gap), so it needn't be round
        ab = [rrect(np.array([0, 0, z_]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), r_d * ky_, r_d * kx_, r_d * 0.5 * min(ky_, kx_), k=14)
              for z_, ky_, kx_ in ((z_d, 1.14, 0.96), (z_d + 0.35 * (rc_[2] - z_d), 1.06, 0.94), (rc_[2], 0.98, 0.92))]   # torso pass: slim, not a bean
        if Wl.get('diff'):                                      # differential: one yaw-stage shell over the pair, no roll barrel or hub
            z_top = pelvis_top_z()                              # the one thing between pelvis and chest: a satin sleeve on the column
            sl_ = M_(cyl(np.array([0, 0, (z_top + 1.0 + pc_[2] - 42.0) / 2]), [0, 0, 1.0], 22.0, pc_[2] - 42.0 - z_top - 1.0))
            add('cover-waist', tm(sl_ + (waist_ball(pc_) - Manifold.sphere(WAIST_BALL[0] - 3.0, 128).translate(list(pc_)))))   # sleeve + hollow dome
        elif KS.V.get('arms') == 'lymb':                        # Cam 2026-12-19: the abdomen continues the pelvis (abdomen())
            w_, b_ = abdomen(z_d, rc_, mw)
            add('cover-waist', w_); add('cover-waistroll', b_)
        else:
            add('cover-waist', hull_rings(ab))
            add('cover-waistroll', cyl(rc_, [1.0, 0, 0], mw['D'] / 2 + 9.0, 2 * (mw['L'] / 2 + KS.G + KS.T + 4.0)))   # roll barrel (roll stage)
    if Wl is not None and not Wl.get('diff'):
        hub = M_(cyl(pc_, [0, 1.0, 0], mw['D'] / 2 + 10.0, 0.62 * 2 * KS.CHEST() * 0.90)) - \
            sweep_union(M_(WS['waist-W3']), pc_, [((0, 1.0, 0), -65, 65)], scale=1.03, step=5.0)   # W3's pocket, inside the hub
        add('trim-waisthub', tm(hub))                         # gunmetal pitch hub (chest): carries the chest mount
    if Wl is None:
        if KS.V['name'] == 'mini':                              # intake grille, low front (the abdomen is the torso shell now)
            plo, phi = KS.pack_box()
            rings = [rrect(np.array([(plo[0] + phi[0]) / 2, 0, z_]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), phi[1] - d_, (phi[0] - plo[0]) / 2 - d_, 6.0)
                     for z_, d_ in ((plo[2], 1.5), (plo[2] + 1.5, 0.0), (phi[2] - 1.5, 0.0), (phi[2], 1.5))]
            add('cover-pack', hull_rings(rings))                  # the pack case (PA12): slides into the bay, its back is the hatch
    if KS.V['name'] == 'mini' and KS.ELEC['estop']:             # the e-stop: red 40 mm mushroom on the upper back
        es = KS.ELEC['estop']; xb = chest_m.bounds[0][0]
        head = cyl(np.array([xb - es['proud'] + 6.0, 0, es['z'] * KS.R()]), [1.0, 0, 0], es['head_d'] / 2, 12.0)
        stem = cyl(np.array([xb - es['proud'] / 2 + 1.0, 0, es['z'] * KS.R()]), [1.0, 0, 0], 11.0, es['proud'] - 10.0)
        add('estop-head', head); add('estop-collar', stem)
    # pelvis, K1-style: a block that wraps the two hidden hip-roll cans and follows their round bellies in,
    # then a narrow keel dropping between the hip drums
    rl = KS.layout(J, 'Left')['roll'][0]; m06 = KS.BIG(); Rk = KS.R()
    x0, x1 = lo[0] + 10, hi[0] - 12; xm, xh = (x0 + x1) / 2, (x1 - x0) / 2
    xh = max(xh, (max(abs(rl[0] - m06['L'] / 2 - xm), abs(rl[0] + m06['L'] / 2 - xm)) + 5.0) / 0.88)   # deep enough for the roll cans
    z_pt = 14.0 * Rk if KS.waist_layout() is None else KS.Z_D0() + KS.T + 0.5   # waist: the pelvis closes over the deck
    if KS.waist_layout() is not None and KS.waist_layout().get('diff'):
        z_pt = pelvis_top_z()                                   # the H2 way: the pelvis closes over the yaw motor
    secs = [rrect(np.array([xm, 0, z_pt]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), KS.CHEST() * 0.84, xh, 24.0 * Rk)]   # meets the torso; flares over the hip cans below
    for th in np.linspace(0, np.pi / 2, 7):                     # the cans' lower quadrant, 5 mm proud
        r_ = m06['D'] / 2 + 5.0
        y_, z_ = rl[1] + r_ * np.cos(th), rl[2] - r_ * np.sin(th)
        secs.append(rrect(np.array([xm, 0, z_]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), max(y_, 30.0 * Rk), xh, 24.0 * Rk))   # constant depth: a box, like the torso
    upper = Manifold.hull_points(np.concatenate(secs).astype(np.float32))
    zk = rl[2] - m06['D'] / 2 - 5.0
    rk_ = 14.0 * Rk                                             # keel: one rounded box between the hip drums, filleted bottom
    kb = zk - 34.0 * Rk
    keel = [rrect(np.array([xm, 0, zk + 20 * Rk]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), 40.0 * Rk, xh * 0.8, 16.0 * Rk)]
    keel += [rrect(np.array([xm, 0, kb + rk_ * (1 - math.sin(th))]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]),
                   40.0 * Rk - rk_ * (1 - math.cos(th)), xh * 0.8 - rk_ * (1 - math.cos(th)), max(16.0 * Rk - rk_ * (1 - math.cos(th)), 3.0))
             for th in np.linspace(0, np.pi / 2, 6)]
    pel = upper + Manifold.hull_points(np.concatenate(keel).astype(np.float32))
    if KS.V['name'] in ('mini', 'full'):                        # a plain rounded box, like the head: just the safety cover over the
        bx0, bx1 = rl[0] - m06['L'] / 2 - KS.G - KS.T - 6.0, rl[0] + m06['L'] / 2 + KS.G + KS.T + 6.0      # two hip-roll cans, tucked under the torso
        by = rl[1] + m06['D'] / 2 + 4.0
        if KS.waist_layout() is not None:                       # full: it also carries the waist-yaw motor's deck
            wd = KS.WAIST()['D'] / 2 + 14.0
            bx0, bx1 = min(bx0, -wd), max(bx1, wd)
        bz0, bz1 = rl[2] - m06['D'] / 2 - 4.0, (z_ab - 2.0) if KS.waist_layout() is None else z_pt
        rcp, rfb = 0.46 * min(by, (bx1 - bx0) / 2), m06['D'] / 2 + 4.0     # bottom radius = the cans': concentric, clear of the drums
        oval = lambda c_, a_, b_, n_=2.6, k=72: (lambda t_: np.c_[c_[0] + b_ * np.sign(np.cos(t_)) * np.abs(np.cos(t_)) ** (2 / n_), a_ * np.sign(np.sin(t_)) * np.abs(np.sin(t_)) ** (2 / n_), np.full(k, c_[2])])(np.linspace(0, 2 * np.pi, k, endpoint=False))
        bring = (lambda z_, d_, k_=1.0: oval(np.array([(bx0 + bx1) / 2, 0, z_]), by * k_ - d_, (bx1 - bx0) / 2 - min(d_, 6.0))) if KS.V.get('arms') == 'lymb' else \
            lambda z_, d_, k_=1.0: rrect(np.array([(bx0 + bx1) / 2, 0, z_]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), by * k_ - d_, (bx1 - bx0) / 2 - min(d_, 6.0), max(rcp - min(d_, 6.0), 3.0), k=14)
        # design pass 2026-10-28: hips, not a box -- widest over the cans, drawing in to meet the waist (plan corners rounder too)
        prs = [bring(bz0 + rfb * (1 - math.sin(th)), rfb * (1 - math.cos(th))) for th in np.linspace(np.pi / 2, 0, 11)] + \
              [bring(rl[2] + 0.5 * (bz1 - rl[2]), 0.0, 0.94), bring(bz1, 0.0, max(0.62, min(0.86, KS.CHEST() * 0.60 / by)))]   # torso pass: its top meets the narrow waist
        pel = Manifold.hull_points(np.concatenate(prs).astype(np.float32))
    got = dict(out)
    for side in ('Left', 'Right'):
        t = side[0].lower(); lay = KS.layout(J, side)
        collar = M_(got[f'cover-hipneck.{t}l']) + M_(got[f'cover-hipyaw.{t}l'])
        hullof = lambda m_: Manifold.hull_points(np.asarray(m_.to_mesh().vert_properties[:, :3], np.float32))   # one smooth convex cut, not a faceted scoop
        pel = pel - hullof(sweep_union(collar, lay['pitch'][0], [((0, 1.0, 0), -110, 50)], scale=1.04))          # the thigh swings under the pelvis
        hr_m = dict(KS.leg(J, side))[f'chassis-hipR.{t}l']
        # the hip-roll bracket crosses the gap under the pelvis: sheathe it in a gunmetal guard so no bare aluminium shows
        upper = tm(M_(hr_m) ^ Manifold.cube([400, 400, 400]).translate([-200, -200, lay['pitch'][0][2] + (m06['D'] * 0.5 if KS.V.get('leg_in') else -20.0)]))
        gv = np.concatenate([upper.vertices + np.array([dx, 0, 0]) for dx in (-2.0, 2.0)])
        guard = tm(Manifold.hull_points(gv.astype(np.float32)))
        add(f'cover-hipguard.{t}l', guard)
        gc_ = guard.bounds.mean(0)
        brk = M_(guard).translate(list(-gc_)).scale([1.2, 1.0, 1.0]).translate(list(gc_)) + M_(hr_m)   # the bracket: an internal slot
        pel = pel - sweep_union(brk, lay['roll'][0], [((1.0, 0, 0), -24, 48)], scale=1.03, step=2.0)
        if KS.V['name'] == 'tiny':                              # the tiny's drum rolls in too close for an arch: keep the swept cut
            pel = pel - sweep_union(M_(got[f'cover-hip.{t}l']), lay['roll'][0], [((1.0, 0, 0), -24, 48)], scale=1.03, step=2.0)
        else:
            pel = pel - roll_arch(got[f'cover-hip.{t}l'], lay['roll'][0], (-24, 48), pel, rmin=m06['D'] / 2 + 7.0)            # the drum: one clean round arch

    for t_ in ('l', 'r'):                                       # the hip-roll face caps sit in round recesses (coaxial: no rubbing)
        if f'cover-hip.{t_}lface' in got:
            fb = got[f'cover-hip.{t_}lface'].bounds; rc_ = (fb[0] + fb[1]) / 2; rr_ = (fb[1][2] - fb[0][2]) / 2 + 1.5
            pel = pel - Manifold.cylinder(fb[1][0] - fb[0][0] + 3.0, rr_, rr_, 128).rotate([0, 90, 0]).translate([fb[0][0] - 1.5, rc_[1], rc_[2]])
    if KS.waist_layout() is not None and KS.waist_layout().get('diff'):   # the yaw output disc turns flush in the pelvis top
        W_ = KS.waist_layout(); mw_ = KS.WAIST()
        pel = pel - Manifold.cylinder(40.0, mw_['out'][0] / 2 + 12.0, mw_['out'][0] / 2 + 12.0, 96).translate((0.0, 0.0, pelvis_top_z() - 4.0))
    if KS.V.get('arms') == 'lymb':
        pel, pel_m = elegant_pelvis(pel)
    add('cover-pelvis', pel_m if KS.V.get('arms') == 'lymb' else tm(pel))                                # design pass 2026-10-28: a pelvis shell over the hip-roll cans again,
                                                                # so the torso reads as one sculpted body down to the hips
    # ---- neck + head: a graphite neck drum, an egg helmet with a visor band
    Hl = KS.head_layout(J)
    if KS.V['name'] == 'mini':
        nz0, nw = Hl['yaw'][0][2] + 20.0, (30.0, 34.0)
    else:                                                       # yaw motor up in the neck: a wider neck from just above the chest dome
        nz0, nw = zc1 + 14.0 * KS.R() + 1.0, (max(33.0, KS.HEAD()['D'] / 2 + 3.0), max(36.0, KS.HEAD()['D'] / 2 + 3.0))
    nz1 = Hl['pitch'][0][2] - max(33.0, KS.HEAD()['D'] / 2 + 4.5) + 2.0   # 2 mm into the pitch drum (round about the pitch axis: no clash)
    if Wl is None:                                              # one round satin column, sunk into the chest crown (round: it yaws clean)
        nz0 = min(nz0, zc1 + 6.0 * Rk - 8.0)
    add('cover-neck', cyl(np.array([Hl['yaw'][0][0], 0, (nz0 + nz1) / 2]), [0, 0, 1.0], max(nw), nz1 - nz0))
    if KS.V['name'] != 'mini':                                  # round neck base, coaxial with the yaw: chest dome up into the neck
        yz0 = zc1 + 2.0
        add('trim-neckbase', cyl(np.array([Hl['yaw'][0][0], 0, (yz0 + nz0 + 4) / 2]), [0, 0, 1.0], max(31.5, KS.HEAD()['D'] / 2 + 1.5), nz0 + 4 - yz0))
    # the cortex head is its own product (cortex/cortex.loon): its skin comes from there; the neck keeps the pitch drum + dock trim
    hp = KS.head_layout(J)['pitch'][0]; Rk = KS.R()
    HF = KS.head_frame(J, M)
    hh, hw = HF['hh'], HF['hw']
    hc = np.array([HF['x_face'] - HF['hd'], 0.0, HF['zb'] + hh / 2])
    for n_, m_ in KS.cx_parts(KS.CX_SHELL, (HF['ox'], HF['oy'], HF['zb']), KS.cx_scale(HF)):
        add(n_, m_)
    m_h = KS.HEAD()
    r_hub, yo_ = max(33.0, m_h['D'] / 2 + 4.5), m_h['L'] / 2 + KS.G + KS.T + 1.0
    y0_, y1_ = -yo_, m_h['L'] / 2 + 0.5                         # the head-pitch drum in two coaxial halves: neck side (over the
    add('cover-headhub', cyl(np.array([hp[0], (y0_ + y1_) / 2, hp[2]]), [0, 1.0, 0], r_hub, y1_ - y0_))   # stator plate) and head side
    add('cover-headcheek', cyl(np.array([hp[0], (y1_ + 0.5 + yo_ + 0.5) / 2, hp[2]]), [0, 1.0, 0], r_hub, yo_ - y1_))   # (over the dock bracket)
    yd = m_h['L'] / 2 + KS.G + KS.T
    dock = [rrect(np.array([hp[0], 0, KS.DOCK_Z(J) + dz_]), np.array([0, 1.0, 0]), np.array([1.0, 0, 0]), yd + 3.0, 37.0 * Rk, 8.0, k=10)
            for dz_ in (-1.0, KS.T + 0.4)]
    win = [('box', [hp[0] + a, b, KS.DOCK_Z(J) - 3.0], [c - a, d - b, KS.T + 6.0]) for a, b, c, d in KS.DOCK_WIN]
    win += [('box', [hp[0] + x - r, y - r, KS.DOCK_Z(J) - 3.0], [2 * r, 2 * r, KS.T + 6.0]) for x, y, r in KS.DOCK_HOLES]
    if KS.V['name'] not in ('mini', 'full'):                       # mini/full: the pedestal saddle is the dock (neck pass 2)
        add('trim-headdock', cut_shell(hull_rings(dock), win))   # the dock face (gunmetal): pogo + latch windows, cone studs (magnets pull through the skin)
    # the neck, in the torso/cortex language (Cam: "work on the neck"): a soft yaw sleeve grows out of the crown and
    # cradles the pitch drum; a gunmetal parting ring marks the yaw seam; gunmetal pucks on the drum ends are the joint;
    # a satin saddle under the head carries the dock face (no bare plates or stalk)
    z_cr = dict(out)['cover-chest'].bounds[1][2]                 # the chest crown
    zb_, zt_ = z_cr - 3.0, hp[2] - 6.0
    secs = [(zb_, 1.48, 1.34), (z_cr + 0.45 * (zt_ - z_cr), 1.24, 1.16), (zt_, 1.08, 1.06)]   # pass 2: wider, fuller
    add('cover-necksleeve', hull_rings([rrect(np.array([hp[0], 0, z_]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]),
                                              kx * r_hub, ky * max(r_hub, yo_ + 3.0), 0.55 * r_hub, k=12) for z_, kx, ky in secs]))
    # design pass 2026-10-28: the yaw seam as a 2 mm line inlaid on the sleeve itself -- each ring follows the sleeve's own
    # taper at its height, 0.3 proud (was a flat collar 2.5 proud on the chest)
    kxy = lambda z_: [np.interp(z_, [q[0] for q in secs], [q[i] for q in secs]) for i in (1, 2)]
    ring_ = [rrect(np.array([hp[0], 0, z_]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]),
                   kxy(z_)[0] * r_hub + 0.3, kxy(z_)[1] * max(r_hub, yo_ + 3.0) + 0.3, 0.55 * r_hub + 0.3, k=12) for z_ in (z_cr + 2.0, z_cr + 4.0)]   # design pass: a 2 mm inlaid line, 0.3 proud of the sleeve's foot (was a 2.6 tall collar, 2.5 proud)
    add('trim-neckring', hull_rings(ring_))                      # the yaw seam
    for t_, yf in (('r', y0_ - 0.6), ('l', yo_ + 0.6)):
        add(f'trim-neckpuck.{t_}', cyl(np.array([hp[0], yf, hp[2]]), [0, 1.0, 0], r_hub - 5.0, 1.2))   # the pitch joint, flush
    zdk = KS.DOCK_Z(J)
    # pass 2 (Cam: "the head is still not attached"): the saddle is a pedestal that meets the head floor flush across
    # most of its flat area and flares down to the pitch drum, enclosing the dock plates -- the head visibly sits on it
    zhf = HF['zb']                                               # the head floor = the dock mating face
    top_a, top_b = (50.0, 70.0) if KS.V['name'] == 'full' else (32.0, 48.0)   # inside the head floor's flat (cortex-full / cortex)
    z_lo = max(zdk - 10.0, hp[2] + r_hub + 3.0)                  # just clear of the pitch drum's crown
    dk_ = next((m for n, m in KS.head(J) if n == 'head-dock'), None)          # the structural dock plate under the head
    xs0, xs1 = (dk_.bounds[0][0], dk_.bounds[1][0]) if dk_ is not None else (hp[0] - top_a, hp[0] + top_a)
    xt_, at_ = (xs0 + xs1) / 2.0, max(top_a, (xs1 - xs0) / 2.0 + 3.0)            # the pedestal top covers it, +3 mm
    sad = [rrect(np.array([hp[0], 0, z_lo]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), 0.95 * r_hub, 0.80 * r_hub, 0.45 * r_hub, k=14)] + \
          [rrect(np.array([xt_, 0, z_]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), at_ - d_, top_b - d_, 0.45 * top_a - d_, k=14)
           for z_, d_ in ((zhf - 4.0, 4.0), (zhf, 0.0))]
    # cheeks (Cam: "zero daylight at every pitch"): a cowl concentric with the pitch axis wraps the drum crown by 5 mm,
    # so it rides the drum at every pitch; +-40 deg keeps it above the yaw sleeve even at full pitch (49 deg)
    r_in, r_out, ycw = r_hub + 0.6, r_hub + 5.6, min(0.80 * r_hub, yo_ - 1.0)
    ang = np.radians(np.linspace(-40.0, 40.0, 9))
    wedge = Manifold.hull_points(np.array([[hp[0], y_, hp[2]] for y_ in (-ycw, ycw)] +
                                          [[hp[0] + 2.0 * r_out * np.sin(a), y_, hp[2] + 2.0 * r_out * np.cos(a)]
                                           for a in ang for y_ in (-ycw, ycw)], dtype=np.float32))
    cowl = M_(cyl(np.array([hp[0], 0, hp[2]]), [0, 1.0, 0], r_out, 2 * ycw)) - M_(cyl(np.array([hp[0], 0, hp[2]]), [0, 1.0, 0], r_in, 2 * ycw + 2.0))
    add('cover-dockcollar', tm(M_(hull_rings(sad)) + (cowl ^ wedge)))   # the pedestal the head seats on, plus its cheeks
    # ear caps: the head-pitch axis, orange, both sides
    hp_ = J['Head_pitch']['p']
    for s in (1, -1):
        add(f'puck-ear.{"l" if s > 0 else "r"}', cyl(np.array([hp_[0], s * (hw - 1.0), hc[2] - hh * 0.02]), [0, 1.0, 0], 17.0, 4.0))
    out = out if JOINT_CAPS else [(n, m) for n, m in out if not n.startswith('puck-')]   # caps off: plain satin drums, like the K1
    return own_arms_off(out)


PERM = {0: np.array([[0, 1, 0], [0, 0, 1], [1, 0, 0.]]), 1: np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0.]]), 2: np.eye(3)}


def clip(plate, shell, wall=2.0):
    """router-cut profile = plate profile inside the shell's section, inset by the wall (plates are planar)."""
    P = Manifold(Mesh(vert_properties=np.asarray(plate.vertices, np.float32), tri_verts=np.asarray(plate.faces, np.uint32)))
    lo, hi = plate.bounds
    ax = int(np.argmin(hi - lo))
    R = PERM[ax]
    Rt = lambda R_: np.hstack([R_, np.zeros((3, 1))])
    Sr = shell.transform(Rt(R))
    sec = (Sr.slice(lo[ax] + 0.1) ^ Sr.slice(hi[ax] - 0.1)).offset(-wall, JoinType.Round)
    cut = Manifold.extrude(sec, hi[ax] - lo[ax] + 2).translate([0, 0, lo[ax] - 1]).transform(Rt(R.T))
    parts = sorted((P ^ cut).decompose(), key=lambda q: -q.volume())
    if not parts:                                               # no shell over it (open hips): the plate stays whole
        return plate
    return tm(parts[0])                                        # router-cut part = the main body (drops slivers)


def own_arms_off(parts):
    """arms='lymb' (full): the body's own arm parts (.la / .ra) go; lymb_arms places two Lymb Pros instead."""
    if not KS.V.get('arms'):
        return parts
    return [(n, m) for n, m in parts if not n.endswith(('.la', '.ra'))]


def structure(out=None):
    """the plate frame clipped inside its shells; motors pass through untouched."""
    out = out or design()
    S = Manifold.batch_boolean([Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))
                                for n, m in out if n.split('-')[0] in ('cover', 'puck', 'trim', 'accent')], OpType.Add)
    C = [(n, m if (n.startswith(('rs', 'elec', 'node', 'cover-baffle', 'cortex-', 'dock-')) or 'hipR' in n or 'elbowE2' in n or 'yokeP2' in n or n.startswith(('waist-', 'wrist-', 'torso-rail', 'torso-latch', 'pelvis-deck', 'cable-'))) else clip(m, S)) for n, m in KS.structure()]   # these span a joint's parting gap
    if KS.V.get('arms'):                                            # rose's arms: two lymbs (lymb_arms.py), pose LYMB_POSE
        import lymb_arms
        return own_arms_off(C) + lymb_arms.parts(KS.world()[0], os.environ.get('LYMB_POSE', 'zero'))
    return C


def model():
    out = design()
    out = out + structure(out)
    out = [(n, K.simplify(m, grid=1.0) if len(m.faces) > 20000 else m) for n, m in out]   # swept relief cuts: decimate for the viewer only
    return dict(hip_x=0.0, plane=0.0, legs=[], body=None, walls=[], extra=out,
                note='mini humanoid: our coaxial housings + bone links on the K1 joint layout, RobStride inside every drum',
                posed={}, only=True, ground=True)
