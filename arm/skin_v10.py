"""lymb v10 skin: the quad00 humanoid's design language over the fork arm, RENDER ONLY.

Port of quad00/skin.py's approach (read-only there): each segment's shell is a hull of superellipse
sections taken along the segment's own axis, each section the structure's extent in that slice plus a
2.5 mm standoff, with domed ends; every pitch joint whose axis crosses the shells gets a flush graphite
puck (r = 0.78 x the motor's), every roll joint a thin gunmetal ring at its parting plane, and the tool
roll the one orange accent ring - the humanoid's palette (satin-black covers, graphite pucks, gunmetal
trim, orange accent, aluminium plate). Nothing here changes a plate: the plates stay the structure, the
shells are stand-ins for printed (MJF PA12) covers on them, and they are not in any check.

Segments (link frame, v10):
  base      a drum over the J1 RS04 and its collar        pedestal  a square shell over the desk tube
  turret    over the disc and tower plates (the shoulder) upper     J2 lobe -> the J3 cartridge (a bicep)
  upperd    J3 output -> the elbow axis                    fore      the elbow axis -> the wrist axis (+ yoke)
  wrist     the wrist axis -> the tool flange (over J7)

Used by render_v10.py:  frag(q, at, R0, prefix, outdir) -> loon text (the arm + its skin, no header).
Needs numpy, trimesh, manifold3d (run under uv like quad00).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..'))
import numpy as np
import trimesh
from manifold3d import Manifold, OpType
import rose_fork as F
import rose_arm_geom as Gm

MARGIN = 2.5          # mm, shell standoff (quad00 skin.MARGIN)
CW = os.environ.get('LYMB_CW', 'black')   # v10.8 colourways (rose): 'black' = all black; 'white' = white links, black joints
# lymb-mini: the link skin's material. plastic = MJF PA12 sleeves (v10.8, the default); metal = formed 5052 sleeves,
# 0.8 mm, anodized in the colourway (bead-blast satin), split on the same seams and clipped the same way
SKIN = os.environ.get('LYMB_SKIN', 'plastic')
if SKIN not in ('plastic', 'metal'):
    raise SystemExit('LYMB_SKIN must be plastic or metal, not %r' % SKIN)
_LINK = '0.925 0.925 0.918' if CW == 'white' else '0.071 0.071 0.075'
_SKIN_MAT = ('[material "skin" %s 0.0 0.55]' % _LINK if SKIN == 'plastic'      # v10.8: black #121213 / white #ECECE9 (linear), satin
             else '[material "skin" %s 0.85 0.42]' % ('0.78 0.79 0.80' if CW == 'white' else _LINK))   # anodized 5052: clear (white cw) / black
SKIN_MATS = '\n'.join([
    _SKIN_MAT,
    '[material "joint" 0.071 0.071 0.075 0.0 0.55]',       # v10.8: joints are black on both colourways
    '[material "drum" 0.071 0.071 0.075 0.6 0.4]',         # v10.8: 6061, black anodized satin (the heat-sinking drums + caps)
    '[material "puck" 0.06 0.062 0.066 0.6 0.38]',         # graphite (v10.7 and the body J1 ring)
    '[material "trim" 0.30 0.32 0.34 0.8 0.35]',           # gunmetal
    '[material "accent" 1.0 0.144 0.0 0.0 0.35]',
    # 2026-12-18 (Cam: round-3 2): the hairline in each drum cap's ring groove - its own material so a colourway can make
    # it the accent (LYMB_CAPRING=accent) or leave it a dark line (default)
    '[material "capring" %s]' % ('1.0 0.144 0.0 0.0 0.35' if os.environ.get('LYMB_CAPRING') == 'accent' else '0.03 0.03 0.032 0.0 0.6'),         # muni orange #ff6a00 in linear (the renderer is linear: 0.416 sRGB read as yellow) (Cam 2026-12-17, was Make green #39ff14) - the one accent, the tool-flange inlay
    '[material "sheet_dark" 0.02 0.02 0.022 0.8 0.35]',    # 5052 plate, black anodized (shows only inside the ring pucks)
    '[material "cable_dark" 0.02 0.02 0.02 0.0 0.7]',      # black silicone harness
]) + '\n'


# ---------------------------------------------------------------- quad00 skin.py, ported
def _ring(c, v, w, a, b, n=2.6, k=48):
    t = np.linspace(0, 2 * np.pi, k, endpoint=False)
    ct, st = np.cos(t), np.sin(t)
    x = a * np.sign(ct) * np.abs(ct) ** (2 / n)
    y = b * np.sign(st) * np.abs(st) ** (2 / n)
    return c[None, :] + x[:, None] * v[None, :] + y[:, None] * w[None, :]


def loft(P, u, n=2.6, slices=12, margin=MARGIN, dome=(True, True), dome_k=0.28):
    """A smooth shell over points P (mm) along axis u: per-slice extent + margin, superellipse n."""
    u = np.asarray(u, float) / np.linalg.norm(u)
    y = np.array([0, 1.0, 0]) if abs(u[1]) < 0.9 else np.array([0, 0, 1.0])
    v = y - u * (y @ u)
    v /= np.linalg.norm(v)
    w = np.cross(u, v)
    pu, pv, pw = P @ u, P @ v, P @ w
    u0, u1 = pu.min(), pu.max()
    edges = np.linspace(u0, u1, slices + 1)
    rings = []
    sec = []
    for i in range(slices):
        lo, hi = edges[i], edges[i + 1]
        m = (pu >= lo - 1e-6) & (pu <= hi + 1e-6)
        if m.sum() < 3:
            continue
        vc, wc = (pv[m].min() + pv[m].max()) / 2, (pw[m].min() + pw[m].max()) / 2
        a, b = (pv[m].max() - pv[m].min()) / 2 + margin, (pw[m].max() - pw[m].min()) / 2 + margin
        sec.append((lo, hi, vc, wc, a, b))
        for uu in (lo, hi):
            rings.append(_ring(uu * u + vc * v + wc * w, v, w, a, b, n))
    for end, sgn, on in ((0, -1, dome[0]), (-1, 1, dome[1])):
        lo, hi, vc, wc, a, b = sec[end]
        uu = lo if sgn < 0 else hi
        dz = max(margin, dome_k * min(a, b)) if on else margin
        for f, d in (((0.96, 0.3), (0.86, 0.6), (0.66, 0.85), (0.38, 1.0)) if on else ((0.94, 1.0),)):
            rings.append(_ring((uu + sgn * dz * d) * u + vc * v + wc * w, v, w, a * f, b * f, n))
    H = Manifold.hull_points(np.concatenate(rings).astype(np.float32))
    g = H.to_mesh()
    return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts), process=True)


# ---------------------------------------------------------------- the arm's segments
def link_points(link, mats=None, step=0.006):
    """Structure points of one link at the zero pose, in mm, relative to the link's ORIGIN."""
    o = np.array(F.ORIGIN[link]) * 1e3
    P = []
    for p in F.build():
        if p[0] != link or (mats and p[1] not in mats):
            continue
        P += Gm.prim_points(p[:7], step=step)
    return np.array(P) * 1e3 - o if P else np.zeros((0, 3))


def cyl(a, b, r, sections=96):
    a, b = np.asarray(a, float), np.asarray(b, float)
    return trimesh.creation.cylinder(radius=r, segment=[a, b], sections=sections)


def _tm(M):
    g = M.to_mesh()
    return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts))


def halves(mesh, ax, pos):
    """Split a shell at the plane coordinate[ax] = pos: (below, above)."""
    M = Manifold(_mm(mesh))
    out = []
    for sgn in (-1, 1):
        ext = [2000.0] * 3
        ctr = [0.0, 0.0, 0.0]
        ctr[ax] = pos + sgn * 1000.0
        out.append(_tm(M ^ Manifold(_mm(trimesh.creation.box(extents=ext).apply_translation(ctr)))))
    return out


GAP = 1.0            # mm, parting gap between a sleeve and its joint's puck (constant: the seam is coaxial)
RC = 0.30            # corner radius / half-depth (cortex plan corner)
# 2026-12-17 ID concepts (Cam: "make the joints look more natural / integrated"), all off by default:
#   soft  - drums revolved with a soft edge and a recessed face (no gunmetal rim ring); a gunmetal eye in the recess
#   flare - each sleeve grows toward its drum over the last ~35 mm, held to a range-safe width (LYMB_ID_FLARE_MAX x Rp)
#   round - wrist sleeve corners rounded into the drums' language (LYMB_ID_WRIST_RC)
#   base  - the desk base is one turned form: the J1 drum coves into the foot, no stacked pucks
ID = set(x for x in os.environ.get('LYMB_ID', 'tube').split(',') if x)   # 2026-12-17: round tubes are the default (Cam: "simple and slimmer and circular"); sleek = the slim rounded-rect skin; none = v10.8
#   mono  - one object: drums in the links' own material and finish, flush soft faces (no rim, no eye), softer
#           (squircle) sections everywhere (LYMB_ID_RC), J3 a bare hairline; the orange J7 ring the only accent
if 'mono' in ID:
    ID |= {'soft', 'noeye', 'smooth', 'round', 'base'}
#   sleek - (Cam 2026-12-17 "make the bicep simpler, everything rounded and sleek like z1 or cobot"): each sleeve's
#           section curves wrapped in their tightest bump-free envelope (concave hull: the ends keep their width, so
#           range holds), PCHIP between, rounder sections (LYMB_ID_RC), soft drums, no J3 trim ring
if 'tube' in ID:    # 2026-12-17 (Cam: "test a fully rounded design - think UR cobot"): round tube links - every section a
    ID |= {'sleek'}  # circle just clearing the structure, the wrist round too
if 'sleek' in ID:
    ID |= {'soft', 'noeye', 'smooth', 'hull', 'slim'}   # the wrist keeps its block (the shop: it reads well; rounder, its corners bared the structure)
MONO_RC = float(os.environ.get('LYMB_ID_RC', 1.0 if 'tube' in ID else 0.55))
NEED_CORNERS = os.environ.get('LYMB_ID_CORNERS', '1') == '1'
DRUM_WD = float(os.environ.get('LYMB_ID_DRUM_WD', 0.9))   # tube: drum width / diameter, the same at every pitch joint
HIDE_IN = float(os.environ.get('LYMB_ID_HIDE_IN', 6.0))   # the neck starts this far inside the drum rim (mm)
TUBE_M = float(os.environ.get('LYMB_ID_TUBE_M', 1.5))   # tube circles: standoff to the structure (0.9 mm wall inside it)
EDGE = float(os.environ.get('LYMB_ID_EDGE', 3.0))   # 2026-12-17 (Cam: 1-3): one edge roundover on every tube drum, collar and foot
ROOTS = os.environ.get('LYMB_ID_ROOTS', '1') == '1'   # convex width-only bosses where each link meets its drum
CRADLE = os.environ.get('LYMB_ID_CRADLE', '1') == '1'   # side cheeks cup the shoulder drum on the J1 collar
FINISH = os.environ.get('LYMB_ID_FINISH', '1') == '1'   # 2026-12-18 (Cam: round-2 1-3): one base line, a crisp J3 groove, dished caps + ring, a finished fork
TUBE_CIRCLE = os.environ.get('LYMB_ID_CIRCLE', '1') == '1'
# v11 jam (2026-12-19, Cam: "make the lymb smoother and more biomimetic, like the t2 arms, without losing payload ... new
# version to jam on"): LYMB_ID=tube,bio. Each visible sleeve section = max(the structure's own need, one drawn taper):
# shoulder -> waist -> elbow -> forearm swell -> wrist -> tool, set in fractions of each joint's drum radius so it carries
# to every size and link split. Oval sections (lateral a / fold-plane b); slimmer drum faces. Off by default: v10 unchanged.
BIO = 'bio' in ID
BIO_FLOW = BIO and 'flow' in ID   # v11 (Cam: the wrist "link neatly joining to the joint" across the whole arm): each link grows
# out of the drum it owns at the drum's full depth (tangent, flush with its faces, from the drum's centre) and tucks in at
# the next drum's seam; every sleeve then wrapped in its concave envelope - convex, no waists, no ripples (like the wrist)
BIO_OWN = float(os.environ.get('LYMB_BIO_OWN', 1.0))   # the owned drum's end depth / its radius
BIO_OWN2 = float(os.environ.get('LYMB_BIO_OWN2', 0.9))   # the same at the shoulder (J2, owned by the upper in flow): 1.0 cost J2 20 deg down, 0.9 -> -160
BIO_ELB = BIO_FLOW and 'elbow' in ID   # flow + elbow: the upper owns J4 too - it grows into the elbow, the forearm tucks in
BIO_TUCK = float(os.environ.get('LYMB_BIO_TUCK', 0.0))   # how far (mm) a tuck end runs on past its seam into the drum:
# all the way (saddle horns) cost J4 / J6 45 deg of fold - the horns meet the owning link's full-depth corners
if BIO and not BIO_FLOW:
    ID.discard('hull')   # the bone's waist is the point; the hull would fill it
if BIO and 'LYMB_ID_CIRCLE' not in os.environ:
    TUBE_CIRCLE = False
if BIO and 'LYMB_ID_DRUM_WD' not in os.environ:
    DRUM_WD = float(os.environ.get('LYMB_BIO_DRUM_WD', 0.82))
BIO_HIDE = BIO and 'hide' in ID   # v11 jam (Cam: "both"): the drums in the links' colour, only a thin dark band round each barrel
BIO_BAND = float(os.environ.get('LYMB_BIO_BAND', 5.0))   # that band's half-width (mm)
BIO_KA = float(os.environ.get('LYMB_BIO_KA', 1.0))   # lateral (along the joint axes): costs no range
BIO_KB = float(os.environ.get('LYMB_BIO_KB', 1.0))   # fold plane: what the folds sweep   # 2026-12-17 (Cam: "b is best"): round links, small stepped drums; CIRCLE=0 = round-ended ovals (more range)   # tube: 1 = true circles (UR); 0 = ovals (fully rounded, each section keeps its own width / depth)


def rr_ring(c, v, w, a, b, rc, k=None):
    """Rounded rectangle, half sizes a (along v) and b (along w), corner radius rc."""
    rc = max(0.5, min(rc, a - 0.1, b - 0.1))
    k = k or (24 if 'tube' in ID else 10)
    pts = []
    for cx, cy, a0 in ((a - rc, b - rc, 0.0), (-(a - rc), b - rc, 90.0), (-(a - rc), -(b - rc), 180.0), ((a - rc), -(b - rc), 270.0)):
        for t in np.linspace(0, 90, k):
            r = math.radians(a0 + t)
            pts.append((cx + rc * math.cos(r), cy + rc * math.sin(r)))
    P = np.array(pts)
    return c[None, :] + P[:, :1] * v[None, :] + P[:, 1:] * w[None, :]


def sleeve(stations, u=(1, 0, 0), v=(0, 1, 0), w=(0, 0, 1), sub=6, rc_k=RC, origin=(0.0, 0.0, 0.0), soften=True):
    """A lofted (not hulled) sleeve: rounded-rectangle stations (s, a, b, cw) - a along v, b along w -
    smoothstep-interpolated, stitched ring to ring, capped flat. Watertight."""
    u, v, w = (np.asarray(x, float) for x in (u, v, w))
    org = np.asarray(origin, float)
    if ('mono' in ID or 'sleek' in ID) and MONO_RC > rc_k and soften:
        # a rounder corner cuts in 0.41 x its radius on the diagonal: grow the section by 0.3 x the extra radius
        # (both a and b, so the diagonal grows 0.42 x) and the structure the old corner covered stays covered
        g = float(os.environ.get('LYMB_ID_GROW', 0.0)) * (MONO_RC - rc_k)
        stations = [(x, a + g * min(a, b), b + g * min(a, b), cw) for x, a, b, cw in stations]
        rc_k = MONO_RC
    if 'hull' in ID and len(stations) > 2 and abs(u[0] - 1) < 1e-9:   # the arm's sleeves, not the turret (its skirt -> neck must stay a step)
        stations = hull(stations)
    st = sorted(stations)
    rings = []
    if 'smooth' in ID and len(st) > 2:   # ID 'smooth': one monotone spline through the stations (PCHIP) - smoothstep per
        # segment gave every station zero slope, which read as ripples across the big sleeves; PCHIP never overshoots
        from scipy.interpolate import PchipInterpolator
        A = np.array(st, dtype=float)
        A = A[np.concatenate([[True], np.diff(A[:, 0]) > 1e-6])]
        E_ = np.stack([A[:, 1], A[:, 3] + A[:, 2], A[:, 3] - A[:, 2]], axis=1)   # a, the outer edge, the inner edge: a
        f = PchipInterpolator(A[:, 0], E_, axis=0)                                  # monotone spline on each edge keeps it
        ss = np.concatenate([np.linspace(A[i, 0], A[i + 1, 0], 2 * sub, endpoint=False) for i in range(len(A) - 1)] + [A[-1:, 0]])
        for x, (a, top, bot) in zip(ss, f(ss)):                                     # outside the stations' need (b, cw apart
            b, cw = (top - bot) / 2, (top + bot) / 2                                # let the inner edge sag between them)
            rings.append(rr_ring(org + x * u + cw * w, v, w, a, b, rc_k * min(a, b)))
        st = []
    for (s0, a0, b0, c0), (s1, a1, b1, c1) in zip(st, st[1:]):
        for k in range(sub):
            t = k / sub
            e = t * t * (3 - 2 * t)
            a, b, cw = a0 + (a1 - a0) * e, b0 + (b1 - b0) * e, c0 + (c1 - c0) * e
            rings.append(rr_ring(org + (s0 + (s1 - s0) * t) * u + cw * w, v, w, a, b, rc_k * min(a, b)))
    if st:
        s1, a1, b1, c1 = st[-1]
        rings.append(rr_ring(org + s1 * u + c1 * w, v, w, a1, b1, rc_k * min(a1, b1)))
    n = len(rings[0])
    V = np.concatenate(rings + [rings[0].mean(0)[None, :], rings[-1].mean(0)[None, :]])
    F_ = []
    for r in range(len(rings) - 1):
        for k in range(n):
            a_, b_ = r * n + k, r * n + (k + 1) % n
            F_ += [(a_, b_, b_ + n), (a_, b_ + n, a_ + n)]
    c0, c1 = len(V) - 2, len(V) - 1
    last = (len(rings) - 1) * n
    for k in range(n):
        F_.append((c0, (k + 1) % n, k))
        F_.append((c1, last + k, last + (k + 1) % n))
    m = trimesh.Trimesh(V, np.array(F_), process=True)
    trimesh.repair.fix_normals(m)
    return m


def need(P, ax, s0, s1, nst, perp=(1, 2), seams=()):
    """Per-station half-extents (a: |perp0| max, b: perp1 half-span) of points P (mm), outside the seam
    cylinders (centre, axis index, radius) that the pucks own."""
    keep = np.ones(len(P), bool)
    for c, cax, r in seams:
        o_ = [i for i in range(3) if i != cax]
        keep &= np.hypot(P[:, o_[0]] - c[o_[0]], P[:, o_[1]] - c[o_[1]]) > r
    Q = P[keep]
    out = []
    h = (s1 - s0) / (nst - 1) * (1.0 if ('sleek' in ID or 'mono' in ID) else 0.6)   # sleek: every point in both neighbours' window,
    # so any spline that stays between two stations' values covers it (0.6 relied on smoothstep lingering near each station)
    for s in np.linspace(s0, s1, nst):
        m = np.abs(Q[:, ax] - s) < h
        if m.sum() < 3:
            out.append((s, 0.0, 0.0, 0.0))
            continue
        ya, zb = np.abs(Q[m, perp[0]]), np.abs(Q[m, perp[1]] - F.Z_SH * 1e3 * (perp[1] == 2))
        a, b = ya.max() + MARGIN, zb.max() + MARGIN
        if 'tube' in ID and TUBE_CIRCLE:
            a = b = float(np.hypot(ya, zb).max()) + TUBE_M
        elif ('sleek' in ID or 'mono' in ID) and NEED_CORNERS:   # corner-aware: grow (both ways) only where the rounder
            for k_ in range(64):                                 # corner would bare a point - not the whole sleeve.
                r = MONO_RC * min(a, b)                          # a (lateral, along the joint axes) first: the folds
                dy, dz = np.maximum(ya - (a - r), 0), np.maximum(zb - (b - r), 0)   # sweep in the b plane, so a costs
                if (np.hypot(dy, dz) <= r - MARGIN * 0.5).all():                     # no range; b only past 8 mm
                    break
                if k_ < 32:
                    a += 0.25
                else:
                    a, b = a + 0.25, b + 0.25
        out.append((s, a, b, 0.0))
    return out


def roots(st, ends):
    """ROOTS (Cam: "2 convex"): where a link meets its drum its width (a, along the joint axis - no range cost) swells
    in a convex boss: + B (1 - (d / L)^2)^1.5 over L from the seam, B held inside the drum's own face width.
    ends: (s at the seam, +1 if the link lies at larger s, the drum's half width, the drum radius)."""
    A = np.array(sorted(st), float)
    xs = list(A[:, 0])
    for s0, sg, hy, R in ends:
        L = 0.55 * R
        xs += list(s0 + sg * np.linspace(0.0, L, 12))
    xs = np.unique(np.clip(xs, A[0, 0], A[-1, 0]))
    cols = [np.interp(xs, A[:, 0], A[:, k]) for k in (1, 2, 3)]
    a = cols[0].copy()
    for s0, sg, hy, R in ends:
        L = 0.55 * R
        a_s = np.interp(s0, A[:, 0], A[:, 1])
        B = max(0.0, min(float(os.environ.get('LYMB_ID_ROOT_K', 0.22)) * a_s, hy - a_s - 3.0))
        d = np.clip(sg * (xs - s0), 0.0, None)
        a = np.maximum(a, cols[0] + B * np.clip(1 - (d / L) ** 2, 0, None) ** 1.5)
    return [(float(x), float(aa), float(b), float(c)) for x, aa, b, c in zip(xs, a, cols[1], cols[2])]


def taper(req, a0, b0, a1, b1):
    """Stations on a straight taper a0,b0 -> a1,b1, each raised only as far as the structure needs."""
    s0, s1 = req[0][0], req[-1][0]
    return [(s, max(a0 + (a1 - a0) * (s - s0) / (s1 - s0), a), max(b0 + (b1 - b0) * (s - s0) / (s1 - s0), b), 0.0)
            for s, a, b, _ in req]


def seam_cut(m, c, ax, r, L=600.0):
    a = np.zeros(3)
    a[ax] = L / 2
    return _tm(Manifold(_mm(m)) - Manifold(_mm(cyl(np.asarray(c) - a, np.asarray(c) + a, r, 128))))


def perforate(m, x0, x1, zc, d=1.3, pitch=2.3, depth=2.5, skip=(), field=False, front=None, count_only=False, holes_only=False):
    """The dot-grid (Rose: 1.1-1.4 mm holes on a 2.2-2.4 mm hex, only where air must pass): holes on the
    flat faces of a rounded-rectangle sleeve between x0 and x1 (mm), kept off the corner rounds.
    field=True (v10.5, rose): each face's grid sits in a rounded-rectangle field (corner 0.3 x its half
    height), edges parallel to the sleeve's; on the +-z (side) faces the field stops short of the `front`
    face (15 deg of the corner round + 3 mm) so the 3/4 silhouette edge stays solid.
    The sleeve stands in for a 2 mm wall, so the holes are drawn 2.5 mm deep into a dark cavity."""
    V = m.vertices
    sel = V[(V[:, 0] > x0) & (V[:, 0] < x1)]
    a, b = np.abs(sel[:, 1]).max(), np.abs(sel[:, 2] - zc).max()
    rc = RC * min(a, b)
    cyls, n = [], 0
    for face, half, other in ((1, a, b), (2, b, a)):     # +-y faces span z, +-z faces span y
        lim = other - rc - 1.5
        for sg in (-1, 1):
            if (face, sg) in skip:      # a face left clean, e.g. (1, -1) = the -y face
                continue
            u0, u1 = -lim, lim
            if field and face == 2 and front is not None:     # side faces: pull back from the front edge
                pull = rc * math.sin(math.radians(15)) + 3.0
                if front[1] < 0:
                    u0 += pull
                else:
                    u1 -= pull
            fx0, fx1 = x0 + 2, x1 - 2
            hu, hx = (u1 - u0) / 2, (fx1 - fx0) / 2
            uc, xc = (u0 + u1) / 2, (fx0 + fx1) / 2
            rf = RC * min(hu, hx)
            rows = np.arange(u0, u1 + 1e-6, pitch * math.sqrt(3) / 2)
            for i, u in enumerate(rows):
                off = (pitch / 2) * (i % 2)
                for x in np.arange(fx0 + off, fx1 + 1e-6, pitch):
                    if field:   # inside the rounded-rectangle field, a full hole radius in from its edge
                        dx, du = abs(x - xc) - (hx - rf), abs(u - uc) - (hu - rf)
                        if dx > 0 and du > 0 and math.hypot(dx, du) > rf - d / 2:
                            continue
                        if abs(x - xc) > hx - d / 2 or abs(u - uc) > hu - d / 2:
                            continue
                    n += 1
                    if count_only:
                        continue
                    c = np.array([x, 0.0, zc])
                    if face == 1:
                        c[1], c[2] = sg * half, zc + u
                        a0, a1 = c - [0, sg * depth, 0], c + [0, sg * 1.0, 0]
                    else:
                        c[2], c[1] = zc + sg * half, u
                        a0, a1 = c - [0, 0, sg * depth], c + [0, 0, sg * 1.0]
                    cyls.append(Manifold.cylinder(float(np.linalg.norm(a1 - a0)), d / 2, d / 2, 8)
                                .transform(_frame_to(a0, a1)))
    if count_only:
        return n * math.pi * (d / 2) ** 2
    holes = Manifold.batch_boolean(cyls, __import__('manifold3d').OpType.Add)
    if holes_only:      # skin_print: the hole solids themselves (they stand 1 mm proud of the face - clean cuts)
        return holes, n
    return _tm(Manifold(_mm(m)) - holes), n


def _frame_to(a0, a1):
    """4x3 affine taking the +z unit cylinder at the origin to the segment a0 -> a1."""
    z = (a1 - a0) / np.linalg.norm(a1 - a0)
    x = np.cross(z, [1.0, 0, 0]) if abs(z[0]) < 0.9 else np.cross(z, [0, 1.0, 0])
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    return np.column_stack([x, y, z, a0]).astype(np.float32)


J3_OPEN = {}
LOFTS = {}       # v10.7 print export: each sleeve's stations + seams, so skin_print.py can build true shells


def flare(st, ends, L=35.0):
    """ID 'flare': raise each station's lateral half-span b (the side the drum's disc shows) toward the drum's
    range-safe width over the last L mm before each seam, the centre offset cw easing to the joint axis.
    ends: (s_seam, b_target, sign) - sign +1 when the joint lies at lower s. Stations are added near each seam."""
    s0 = [r[0] for r in st]
    extra = []
    for ss, _, sg in ends:
        extra += [ss + sg * d for d in (-3.0, 0.0, 6.0, 14.0, 24.0, L)]
    ss_all = sorted(set([x for x in s0] + [x for x in extra if s0[0] <= x <= s0[-1]]))
    A = np.array(st, dtype=float)
    out = []
    for x in ss_all:
        a, b, cw = (float(np.interp(x, A[:, 0], A[:, k])) for k in (1, 2, 3))
        for ss, bt, sg in ends:
            d = (x - ss) * sg
            if d < L and bt > b:
                t = 1.0 - max(d, 0.0) / L
                t = t * t * (3 - 2 * t)
                b, cw = b + (bt - b) * t, cw * (1 - t)
        out.append((x, a, b, cw))
    return out


def _hull_top(x, y):
    """The tightest single-peak envelope over y(x): rising running max up to the peak, falling after. Fills every
    dip (the ripples) but keeps a deliberate taper toward a joint exactly as it was - a concave hull bridged the
    elbow's lateral step-in and cost J4 ~20 deg."""
    y = np.asarray(y, float)
    k = int(np.argmax(y))
    out = y.copy()
    out[:k + 1] = np.maximum.accumulate(y[:k + 1])
    out[k:] = np.maximum.accumulate(y[k:][::-1])[::-1]
    return out


def hull(st):
    """ID 'hull': a(s), the outer edge cw + b and the inner edge cw - b each wrapped in its concave envelope."""
    A = np.array(sorted(st), dtype=float)
    nz = (A[:, 1] > 0) & (A[:, 2] > 0)       # a station with no structure in its window (inside a drum) is (s, 0, 0, 0):
    if nz.any() and not nz.all():             # give it its nearest real neighbour's section, so the spline doesn't dive to it
        idx = np.flatnonzero(nz)
        for i in np.flatnonzero(~nz):
            A[i, 1:] = A[idx[np.argmin(np.abs(idx - i))], 1:]
    s = A[:, 0]
    a = _hull_top(s, A[:, 1])
    top = _hull_top(s, A[:, 3] + A[:, 2])
    bot = -_hull_top(s, -(A[:, 3] - A[:, 2]))
    return [(float(s[i]), float(a[i]), float((top[i] - bot[i]) / 2), float((top[i] + bot[i]) / 2)) for i in range(len(s))]


def fair(st, deg=3):
    """ID 'fair': the sleeve's section curves a(s), b(s), cw(s) replaced by one smooth cubic each, lifted just
    enough to stay outside every station's own need - no ripples where the structure pokes a station up."""
    A = np.array(st, dtype=float)
    s = A[:, 0]
    x = (s - s.mean()) / max(np.ptp(s), 1e-9)
    xs = np.linspace(x.min(), x.max(), 4 * len(x))
    cols = []
    for k in (1, 2, 3):
        c = np.polyfit(x, A[:, k], min(deg, len(x) - 1))
        f = np.polyval(c, x)
        cols.append(np.polyval(c, x) + max(0.0, float((A[:, k] - f).max())) if k != 3 else f)
    # cw (centre offset) is not lifted: lifting b already covers the off-centre need; keep b - |dcw| >= need side
    b_need_lo = A[:, 2] - A[:, 3]; b_need_hi = A[:, 2] + A[:, 3]
    lo_short = max(0.0, float((b_need_lo - (cols[1] - cols[2])).max())); hi_short = max(0.0, float((b_need_hi - (cols[1] + cols[2])).max()))
    b = cols[1] + max(lo_short, hi_short)
    return [(float(s[i]), float(cols[0][i]), float(b[i]), float(cols[2][i])) for i in range(len(s))]


def soft_drum(c, hy, R, eye=True):
    """ID 'soft': a drum turned in one piece - barrel, a soft edge (6 % of R), and a face recessed 1.2 mm
    inside a 2 mm land. Returns (drum, eye discs)."""
    re_, d, land = (max(3.0, 0.12 * R), 0.4, 0.8) if 'mono' in ID else (EDGE if 'tube' in ID else max(2.0, 0.06 * R), 1.2, 2.0)
    fin = FINISH and 'tube' in ID
    if fin:   # 2026-12-18 (Cam: round-2 2): a wider land carrying a hairline ring (0.8 wide, 0.6 deep, 2 mm inside the edge
        land = 4.0   # round - later a status light), the face inside it dished 1 mm deeper at the centre
    Ri = R - re_ - land
    arc = lambda cy, sgn: [(R - re_ + re_ * math.cos(math.radians(t)), cy + sgn * re_ * math.sin(math.radians(t)))
                           for t in (np.linspace(90, 0, 8) if sgn < 0 else np.linspace(0, 90, 8))]
    prof = ([(0.0, -hy + d), (Ri - 0.6, -hy + d), (Ri, -hy)] + arc(-hy + re_, -1)
            + arc(hy - re_, 1) + [(Ri, hy), (Ri - 0.6, hy - d), (0.0, hy - d)])
    if fin:
        rg, gw, gd, dd = R - re_ - 2.0, 0.4, 0.6, float(os.environ.get('LYMB_ID_DISH', 1.0))
        dish = [(r_, d + dd * 0.5 * (1 + math.cos(math.pi * r_ / (Ri - 0.6)))) for r_ in np.linspace(0.0, Ri - 0.6, 14)]
        groove = [(rg - gw, 0.0), (rg - gw, gd), (rg + gw, gd), (rg + gw, 0.0)]
        lo_ = [(r_, -hy + z_) for r_, z_ in dish] + [(Ri, -hy)] + [(r_, -hy + z_) for r_, z_ in groove]
        hi_ = [(r_, hy - z_) for r_, z_ in groove[::-1]] + [(Ri, hy)] + [(r_, hy - z_) for r_, z_ in dish[::-1]]
        prof = lo_ + arc(-hy + re_, -1) + arc(hy - re_, 1) + hi_
    T = np.eye(4); T[:3, :3] = [[1, 0, 0], [0, 0, 1], [0, -1, 0]]; T[:3, 3] = c    # revolve axis z -> y
    drum = trimesh.creation.revolve(np.array(prof), sections=128).apply_transform(T)
    eyes = []
    if eye:
        for sg in (-1, 1):
            y0, y1 = sg * (hy - d - 0.01), sg * (hy - d + 0.5)
            eyes.append(cyl(c + [0, min(y0, y1), 0], c + [0, max(y0, y1), 0], float(os.environ.get('LYMB_ID_EYE', 0.30)) * R, 96))
    return drum, eyes


def skin_parts():
    """v10.2 (Rose's language): limbs are graphite pucks + slim tapered sleeves, no pods.

    Each sleeve is a loft of rounded-rectangle stations (corner 0.30 x the half-depth) on a straight
    taper, raised station by station only where the structure needs it. At every pitch joint both
    sleeves are cut back by ONE cylinder coaxial with the joint, r = puck + 1 mm: the 1 mm parting gap
    is invariant under the rotation, so no sliver or pinch can appear anywhere in the range. The puck is
    as wide as the sleeves (flush) with a flush gunmetal hub cap. The upper arm is one loft split by a
    1.5 mm gap at J3 with a gunmetal ring in it (over J3's bolt circle). The cable is inside the sleeves.
    """
    if getattr(F, 'V11', False):   # 2026-12-19: the v11 lymb (T2 cup joints) has its own shell
        import skin_v11
        return skin_v11.skin_parts()
    o = lambda l: np.array(F.ORIGIN[l]) * 1e3
    Pw = lambda l: link_points(l) + o(l)
    zs = F.Z_SH * 1e3
    S = F.stations()
    X3, U, Wm, xt = F.X3_OUT * 1e3, F.UPPER * 1e3, F.W * 1e3, S['xt'] * 1e3
    zo = (F.T_FOOT + F.J1M['L']) * 1e3
    loc = lambda m, l: m.apply_translation(-o(l))
    cab = np.array(F.cable_points(F.fk({}))) * 1e3
    cab = np.concatenate([cab + [0, 0, d] for d in (-F.R_CABLE * 1e3, F.R_CABLE * 1e3)])
    for xj in (0.0, F.UPPER * 1e3, F.W * 1e3):     # the joint crossings live under the pucks
        cab = cab[np.hypot(cab[:, 0] - xj, cab[:, 2] - zs) > 85.0]
    Rp = {'J2': F.R_LOBE_SH * 1e3 + 2.5, 'J4': F.R_LOBE_EL * 1e3 + 1.0, 'J6': F.R_LOBE6W * 1e3 + 2.5}   # v10.4 taper: J2 137, J4 126, J6 96 OD
    for j_ in Rp:   # 2026-12-16: a size may grow a joint's drum (LYMB_RP_J4=40 ...): a drum narrower than the sleeves
        Rp[j_] = max(Rp[j_], float(os.environ.get('LYMB_RP_' + j_, 0.0)))   # that meet it folds only a few tens of degrees
    if 'sleek' in ID and 'LYMB_RP_J2' not in os.environ:   # the slim upper sleeve carries its section back to J2: a 3.5 mm
        Rp['J2'] += 3.5                                      # bigger J2 drum keeps the forward swing (+15)
    if 'tube' in ID:   # the round wrist sweeps wider: bigger J4 / J6 drums keep the folds (LYMB_ID_DJ4 / _DJ6 mm)
        Rp['J4'] += float(os.environ.get('LYMB_ID_DJ4', 0.0 if TUBE_CIRCLE else 2.0))
        Rp['J6'] += float(os.environ.get('LYMB_ID_DJ6', 0.0 if TUBE_CIRCLE else 4.0))
    BEZEL = {'J2': 3.0, 'J4': 2.0, 'J6': 1.5}
    J = {'J2': np.array([0.0, 0, zs]), 'J4': np.array([U, 0, zs]), 'J6': np.array([Wm, 0, zs])}
    seam = lambda j: (J[j], 1, Rp[j] + GAP)
    out = []
    NJ6_ = getattr(F, 'NO_J6', False)
    def bio_d(x):
        """v11 bio: the drawn fold-plane half-depth at x (mm along the arm) - a bone: each link swells into its drums
        (end section ~0.95 x the drum) and narrows mid-shaft; the upper full over the deltoid, the forearm just past
        the elbow. The lateral half-width is this x DRUM_WD / BIO_END, so it meets each drum's face."""
        R2, R4 = Rp['J2'], Rp['J4']
        g = lambda k, d: float(os.environ.get('LYMB_BIO_' + k, d))
        E = g('END', 0.95)
        c = [(R2 + GAP, E * R2), (0.30 * U, g('DELT', 0.92) * R2), (U - R4 - GAP - 35.0, g('WAIST', 0.80) * R4),
             (U - R4 - GAP, (BIO_OWN if BIO_ELB else g('EL_IN', 0.88)) * R4),
             (U + R4 + GAP, (g('EL_IN', 0.88) if BIO_ELB else (BIO_OWN if BIO_FLOW else E)) * R4), (U + R4 + GAP + 25.0, g('SWELL', 0.95) * R4)]
        if BIO_FLOW:
            c += [(U, BIO_OWN * R4), (0.0, BIO_OWN2 * R2)]
            c = [(x_, (BIO_OWN2 * R2 if x_ == R2 + GAP else y_)) for x_, y_ in c]
        if NJ6_:
            c += [(xt, float(os.environ.get('LYMB_ID_TOOL_R', 33.0)))]
        else:
            R6 = Rp['J6']
            c += [(Wm - R6 - GAP, g('WR', 0.9) * R6), (Wm + R6 + GAP, (BIO_OWN if BIO_FLOW else E) * R6), (xt, g('TIP', 0.8) * R6)]
            if BIO_FLOW:
                c += [(Wm, BIO_OWN * R6)]
        from scipy.interpolate import PchipInterpolator
        xs_, ys_ = zip(*sorted(c))
        return float(PchipInterpolator(xs_, ys_)(min(max(x, xs_[0]), xs_[-1])))
    def bio_st(P_, lo, hi, seams_, cw_in=False, step=6.0, xhi=None):
        """Stations seam to seam (lo..hi): max(the structure's need, the drawn bone); need is the floor."""
        n_ = max(4, int((hi - lo) / step) + 1)
        raw = np.array([r for r in need(P_, 0, lo, hi, n_, seams=seams_)], float)
        from scipy.ndimage import maximum_filter1d, uniform_filter1d
        for k_ in (1, 2):   # the need floor smoothed (a raw station-to-station floor rippled the loft): +-2 stations max, then eased
            raw[:, k_] = np.maximum(raw[:, k_], uniform_filter1d(maximum_filter1d(raw[:, k_], 5, mode='nearest'), 3, mode='nearest'))
        out_ = []
        for s_, a_, b_, _ in raw:
            d_ = bio_d(s_ if xhi is None else min(s_, xhi))   # flow: the tuck end holds its seam section into the drum
            aa = max(a_, BIO_KA * d_ * DRUM_WD / (BIO_OWN if BIO_FLOW else float(os.environ.get('LYMB_BIO_END', 0.95))))
            bb = max(b_, BIO_KB * d_)
            # the upper's inner face stays on its structure over the shoulder only (the J2 sweep past the turret), easing out by J3
            tw_ = min(1.0, max(0.0, (X3 - s_) / 40.0)) if cw_in else 0.0
            cw_ = tw_ * max(0.0, (bb - (b_ + 2.0)) / 2)
            out_.append((s_, aa, bb - cw_, cw_))
        return out_
    xr = lambda P, a, b: P[(P[:, 0] >= a) & (P[:, 0] <= b)]
    # ---- upper arm: widest at the deltoid (over J2 / J3), ~0.7 at the elbow
    P = xr(np.concatenate([Pw('upper'), Pw('upperd'), cab]), -80, U + 80)
    # v10.5 (rose's biceps): section 1.15 wide (lateral = arm z) : 1 deep (fore-aft = arm y), corner 0.3;
    # fullest 27 % down from J2, straight to 0.75 at the J3 seam, holding 0.72 to the elbow ring
    req = need(P, 0, 0.0, U, 13, seams=[seam('J2'), seam('J4')])
    def prof(s):
        s1 = 0.27 * U
        if s <= s1:
            return 1.0
        if s <= X3:
            return 1.0 + (0.75 - 1.0) * (s - s1) / (X3 - s1)
        return 0.75 + (0.72 - 0.75) * (s - X3) / (U - X3)
    RATIO = float(os.environ.get('LYMB_BICEPS_RATIO', 1.3))     # v10.6 (Cam): lateral : fore-aft
    a_full = max(max(r[1] / prof(r[0]) for r in req if r[1] > 0), max(r[2] / prof(r[0]) for r in req if r[2] > 0) / RATIO)
    # The inner (torso-side, arm -z) face is what sweeps the turret shell as J2 swings, so it is held to the
    # structure's own need at each station (+ 2 mm), never to the section's: the fullness goes outboard.
    B_IN_MIN = float(os.environ.get('LYMB_BIN', 0.0))
    st = []
    for s, a, b, _ in req:
        aa, bb = max(a_full * prof(s), a), max(RATIO * a_full * prof(s), b)
        b_in = max(b + 2.0, B_IN_MIN)
        if s > X3:   # v10.6 (range wins): below J3 the side profile (fore-aft, a) keeps rose's 0.75 -> 0.72; the lateral width
            # steps in to the structure's own (the elbow folds to ~+-110) - v10.6b: over ~38 mm, a taper not a ledge,
            # and the section at the J3 hairline itself unchanged (sections match across J3)
            tt = min(1.0, (s - X3) / 38.0)
            bb_r = max(b, float(os.environ.get('LYMB_ELBOW_K', 0.8)) * aa)   # lymb-mini: its fore-aft depth is the twin shoulder's, so it sets 0.6
            bb, b_in = (1 - tt) * bb + tt * bb_r, (1 - tt) * b_in + tt * bb_r
        cw = max(0.0, (bb - b_in) / 2)            # fuller to the outside, held to the structure on the inside
        st.append((s, aa, bb - cw, cw))
    FMAX = float(os.environ.get('LYMB_ID_FLARE_MAX', 0.55))
    if 'slim' in ID:   # 2026-12-17 (Cam: "make the bicep smaller and match the simplicity of the ulna"): the forearm's rule -
        # a straight taper from the shoulder's section to the elbow's, raised only where the structure needs it, centred
        # each station as wide as the widest structure still ahead of it (toward the elbow): the section only ever
        # narrows shoulder -> elbow, like the forearm. Mini: one section over J3 back to J2; lymb: the shoulder's.
        R = np.array([(r[0], r[1], r[2]) for r in req], float)
        live = (R[:, 1] > 0) & (R[:, 2] > 0)
        for k in (1, 2):
            R[live, k] = np.maximum.accumulate(R[live, k][::-1])[::-1]
        st = [(float(x), float(a), float(b), 0.0) for x, a, b in R[live]]
    if 'fair' in ID:
        st = fair(st)
    if 'flare' in ID:
        st = flare(st, [(Rp['J2'] + GAP, FMAX * Rp['J2'], 1), (U - Rp['J4'] - GAP, FMAX * Rp['J4'], -1)])
    hyd = lambda j: DRUM_WD * Rp[j]   # the tube drums' face half width (the sleeves never set it wider)
    if BIO:
        st = (bio_st(P, 0.0, U, [seam('J2'), seam('J4')], cw_in=True) if BIO_ELB else
              bio_st(P, 0.0, U - Rp['J4'] - GAP + 2.0 + BIO_TUCK, [seam('J2'), seam('J4')], cw_in=True, xhi=U - Rp['J4'] - GAP) if BIO_FLOW else
              bio_st(P, Rp['J2'] + GAP - 2.0, U - Rp['J4'] - GAP + 2.0, [seam('J2'), seam('J4')], cw_in=True))
    if ROOTS and 'tube' in ID and not BIO:
        st = roots(st, [(U - Rp['J4'] - GAP, -1, hyd('J4'), Rp['J4'])])   # J2: the cup holds the drum there
    if FINISH and 'tube' in ID and os.environ.get('LYMB_ID_J2SADDLE', '1') == '1':
        # 2026-12-18 (Cam: "an inelegance below the shoulder"): the loft began flat just outside J2's seam circle, so seen
        # side-on its end was a straight cut whose corners overhung the drum with a wedge gap. Carry the first section
        # back into the drum until its corners are inside the seam circle: seam_cut then leaves a true saddle, coaxial
        # with J2, a constant GAP all the way round the drum at every J2 angle.
        s0, a0, b0, c0 = st[0]
        ext = max(a0, b0 + abs(c0))
        x_in = math.sqrt(max((Rp['J2'] + GAP) ** 2 - ext ** 2, 0.0)) - 4.0
        if x_in < s0 - 1.0:
            st = [(float(x), a0, b0, c0) for x in np.linspace(x_in, s0, 6)[:-1]] + list(st)
            LOFTS['_j2ext'] = s0   # skin_parts carves this end round the cup's sweep (the cup is built after)
    ua = sleeve(st, origin=(0, 0, zs))
    LOFTS['upper'] = dict(st=st, kw=dict(origin=(0, 0, zs)), seams=[seam('J2'), seam('J4')], split=X3, front=None)
    for j in ('J2', 'J4'):
        ua = seam_cut(ua, *seam(j))
    lo = halves(ua, 0, X3 - 0.75)[0]
    hi = halves(ua, 0, X3 + 0.75)[1]
    if FINISH and 'tube' in ID:   # 2026-12-18 (Cam: round-2 1): the J3 parting line reads as one crisp groove, 3 mm wide and
        # 0.7 mm deep with the 1.5 mm gap at its centre (was a bare hairline that read as an assembly gap)
        V_ = ua.vertices[np.abs(ua.vertices[:, 0] - X3) < 2.0]
        cy_, cz_ = V_[:, 1].mean(), V_[:, 2].mean()
        rr_ = np.hypot(V_[:, 1] - cy_, V_[:, 2] - cz_).max()
        # 2026-12-18 (DFM fix 1): a 0.7 mm groove left 0.05 mm over the structure - now each sleeve end is chamfered 0.5 x 45,
        # so the line reads as one V over the 1.5 mm gap with nothing cut behind it
        ap = rr_ - 1.25
        vp = [(ap, X3), (rr_ + 4.0, X3 - 5.25), (rr_ + 4.0, X3 + 5.25), (ap, X3)]
        T_ = np.eye(4); T_[:3, :3] = [[0, 0, 1], [0, 1, 0], [-1, 0, 0]]; T_[:3, 3] = [0, cy_, cz_]
        gv_ = trimesh.creation.revolve(np.array(vp), sections=160).apply_transform(T_)
        if gv_.volume < 0:
            gv_.invert()
        gv = Manifold(_mm(gv_)) - Manifold(_mm(cyl([X3 - 6, cy_, cz_], [X3 + 6, cy_, cz_], max(ap - 0.5, 1.0), 160)))
        lo, hi = _tm(Manifold(_mm(lo)) - gv), _tm(Manifold(_mm(hi)) - gv)
    x3a, x3b = (F.X3_CP + F.T_PL) * 1e3 + 4.0, X3 - 4.0
    # v10.5: J3's dot-grid on every face but the front - inner, outer, back - at the denser 1.4 / 2.2 hex (37 % open):
    # ~0.95 of the old four-face 29 % grid's open area, so J3 stays at ~20 % derate (thermal_v10 J3_GRID 0.95).
    # Front = body +x: arm -y on the left arm, +y on the right (ROSE_ARM_SIDE).
    front = (1, -1) if os.environ.get('ROSE_ARM_SIDE', 'l') == 'l' else (1, 1)
    J3_OPEN['ref'] = perforate(lo, x3a, x3b, zs, count_only=True)          # v10.3: 4 faces, 1.3 / 2.3, no field
    J3_OPEN['v105'] = perforate(lo, x3a, x3b, zs, d=1.4, pitch=2.2, skip=(front,), field=True, front=front, count_only=True)
    if not V108:   # v10.8 (Cam): no perforations - J3 cools through a 6061 band under the sleeve (thermal_v10)
        lo, nh3 = perforate(lo, x3a, x3b, zs, d=1.4, pitch=2.2, skip=(front,), field=True, front=front)
    out += [('upper', 'upper', loc(lo, 'upper'), 'skin'), ('upperd', 'upperd', loc(hi, 'upperd'), 'skin')]
    # v10.5: J3 is a 1.5 mm dark parting line with a 0.8 mm gunmetal hairline inset 0.6 mm (catches light only grazing)
    if 'mono' not in ID and 'sleek' not in ID:
        out.append(('ring-J3', 'upperd', loc(band(ua, 0, X3, width=0.8, grow=-0.6), 'upperd'), 'trim'))
    # ---- forearm: slimmer than the upper arm, tapering to the wrist
    NJ6 = getattr(F, 'NO_J6', False)   # 2026-12-18 lymb-mini-body: no wrist pitch - one forearm sleeve from J4 to the tool lip
    if NJ6:
        P = xr(np.concatenate([Pw('fore'), Pw('yoke'), Pw('wrist'), cab]), U - 80, xt + 3.2)
        req = need(P, 0, U, xt + 3.0, 6, seams=[seam('J4')])
    else:
        P = xr(np.concatenate([Pw('fore'), Pw('yoke'), cab]), U - 80, Wm + 60)
        req = need(P, 0, U, Wm, 5, seams=[seam('J4'), seam('J6')])
    a0, b0 = max(r[1] for r in req[:2]), max(r[2] for r in req[:2])
    FK = float(os.environ.get('LYMB_ID_FORE_K', 1.0))
    if FK > 0 and 'tube' in ID:   # 2026-12-17 (Cam: "make the middle link a bit larger so it looks more like a human arm"):
        # the forearm starts at FK x the upper arm's section at the elbow and tapers to the wrist, like a forearm
        ue = max(r[1] for r in LOFTS['upper']['st'][-3:])
        if TUBE_CIRCLE:
            a0 = b0 = max(a0, b0, FK * ue)
        else:   # ovals: match the width only; the fold-plane depth stays as thin as the structure allows
            a0 = max(a0, FK * ue)
    FE = float(os.environ.get('LYMB_ID_FORE_END', 0.9))   # wrist end / elbow end of the forearm taper
    if NJ6:   # it tapers to LYMB_ID_TOOL_R at the lip (rose's board: r 33), never inside its structure
        rt = float(os.environ.get('LYMB_ID_TOOL_R', 33.0))
        stf = taper(req, a0, b0, rt, rt)
    else:
        stf = taper(req, a0, b0, FE * a0, (FE if 'tube' in ID else 0.7) * b0)
    if NJ6 and 'tube' in ID and os.environ.get('LYMB_ID_HIDE', '1') == '1':
        e4 = U + Rp['J4'] - HIDE_IN
        seams_f = [seam('J4')]
        inner = lambda s0, s1: [(s, a, b, 0.0) for s, a, b, _ in need(P, 0, s0, s1, 3, seams=seams_f)]
        vis = [r for r in stf if r[0] > e4 + 2 * HIDE_IN]
        stf = sorted(inner(U, e4) + vis)
    elif 'tube' in ID and os.environ.get('LYMB_ID_HIDE', '1') == '1':
        # 2026-12-17 (Cam: iterate from B, small stepped drums): inside each drum the forearm is hidden, so there it only
        # needs to clear its own structure - that slack is what folds into the next link. Full section only where it shows.
        e4, e6 = U + Rp['J4'] - HIDE_IN, Wm - Rp['J6'] + HIDE_IN
        seams_f = [seam('J4'), seam('J6')]
        inner = lambda s0, s1: [(s, a, b, 0.0) for s, a, b, _ in need(P, 0, s0, s1, 3, seams=seams_f)]
        vis = [r for r in stf if e4 + 2 * HIDE_IN < r[0] < e6 - 2 * HIDE_IN]
        ends = [r for r in taper(need(P, 0, e4 + 2 * HIDE_IN, e6 - 2 * HIDE_IN, 2, seams=seams_f), a0, b0, FE * a0, FE * b0)]
        stf = sorted(inner(U, e4) + ends + vis + inner(e6, Wm))
    fj = ('J4',) if NJ6 else ('J4', 'J6')
    if BIO:   # seam to seam (J4 -> J6, or J4 -> the tool lip on the mini)
        stf = (bio_st(P, (U + Rp['J4'] + GAP - 2.0 if BIO_ELB else U), (xt + 3.0 if NJ6 else Wm - Rp['J6'] - GAP + 2.0 + BIO_TUCK), [seam(j) for j in fj], xhi=(None if NJ6 else Wm - Rp['J6'] - GAP)) if BIO_FLOW else
               bio_st(P, U + Rp['J4'] + GAP - 2.0, (xt + 3.0 if NJ6 else Wm - Rp['J6'] - GAP + 2.0), [seam(j) for j in fj]))
    if 'flare' in ID and not NJ6:
        stf = flare(stf, [(U + Rp['J4'] + GAP, FMAX * Rp['J4'], 1), (Wm - Rp['J6'] - GAP, FMAX * Rp['J6'], -1)])
    if ROOTS and 'tube' in ID and not BIO:
        stf = roots(stf, [(U + Rp['J4'] + GAP, 1, hyd('J4'), Rp['J4'])] + ([] if NJ6 else [(Wm - Rp['J6'] - GAP, -1, hyd('J6'), Rp['J6'])]))
    fa = sleeve(stf, origin=(0, 0, zs))
    LOFTS['fore'] = dict(st=stf, kw=dict(origin=(0, 0, zs)), seams=[seam(j) for j in fj])
    for j in fj:
        fa = seam_cut(fa, *seam(j))
    J5L = not NJ6 and not F.NO_J5   # 2026-12-18 (Cam: "Yes, model J5 RS03"): a live forearm roll - the forearm sleeve parts at
    if J5L:                          # J5's output face like the upper's at J3 (1.5 mm gap), the distal half ('fored') on the yoke
        X5 = S['x5'] * 1e3
        LOFTS['fore']['split'] = X5
        out += [('fore', 'fore', loc(halves(fa, 0, X5 - 0.75)[0], 'fore'), 'skin'),
                ('fored', 'yoke', loc(halves(fa, 0, X5 + 0.75)[1], 'yoke'), 'skin')]
        out.append(('ring-J5', 'yoke', loc(band(fa, 0, X5, width=0.8, grow=-0.6), 'yoke'), 'trim'))
    elif not NJ6:
        out.append(('fore', 'fore', loc(fa.copy(), 'fore'), 'skin'))
    # ---- wrist: J6 to the tool flange; the one neon ring at J7
    if NJ6:   # the forearm is the wrist: the lip and ring go on it
        wa = fa
        wv = fa.copy()
    else:
        P = xr(np.concatenate([Pw('wrist'), cab]), Wm - 60, xt + 3.2)
        req = need(P, 0, Wm, xt + 3.0, 4, seams=[seam('J6')])
        stw = taper(req, req[1][1], req[1][2], req[-1][1], req[-1][2])
        if BIO:
            stw = bio_st(P, Wm, xt + 3.0, [seam('J6')])
        if 'flare' in ID:
            stw = flare(stw, [(Wm + Rp['J6'] + GAP, FMAX * Rp['J6'], 1)])
        wrc = float(os.environ.get('LYMB_ID_WRIST_RC', 0.5)) if 'round' in ID else RC
        if ROOTS and 'tube' in ID and not BIO:
            stw = roots(stw, [(Wm + Rp['J6'] + GAP, 1, hyd('J6'), Rp['J6'])])
        wa = seam_cut(sleeve(stw, origin=(0, 0, zs), rc_k=wrc, soften='round' in ID or 'mono' in ID or 'tube' in ID), *seam('J6'))
        LOFTS['wrist'] = dict(st=taper(req, req[1][1], req[1][2], req[-1][1], req[-1][2]), kw=dict(origin=(0, 0, zs)), seams=[seam('J6')],
                              grid=((S['x_ep'] + F.T_PL) * 1e3 + 4.0, S['xt'] * 1e3 - 8.0))
        wv = wa.copy() if V108 else perforate(wa, (S['x_ep'] + F.T_PL) * 1e3 + 4.0, S['xt'] * 1e3 - 8.0, zs)[0]   # v10.8: sealed
    if FINISH and 'tube' in ID and F.NUB:
        # 2026-12-18 (Cam: round-3 1): a finished tool end - the wrist sleeve carries on past J7 as a turned lip round the
        # nub, ending 1.5 mm behind the nub's face in a 45 deg chamfer: the nub reads as a recessed face, not a bare puck.
        # The lip is the wrist's (it doesn't turn); it clears everything that turns with J7 by 0.8 mm.
        x0 = wa.vertices[:, 0].max() - 1.0
        x1 = xt + (F.T_PL + F.NUB_L) * 1e3 - float(os.environ.get('LYMB_ID_LIP_BACK', 1.5))
        Vw = wa.vertices[wa.vertices[:, 0] > x0 - 2.0]
        re = float(np.hypot(Vw[:, 1], Vw[:, 2] - zs).max())   # the end section's radius (its cap's centre vertex is in Vw too)
        Pt = Pw('tool')
        Pt = Pt[(Pt[:, 0] > x0 - 1.0) & (Pt[:, 0] < x1 + 1.0)]
        rb_ = float(np.hypot(Pt[:, 1], Pt[:, 2] - zs).max()) + float(os.environ.get('LYMB_ID_LIP_GAP', 1.2)) if len(Pt) else 0.0
        # 2026-12-18 (DFM fixes 3 + 5): 1.2 mm clear of everything that turns (was 0.8); and where the sleeve's end is
        # smaller than the chuk tool-changer's ring (r 32, gryp), the lip ramps out to meet it flush - no step at the tool
        rl = max(re, float(os.environ.get('LYMB_ID_LIP_R', 32.0)))
        ch = min(2.5, rl - rb_ - 1.2)
        if ch > 0.8 and x1 > x0 + ch + 1.0 + (rl - re) * 3.0:
            prof = [(rb_, x0), (re, x0)] + ([(rl, x0 + (rl - re) * 3.0)] if rl > re + 0.05 else []) + [(rl, x1 - ch), (rl - ch, x1), (rb_, x1), (rb_, x0)]   # closed
            T_ = np.eye(4); T_[:3, :3] = [[0, 0, 1], [0, 1, 0], [-1, 0, 0]]; T_[:3, 3] = [0, 0, zs]   # revolve axis z -> x
            lip = trimesh.creation.revolve(np.array(prof)[:, [0, 1]], sections=160).apply_transform(T_)
            if lip.volume < 0:
                lip.invert()
            wv = _tm(Manifold(_mm(wv)) + Manifold(_mm(lip)))
            LOFTS['_lip'] = dict(x0=x0, x1=x1, re=rl, rb=rb_, ch=ch)
    out.append(('fore', 'fore', loc(wv, 'fore'), 'skin') if NJ6 else ('wrist', 'wrist', loc(wv, 'wrist'), 'skin'))
    c = np.array([xt, 0, zs])
    out.append(('ring-J7', 'wrist', loc(band(wa, 0, xt - 3.0, width=2.0, grow=0.4), 'wrist'), 'accent'))   # flush in the sleeve's own section
    # ---- pucks, flush with the widest sleeve that meets them, flush gunmetal hub caps
    half_w = lambda *ms: max(np.abs(m.vertices[:, 1]).max() for m in ms)
    def half_w_at(x0, *ms):   # v10.5: the sleeves' width where they meet this joint (within 30 mm of the seam)
        best = 0.0
        for m in ms:
            V = m.vertices
            near = np.abs(np.hypot(V[:, 0] - x0, V[:, 2] - zs) - (Rp_near.get(x0, 70.0))) < 30.0
            if near.any():
                best = max(best, np.abs(V[near, 1]).max())
        return best
    Rp_near = {0.0: Rp['J2'] + GAP, U: Rp['J4'] + GAP, Wm: Rp['J6'] + GAP}
    for j, owner, ms in (('J2', 'upper' if BIO_FLOW else 'turret', (ua,)), ('J4', 'upperd' if BIO_ELB else 'fore', (ua, fa))) + (() if NJ6 else (('J6', 'wrist', (fa, wa)),)):
        hy = half_w_at(J[j][0], *ms)
        if 'sleek' in ID or 'mono' in ID:   # the drum covers the structure at its joint whatever the sleeves' width (slim
            # sleeves narrowed J2's drum past the shoulder plates)
            Pj = np.concatenate([Pw(l) for l in {'J2': ('turret', 'upper'), 'J4': ('upperd', 'fore'), 'J6': ('fore', 'yoke', 'wrist')}[j]])
            Pj = Pj[np.hypot(Pj[:, 0] - J[j][0], Pj[:, 2] - zs) < Rp[j]]
            if len(Pj):
                hy = max(hy, np.abs(Pj[:, 1]).max() + 1.5)
        if 'tube' in ID:   # 2026-12-17 (Cam: "still not consistent"): every drum one proportion - width = DRUM_WD x its diameter
            hy = max(hy, DRUM_WD * Rp[j])   # (the lymb's elbow was a 0.47 wheel next to a 0.99 shoulder can)
        LOFTS.setdefault('_rings', {})[j] = hy
        c = J[j]
        # v10.3 (thermal_v10.py): the puck is a graphite RING; the motor's own dark face is open to air behind a
        # thin gunmetal bezel - a vented (1.3 / 2.3 hex) cap here costs J2 0.2 kg of hold, an open face costs none
        m_ = {'J2': F.J2M, 'J4': F.J4M, 'J6': F.J6M}[j]
        ri = m_['d'] / 2 * 1e3 + 1.5
        ring = Manifold(_mm(cyl(c - [0, hy, 0], c + [0, hy, 0], Rp[j], 128))) - Manifold(_mm(cyl(c - [0, hy + 1, 0], c + [0, hy + 1, 0], ri, 128)))
        # dot-grid round the ring's circumference (thermal_v10 BARREL = 1: the can's barrel sees air)
        holes = []
        rows = np.arange(-hy + 4.0, hy - 4.0 + 1e-6, 2.3 * math.sqrt(3) / 2)
        n_ = int(2 * math.pi * Rp[j] / 2.3)
        for i, yy in enumerate(rows):
            for k in range(n_):
                th = 2 * math.pi * (k + 0.5 * (i % 2)) / n_
                d_ = np.array([math.cos(th), 0.0, math.sin(th)])
                a0 = c + d_ * (ri - 1.0) + [0, yy, 0]
                a1 = c + d_ * (Rp[j] + 1.0) + [0, yy, 0]
                holes.append(Manifold.cylinder(float(np.linalg.norm(a1 - a0)), 0.65, 0.65, 8).transform(_frame_to(a0, a1)))
        if 'soft' in ID:
            dr, eyes = soft_drum(c, hy, Rp[j], eye='noeye' not in ID and not BIO_HIDE)
            out.append(('puck-' + j, owner, loc(dr, owner), 'skin' if ('mono' in ID or BIO_HIDE) else ('joint' if j in CAPS_ONLY else 'drum')))
            if BIO_HIDE:   # the joint reads as a thin dark band round the barrel, proud 0.3 mm, the links run over the rest
                bd = Manifold(_mm(cyl(c - [0, BIO_BAND, 0], c + [0, BIO_BAND, 0], Rp[j] + 0.3, 160))) - \
                    Manifold(_mm(cyl(c - [0, BIO_BAND + 1, 0], c + [0, BIO_BAND + 1, 0], Rp[j] - 1.5, 160)))
                out.append(('band-' + j, owner, loc(_tm(bd), owner), 'drum'))
            if FINISH and 'tube' in ID:   # the cap ring: an annulus in the bottom half of each groove (the top 0.3 mm stays a
                rg_ = Rp[j] - EDGE - 2.0   # shadow line whatever its colour)
                for sg in (-1, 1):
                    y0, y1 = sg * (hy - 0.6), sg * (hy - 0.3)
                    a_, b_ = c + [0, min(y0, y1), 0], c + [0, max(y0, y1), 0]
                    cr = Manifold(_mm(cyl(a_, b_, rg_ + 0.4, 160))) - Manifold(_mm(cyl(a_ - [0, 1, 0], b_ + [0, 1, 0], rg_ - 0.4, 160)))
                    out.append(('capring-%s%+d' % (j, sg), owner, loc(_tm(cr), owner), 'capring'))
            for k_, e in enumerate(eyes):
                out.append(('cap-%s%+d' % (j, 2 * k_ - 1), owner, loc(e, owner), 'trim'))
            continue
        if V108:
            # v10.8 (rose: "rings are the joints, caps are quiet"): a closed drum - barrel + a flush solid cap disc
            # recessed 0.5 mm inside a 1.5 mm gunmetal ring at each face. J2: all 6061 black anodized (the drum is
            # the heat sink); J4 / J6: 6061 caps on the motor faces, PA12 barrel in the joint black (CAPS_ONLY)
            rg = 1.5
            bar = Manifold(_mm(cyl(c - [0, hy - rg, 0], c + [0, hy - rg, 0], Rp[j], 128)))
            capd = Manifold(_mm(cyl(c - [0, hy - 0.5, 0], c + [0, hy - 0.5, 0], Rp[j] - rg, 128)))
            out.append(('puck-' + j, owner, loc(_tm(bar), owner), 'joint' if j in CAPS_ONLY else 'drum'))
            for sg in (-1, 1):
                cp = Manifold(_mm(cyl(c + [0, sg * (hy - rg - 0.01), 0], c + [0, sg * (hy - 0.5), 0], Rp[j] - rg, 128)))
                out.append(('disc-%s%+d' % (j, sg), owner, loc(_tm(cp), owner), 'drum'))
                gr = Manifold(_mm(cyl(c + [0, sg * (hy - rg - 0.01), 0], c + [0, sg * hy, 0], Rp[j], 128))) - \
                    Manifold(_mm(cyl(c + [0, sg * (hy - rg - 1), 0], c + [0, sg * (hy + 1), 0], Rp[j] - rg, 128)))
                out.append(('cap-%s%+d' % (j, sg), owner, loc(_tm(gr), owner), 'trim'))
            continue
        if os.environ.get('LYMB_PUCK_HOLES', '1') == '1':   # export_skin_stl turns this off: the ring's dot-grid is specified in PARTS.md, not meshed
            ring = ring - Manifold.batch_boolean(holes, __import__('manifold3d').OpType.Add)
        out.append(('puck-' + j, owner, loc(_tm(ring), owner), 'puck'))
        for sg in (-1, 1):
            bz = Manifold(_mm(cyl(c + [0, sg * (hy - 0.5), 0], c + [0, sg * (hy + 0.4), 0], ri + BEZEL[j], 128))) - \
                Manifold(_mm(cyl(c + [0, sg * (hy - 1.0), 0], c + [0, sg * (hy + 1.0), 0], ri, 128)))
            out.append(('cap-%s%+d' % (j, sg), owner, loc(_tm(bz), owner), 'trim'))
    # v10.4 deltoid hood: the turret's shell carries on over the top third of the J2 ring (arm -x: up on the
    # humanoid, the shoulder line), 2.5 mm proud of the ring, so the shoulder grows out of rose's crown and less
    # drum shows from the front. It covers a third of J2's dot-grid (thermal_v10: J2 barrel 1.0 -> 0.8).
    hyJ = half_w(ua) + 1.0
    cJ = J['J2']
    hood = (Manifold(_mm(cyl(cJ - [0, hyJ, 0], cJ + [0, hyJ, 0], Rp['J2'] + 3.0, 128)))
            - Manifold(_mm(cyl(cJ - [0, hyJ + 1, 0], cJ + [0, hyJ + 1, 0], Rp['J2'] + 0.5, 128))))
    hood = hood ^ Manifold(_mm(trimesh.creation.box(extents=[200.0, 400.0, 400.0]).apply_translation(
        [cJ[0] - 100.0 - Rp['J2'] * float(os.environ.get('LYMB_HOOD', 0.5)), 0.0, cJ[2]])))
    if not F.PEDESTAL and os.environ.get('LYMB_HOOD'):   # v10.6: off by default - range wins (the hood held J2's backswing to -25..-75 on the humanoid); the ring is the hand-off
        out.append(('hood-J2', 'turret', loc(_tm(hood), 'turret'), 'skin'))
    # ---- turret / shoulder: J1 output up to the J2 axis, as wide as the J2 puck, its top inside the puck
    hy2 = half_w(ua)
    P = Pw('turret')
    P = P[P[:, 2] <= zs]
    if 'sleek' in ID or 'mono' in ID:   # its own plates set its width, not only the (now slim) upper sleeve's
        hy2 = max(hy2, np.abs(P[:, 1]).max() + MARGIN - 2.0)
    r1 = max(np.hypot(P[:, 0], P[:, 1]).max(), F.J1M['d'] / 2 * 1e3 + 10) + MARGIN
    # the turret stops where the J2 seam circle starts: the upper sleeve can swing down past it
    # v10.4: one loft, asymmetric about the arm axis. Its "top" (arm -x: up on the humanoid at rest) continues
    # rose's shoulder line - 511 at the flank, a ~35 deg drop for 15 mm, then long and flat into the J2 puck;
    # its "bottom" (+x, where the upper sleeve swings) narrows to the keyhole tower's neck under the seam circle.
    ztop = zs - (Rp['J2'] + GAP) - 0.5
    wn = F.TOWER_NECK * 1e3 + MARGIN
    prof = [  # arm z, x_top (neg), x_bottom (pos)
        (zo, -r1, r1), (ztop, -(r1 - 3.0), r1 - 4.0), (zo + 15.0, -(Rp['J2'] + 1.3), wn),
        (zo + 35.0, -(Rp['J2'] + 0.8), wn), (zs - 25.0, -50.0, wn), (zs, -36.0, wn)]   # v10.6: inside the seam circle above zs-35, so the swinging sleeve has the seam zone to itself
    if F.PEDESTAL:   # v10.6 desk: no shoulder line to continue - the turret is the disc's skirt + the tower neck, so J2 swings back to ~-150
        # the skirt's top stays below the neck station: on a small J2 drum (lymb-mini) ztop lands above zo + 8, and the
        # sorted loft bulged back out to the skirt's width right where the upper sleeve swings (J2 held to -110 .. 0)
        prof = [(zo, -r1, r1), (min(ztop, zo + 4.0), -(r1 - 3.0), r1 - 4.0), (zo + 8.0, -wn, wn), (zs, -wn, wn)]
    else:            # v10.6 body (range wins): the shoulder line runs the first 15 mm off the flank, then the turret drops to the neck
        prof = [(zo, -r1, r1), (ztop, -(r1 - 3.0), r1 - 4.0), (zo + 15.0, -(Rp['J2'] + 1.3), wn), (zo + 25.0, -wn, wn), (zs, -wn, wn)]
    st = [(z_, hy2 + (4.0 if k == 0 else 2.0), (xb - xt) / 2, (xb + xt) / 2) for k, (z_, xt, xb) in enumerate(prof)]
    if 'tube' in ID and (F.PEDESTAL or os.environ.get('LYMB_ID_BODY_COLLAR', '1') == '1'):
        # the J1 skirt is a round collar continuing the base drum (no rounded-square ledge); the neck above it is the turret.
        # 2026-12-18 (rose: "a round turret skin ... reads as a shoulder cuff on the body"): the body mount too - a coaxial
        # collar r1 (the J1 drum + ~5) off the flank, then the neck (was a 146 x 149 slab). It stops at the desk collar's
        # 8 mm: at the shoulder line's 15 mm the lymb's upper sleeve met it and J2 couldn't move at all
        zc = st[2][0] if F.PEDESTAL else min(st[2][0], zo + float(os.environ.get('LYMB_ID_BODY_COLLAR_H', 8.0)))
        collar = Manifold(_mm(cyl([0, 0, zo], [0, 0, zc], r1, 128)))
        if os.environ.get('LYMB_ID_TULIP', '1') == '1':   # the collar's top edge rounded over (no flat lid on the tulip)
            rk = min(EDGE, (zc - zo) * 0.6)
            cp = [(0.0, zo), (r1, zo), (r1, zc - rk)] + [(r1 - rk + rk * math.cos(math.radians(t)), zc - rk + rk * math.sin(math.radians(t))) for t in np.linspace(0, 90, 8)][1:] + [(0.0, zc)]
            collar = Manifold(_mm(trimesh.creation.revolve(np.array(cp), sections=160)))
        # 2026-12-18 print: the hollowed neck (1.2 wall) cut 0.2 mm into the tower plates' edges - the neck grows 1.5 mm
        # across the arm (y) only, so nothing that swings in x-z sees it
        nst = [(s_, a_ + float(os.environ.get('LYMB_ID_NECK_GROW', 1.5)), b_ + (1.0 if k == 0 else 0.0), c_) for k, (s_, a_, b_, c_) in enumerate(st[2:])]   # and 1 mm along x at its foot only (0.05 mm there), clear of the J2 swing
        neck = sleeve([(zc - 0.5,) + tuple(nst[0][1:])] + nst, u=(0, 0, 1), v=(0, 1, 0), w=(1, 0, 0), rc_k=float(os.environ.get('LYMB_ID_NECK_RC', 0.7)), soften=False)   # rounder ends (1.0 bares the mini's J2 plates)
        tu = seam_cut(_tm(collar + Manifold(_mm(neck))), *seam('J2'))
    else:
        tu = seam_cut(sleeve(st, u=(0, 0, 1), v=(0, 1, 0), w=(1, 0, 0), rc_k=0.42, soften='tube' not in ID), *seam('J2'))
    LOFTS['turret'] = dict(st=st, kw=dict(u=(0, 0, 1), v=(0, 1, 0), w=(1, 0, 0), rc_k=0.42), seams=[seam('J2')])
    LOFTS['_misc'] = dict(Rp=Rp, J=J, zs=zs, zo=zo, r1=r1, X3=X3, x3a=x3a, x3b=x3b, front=front, U=U, Wm=Wm, xt=xt)
    out.append(('turret', 'turret', loc(tu, 'turret'), 'skin'))
    if CRADLE and 'tube' in ID and F.PEDESTAL:
        # 2026-12-17 (Cam: 1): the J1 collar rises into a cup that holds the shoulder drum - its own cylinder carried up
        # to the drum's axis, saddled by the drum's seam cylinder, with a slot as wide as the upper sleeve (+3 mm) where
        # the sleeve swings: two curved walls continuing the tulip, no range spent.
        zc_, R = st[2][0], Rp['J2']
        yc = max(r[1] for r in LOFTS['upper']['st']) + 3.0   # the whole sleeve folds through it
        zr = zs - float(os.environ.get('LYMB_ID_CUP', 0.0)) * R
        cup = Manifold(_mm(cyl([0, 0, zc_ - 0.5], [0, 0, zr], r1, 160)))
        cup = cup - Manifold(_mm(cyl([0, -400, zs], [0, 400, zs], R + GAP, 160)))
        # J2 swings the sleeve over the top, horizontal at both ends (0 = +x, dipping to +10; -180 = -x): on the +x side
        # the slot runs down to the collar, on the -x side only down to the level sleeve's underside (-3 mm) - below
        # that the cup is whole, so from that side its rim reads unbroken
        xb = max(r[2] + abs(r[3]) for r in LOFTS['upper']['st']) + 3.0
        cup = cup - Manifold.cube([2 * r1, 2 * yc, 400.0]).translate([0.0, -yc, zc_])
        cup = cup - Manifold.cube([2 * r1, 2 * yc, 400.0]).translate([-2 * r1, -yc, zs - xb])
        if FINISH:
            # 2026-12-18 (Cam: round-2 1 + 3): collar and cup are one turned-and-milled form - the J1 seam is the base's only
            # line (the collar's rounded lid and the cup's start were two more) - and every edge of the cup (rim, slot lips,
            # the slot floor's outer edge) gets the one EDGE radius. Built as a level set: the cup's half-spaces combined
            # with a smooth max (k = 1.7 EDGE ~ a 3 mm fillet), so it only ever takes material away - no range spent.
            k, Rs, zf, zb = 1.7 * EDGE, R + GAP, zc_, zs - xb
            zl = min(max(zo + 2.0, zs - Rs + 3.0), zf - 3.0)   # the level set starts above the drum circle's bottom
            def smax(a, b):
                h = max(k - abs(a - b), 0.0) / k
                return max(a, b) + h * h * k / 4.0
            def f(x, y, z):
                ay = abs(y)
                g = math.hypot(x, y) - r1
                g = smax(g, z - zr)
                g = smax(g, Rs + 0.3 - math.hypot(x, z - zs))   # 0.3 mm clear of the seam cut, which then only trims the neck (grazing it pinched the mesh)
                g = smax(g, min(x, yc - ay, z - zf))
                g = smax(g, min(-x, yc - ay, z - zb))
                return -max(g, zl - z)
            # below zl the collar stays an exact cylinder: on the lymb the drum's seam circle passes 0.45 mm over the J1
            # seam, a sliver the level set can't resolve - the exact seam cut handles it, as before
            cc = Manifold.level_set(f, [-r1 - 2, -r1 - 2, zl - 1.0, r1 + 2, r1 + 2, zr + 2], float(os.environ.get('LYMB_ID_LS_EDGE', 1.0)), 0.0, 0.05)
            cc = cc + Manifold(_mm(cyl([0, 0, zo], [0, 0, min(zl + 2.0, zf - 1.5)], r1, 160)))   # overlaps the level set's floor (its junction there is ragged)
            # dark inserts, flush in the two slot floors (0.8 mm pockets): the fork reads as a deliberate fork
            INS_T = float(os.environ.get('LYMB_ID_INS_T', 0.5))   # 2026-12-18 (DFM fix 3): 0.5 mm pockets (0.8 left 0.4 of a 1.2 wall)
            def ins(x0, x1, z1):
                b_ = Manifold.cube([x1 - x0, 2 * (yc - EDGE - 1.0), INS_T]).translate([x0, -(yc - EDGE - 1.0), z1 - INS_T])
                return (b_ ^ Manifold(_mm(cyl([0, 0, z1 - 2], [0, 0, z1 + 1], r1 - EDGE - 1.0, 160)))) - Manifold(_mm(cyl([0, -400, zs], [0, 400, zs], Rs, 160)))
            nk = Manifold(_mm(neck))
            inserts = [ins(wn + 1.5, r1, zf), ins(-r1, -(wn + 1.5), zb)]   # clear of the neck (touching it pinched the mesh)
            tm_ = seam_cut(_tm(cc + nk), *seam('J2'))
            tmM = Manifold(_mm(tm_))
            for m_ in inserts:
                tmM = tmM - m_
            out[:] = [o_ for o_ in out if o_[0] != 'turret'] + [('turret', 'turret', loc(_tm(tmM), 'turret'), 'skin')]
            for i_, m_ in enumerate(inserts):
                if m_.volume() > 1.0:
                    out.append(('insert-J2%+d' % (1 - 2 * i_), 'turret', loc(_tm(m_), 'turret'), 'joint'))
        elif cup.volume() > 1.0:
            out.append(('cradle-J2', 'turret', loc(_tm(cup), 'turret'), 'skin'))
    # ---- J1: desk - a graphite drum growing out of one calm base puck; body - a flush disc on the flank
    # (2026-12-18: rb >= the pedestal base plate's rim + 1.2 wall + 0.8, for the hollowed print)
    if F.PEDESTAL and 'base' in ID:
        ph, rb, top, rr = F.PED_H * 1e3, max(r1 + 8.0, math.hypot(F.PED_S / 2, F.PED_S / 2) * 1e3 + 3.0, F.PED_RB * 1e3 + 2.0), F.T_FOOT * 1e3, 10.0
        zt = zo - GAP
        Rc = min(16.0, max(4.0, rb - rr - r1 - 1.0), (zt - top) * 0.6)
        prof = ([(0.0, -ph), (rb, -ph)]
                + [(rb - rr + rr * math.cos(math.radians(t)), top - rr + rr * math.sin(math.radians(t))) for t in np.linspace(0, 90, 10)]
                + [(r1 + Rc + Rc * math.cos(math.radians(t)), top + Rc + Rc * math.sin(math.radians(t))) for t in np.linspace(270, 180, 10)]
                + [(r1, zt - 2.0), (r1 - 2.0, zt), (0.0, zt)])
        out.append(('desk-puck', 'base', loc(trimesh.creation.revolve(np.array(prof), sections=128), 'base'), 'skin' if 'mono' in ID else 'joint'))
    elif F.PEDESTAL and 'tube' in ID and os.environ.get('LYMB_ID_TULIP', '1') == '1':
        # 2026-12-17 (Cam: "make the base more elegant like the links"): the foot and the J1 drum are one turned form -
        # the foot's wall sweeps up in one S-curve (smoothstep: tangent to the foot below, to the J1 collar above) into the
        # J1 seam, the only line on the base. Never inside r1 (the J1 drum's own radius) or rb (the pedestal plate's).
        ph, rb, top = F.PED_H * 1e3, max(r1 + 8.0, math.hypot(F.PED_S / 2, F.PED_S / 2) * 1e3 + 3.0, F.PED_RB * 1e3 + 2.0 + EDGE), F.T_FOOT * 1e3
        zt, rr = zo - GAP, EDGE   # (+ EDGE: the bottom roundover sits level with the base plate's rim)
        z0 = top - float(os.environ.get('LYMB_ID_TULIP_DROP', 6.0))   # the sweep starts just below the plate's top face
        prof = [(0.0, -ph), (rb - rr, -ph)] + [(rb - rr + rr * math.sin(math.radians(t)), -ph + rr - rr * math.cos(math.radians(t))) for t in np.linspace(0, 90, 8)]
        for t in np.linspace(0.0, 1.0, 40):
            e = t * t * (3 - 2 * t)
            prof.append((rb - (rb - r1) * e, z0 + (zt - 1.0 - z0) * t))
        prof += [(r1 - 1.0, zt), (0.0, zt)]
        out.append(('desk-puck', 'base', loc(trimesh.creation.revolve(np.array(prof), sections=160), 'base'), 'skin'))
    elif F.PEDESTAL:
        out.append(('drum-J1', 'base', loc(cyl([0, 0, F.T_FOOT * 1e3], [0, 0, zo - GAP], r1, 128), 'base'), 'puck'))
        ph, rb, top, rr = F.PED_H * 1e3, max(r1 + 8.0, math.hypot(F.PED_S / 2, F.PED_S / 2) * 1e3 + 3.0, F.PED_RB * 1e3 + 2.0), F.T_FOOT * 1e3, 14.0
        prof = [(0.0, -ph), (rb, -ph)] + [(rb - rr + rr * math.cos(math.radians(t)), top - rr + rr * math.sin(math.radians(t)))
                                          for t in np.linspace(0, 90, 12)] + [(0.0, top)]
        base = trimesh.creation.revolve(np.array(prof), sections=128)
        out.append(('desk-puck', 'base', loc(base, 'base'), 'skin'))
    else:
        # body: J1's face flush on the torso flank as an OPEN graphite ring (r 61.5..66.5, 3 mm deep), the motor's
        # own face open to air inside it; rose's torso owns the gunmetal bezel round it (trim-j1ring; flank |y| 145.6 since rose 8ef4070)
        rj = F.J1M['d'] / 2 * 1e3 + 6.5
        ring = Manifold(_mm(cyl([0, 0, zo - 3.0], [0, 0, zo - GAP], rj, 128))) - Manifold(_mm(cyl([0, 0, zo - 4], [0, 0, zo], F.J1M['d'] / 2 * 1e3 + 1.5, 128)))
        out.append(('flank-J1', 'base', loc(_tm(ring), 'base'), 'puck'))
    if LOFTS.get('_j2ext') is not None and any(p[0] == 'turret' for p in out) and os.environ.get('LYMB_ID_J2CARVE', '1') == '1':
        # the saddled J2 end reaches lower than the flat end did: take from it (only below the old start, x < s0) whatever
        # the cup passes through over J2's travel (-180 .. +15, 2 deg past each end), in the upper's zero-pose frame
        cJ = np.array(F.ORIGIN['upper']) * 1e3
        iu = [k for k, p in enumerate(out) if p[0] == 'upper'][0]
        tm = [p for p in out if p[0] == 'turret'][0]
        Tw = Manifold(_mm(tm[2].copy().apply_translation(o(tm[1]))))
        Tw = Tw ^ Manifold.cube([300.0, 300.0, 300.0]).translate((np.array(LOFTS['_misc']['J']['J2'], float) - 150.0).tolist())
        sw = []
        top = float(os.environ.get('LYMB_J2_TOP', 15.0 if F.J2M is F.RS02 else 10.0)) + 2.0   # each arm's published J2 top (mini = the RS02 shoulder: +15; lymb, max: +10)
        for d in np.arange(-182.0, top + 0.5, 2.0):
            T = F.fk({'J2_sho_pitch': math.radians(d)})
            Ru, tu = np.array(T['upper'][0]), np.array(T['upper'][1]) * 1e3
            M = np.eye(4); M[:3, :3] = Ru.T; M[:3, 3] = cJ - Ru.T @ tu    # world -> upper's zero-pose world
            sw.append(Tw.transform(M[:3, :]))
        sw = Manifold.batch_boolean(sw, OpType.Add) ^ Manifold.cube([LOFTS['_j2ext'] + 500.37, 1000.0, 1000.0]).translate([-500.0, -500.0, -500.0])
        nm_, l_, m_, mat_ = out[iu]
        uw = Manifold(_mm(m_.copy().apply_translation(o(l_))))
        if (uw ^ sw).volume() > 5.0:   # only where the cup really reaches it (mini); on the lymb it's ~0 and only leaves slivers
            out[iu] = (nm_, l_, loc(_tm(uw - sw), l_), mat_)
    if os.environ.get('LYMB_SEAM_PREVIEW') == 'y0':   # render-only: the split-halves option's parting line (y = 0, 0.7 mm)
        slab = Manifold.cube([4000.0, 0.7, 4000.0]).translate([-2000.0, -0.35, -2000.0])
        out = [(nm, l, _tm(Manifold(_mm(m)) - slab) if nm in ('upper', 'upperd', 'fore', 'fored', 'wrist', 'turret') else m, mat) for nm, l, m, mat in out]
    if (FINISH and 'tube' in ID and os.environ.get('LYMB_ID_SLIT', '1') == '1') or os.environ.get('LYMB_SEAM_PREVIEW') == 'slit':
        # 2026-12-18 (Cam: B' - "B, if we can easily take it apart in field"): each link sleeve is one part split along one
        # line on its inner face (y = 0, arm -z), closed by a lap and magnets; it springs open and comes off sideways.
        # Drawn as a 0.5 mm line 1 mm deep (the shell's wall; the solid stands in for it, so the structure stays covered).
        zs_ = LOFTS['_misc']['zs']
        def slit(nm, l, m):
            w = Manifold(_mm(m.copy().apply_translation(o(l))))
            V = m.vertices + o(l)
            R_ = max(float(np.hypot(V[:, 1], V[:, 2] - zs_).mean()), 5.0)
            k = 1.0 - 1.0 / R_
            core = w.translate([0.0, 0.0, -zs_]).scale([1.0, k, k]).translate([0.0, 0.0, zs_])
            cut = Manifold.cube([4000.0, 0.5, 2000.0]).translate([-2000.0, -0.25, zs_ - 2000.0]) - core
            return loc(_tm(w - cut), l)
        out = [(nm, l, slit(nm, l, m) if nm in ('upper', 'upperd', 'fore', 'fored', 'wrist') else m, mat) for nm, l, m, mat in out]
    return out


def band(shell, ax, pos, width=5.0, grow=1.0):
    """A trim band: the shell's own section at `pos` along axis ax, 1 mm proud, `width` wide
    (quad00's accent-chestline construction)."""
    c = shell.vertices.mean(0)
    big = shell.copy().apply_translation(-c)
    big.apply_scale(1.0 + grow / max(shell.extents.min() / 2, 1)).apply_translation(c)
    ext = [600.0, 600.0, 600.0]
    ext[ax] = width
    ctr = c.copy()
    ctr[ax] = pos
    box = trimesh.creation.box(extents=ext).apply_translation(ctr)
    g = (Manifold.from_mesh(_mm(big)) ^ Manifold.from_mesh(_mm(box))).to_mesh() if hasattr(Manifold, 'from_mesh') else (Manifold(_mm(big)) ^ Manifold(_mm(box))).to_mesh()
    return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts))


def _mm(t):
    from manifold3d import Mesh
    return Mesh(vert_properties=np.asarray(t.vertices, np.float32), tri_verts=np.asarray(t.faces, np.uint32))


_CACHE = {}


def skin_meshes():
    key = (F.SIZE, F.UPPER, F.FORE, F.Z_SH, F.PEDESTAL, F.PED_H, os.environ.get('ROSE_ARM_SIDE', 'l'))
    if key not in _CACHE:
        _CACHE[key] = skin_parts()
    return _CACHE[key]


def write_stls(outdir, tag):
    os.makedirs(outdir, exist_ok=True)
    files = []
    for nm, link, m, mat in skin_meshes():
        import hashlib
        h = hashlib.md5(np.round(m.vertices, 3).tobytes()).hexdigest()[:8]   # vcad caches meshes by path: name by content
        fn = '%s-%s-%s.stl' % (tag, nm, h)
        m.export(os.path.join(outdir, fn))
        files.append((nm, link, fn, mat))
    return files


def frag(q, at=(0.0, 0.0, 0.0), R0=Gm.I3, prefix='a', outdir='.', skin=True, skip=(), stl_tag=None):
    """The posed arm and (skin=True) its shells as loon, no header. STLs land in outdir."""
    sk = set(skip) | ({(l, 'cap') for l in ('turret', 'fore', 'wrist')} if skin else set())   # the skin's own hub caps replace these
    src = F.world_loon(q, at=at, prefix=prefix, header=False, R0=R0, skip=sk, cable='cable' not in skip)
    if not skin:
        return src
    # v10.3: with the skin on, the plates show only inside the open ring pucks: black-anodized there, and
    # the harness (silicone, black) reads as part of the joint, not an orange accent
    src = src.replace('"sheet"]', '"sheet_dark"]').replace('"cable"]', '"cable_dark"]')
    tag = stl_tag or ('skin-%s' % F.SIZE)
    T0 = F.fk(q)
    T = {k: (Gm.mm_(R0, Rk), Gm.add(Gm.mv(R0, tk), at)) for k, (Rk, tk) in T0.items()}
    L, roots = [], []
    import hashlib
    os.makedirs(outdir, exist_ok=True)
    for nm, link, m, mat in skin_meshes():
        if link in skip or (link, 'skin') in skip or nm in skip:
            continue
        # posed here, in world mm: vcad composes [rotate] differently for imported meshes than for
        # sketches, so the shells are written already in place and imported untransformed
        R, t_ = T[link]
        V = m.vertices @ np.array(R).T + np.array(t_) * 1e3
        h = hashlib.md5(np.round(V, 3).tobytes()).hexdigest()[:10]      # vcad caches meshes by path
        fn = '%s-%s-%s.stl' % (tag, nm, h)
        if not os.path.exists(os.path.join(outdir, fn)):
            trimesh.Trimesh(V, m.faces, process=False).export(os.path.join(outdir, fn))
        key = '%ss_%s' % (prefix, nm.replace('-', '_').replace('+', 'p'))
        L.append('[let %s [import-mesh-scaled 0.001 0.001 0.001 "%s"]]' % (key, fn))
        roots.append('[root %s "%s"]' % (key, mat))
    return src + '\n'.join(L + [''] + roots) + '\n'


_WRITTEN = {}

# v10.3 skin and panel masses, for fork_checks (written to skin_mass_v10.json)
V108 = os.environ.get('LYMB_V108', '1') == '1'   # v10.8: Al drums + J3 band, no perforations, solid caps
CAPS_ONLY = tuple(x for x in os.environ.get('LYMB_CAPS_ONLY', 'J4,J6').split(',') if x)
RHO_SKIN, WALL = (1010.0, 0.0012) if SKIN == 'plastic' else (2680.0, 0.0008)   # metal: 0.8 mm 5052.  plastic: PA12 (MJF), 1.2 mm wall (exterior session's skin rule; CMF's 2 mm is the moulded PC/ABS limit)
def _panels():   # (link, x0, x1 in mm world-zero, panel h mm, qty): flank panels over the holder plates, on the links' own stations
    x3, u = F.X3_OUT * 1e3, F.UPPER * 1e3                          # v10: 52..149, 151..245 as before
    return [('upper', 52.0, round(x3) - 1.0, 72.0, 2), ('upperd', round(x3) + 1.0, max(round(x3) + 1.0, u - 55.0), 72.0, 2)]
PANELS = [] if getattr(F, 'BONES', False) else _panels()   # bones: no holder plates to panel over
PANEL_T, PAD_T, RHO_PAD = 0.0006, 0.00025, 3000.0   # 0.6 mm 5052 panel on a 0.25 mm gap pad
PANEL_FILL = 0.6      # v10.4: each panel windowed over its holder plate's own windows (40 % out; the plate isn't there either)
WALL_THIN = {k: 0.0009 if SKIN == 'plastic' else 0.0008 for k in ('upper', 'upperd', 'fore', 'fored', 'wrist', 'puck-J4', 'puck-J6')}   # v10.4: arm sleeves + distal rings 0.9 mm (MJF PA12, ribbed)
# v10.4 fastening, no new plate holes (FASTENING in V10.4.md): per part (link, kg, where)
FASTEN = [
    # sleeve halves: 2 printed C-clips per half snap over the holder plates' straight top / bottom edges
    # (3.175 plate), + 1 N52 6x3 magnet pair on the half-to-half seam: clips 0.4 g each, magnets 0.64 g each
    ('upper', 2 * (4 * 0.0004 + 2 * 0.00064), 0.100), ('upperd', 2 * (4 * 0.0004 + 2 * 0.00064), 0.200),
    ('fore', 2 * (4 * 0.0004 + 2 * 0.00064), 0.400), ('wrist', 2 * (4 * 0.0004 + 2 * 0.00064), 0.575),
    ('turret', 2 * (4 * 0.0004 + 2 * 0.00064), 0.0),
    # ring pucks: 3 M5 x 8 Al hex standoffs per face on the straddler plate A output screws (and plate B's
    # sleeve-flange screws), the bezel + ring screwed to them with M3 x 6: 1.1 g standoff + 0.4 g screw
    ('turret', 6 * 0.0015, 0.0), ('fore', 6 * 0.0015, 0.300), ('wrist', 6 * 0.0012, 0.500),
    # J1 drum (desk): 4 clips on the foot's rim; desk puck: sits under the pedestal base plate, captured
    ('base', 4 * 0.0004, 0.0),
    # J3 / J7 trim rings: VHB in a 0.3 mm groove, ~0
]


def skin_tag():
    """v11 jam: a bio skin or a non-default link split keeps its own mass file (never the locked v10's)."""
    t = '-bio' if 'bio' in set(os.environ.get('LYMB_ID', 'tube').split(',')) else ''
    if getattr(F, 'V11', False):   # the v11 lymb (T2): its own file
        t = '-v11'
    return t + ('-' + os.environ['ROSE_ARM_LEN'].replace(',', '-') if t and os.environ.get('ROSE_ARM_LEN') else '')


def mass_file():
    """skin_mass_v10.json for the v10 arm in PA12 (as before); otherwise per size and skin."""
    size = os.environ.get('ROSE_ARM', 'full')
    if getattr(F, 'MAX', False):   # 2026-12-18: the lymb max (v10 + twin) keeps its own file - it shared the lymb's
        size = 'v10max'
    size += skin_tag()
    if getattr(F, 'BONES', False):
        return ('skin_mass_%s_%s_' + ('kit' if getattr(F, 'KIT', False) else 'bones') + '.json') % (size, SKIN)
    return 'skin_mass_v10.json' if (size == 'v10' and SKIN == 'plastic') else 'skin_mass_%s_%s.json' % (size, SKIN)


def skin_mass():
    """[(link, kg, x_m)] for the skin (2 mm wall over each part's outer area) + Al panels + gap pad."""
    if getattr(F, 'V11', False):
        import skin_v11
        return skin_v11.skin_mass()
    rows = []
    for nm, link, m, mat in skin_meshes():
        if nm.startswith('disc-'):   # v10.8: counted in its drum's 6061 mass
            continue
        if nm.startswith('puck') and V108:
            # v10.8: the drum is turned 6061 (1.0 mm barrel + two 1.2 mm solid caps), black anodized, on a 0.25 mm
            # gap pad round the can (pad on the barrel only)
            R_, W_ = m.extents[0] / 2e3, m.extents[1] / 1e3
            kg = 2700 * (2 * math.pi * R_ * W_ * 0.0010 + 2 * math.pi * R_ ** 2 * 0.0012) + 3000 * 0.00025 * 2 * math.pi * (R_ - 0.008) * W_
            if nm[5:] in CAPS_ONLY:   # Al caps on the motor faces (pad 0.25 mm), the barrel stays a PA12 ring
                kg = 2700 * 2 * math.pi * R_ ** 2 * 0.0012 + 3000 * 0.00025 * 2 * math.pi * (R_ - 0.008) ** 2 + RHO_SKIN * 0.0009 * 2 * math.pi * R_ * W_
            c = m.vertices.mean(0) / 1e3 + np.array(F.ORIGIN[link])
            rows.append((link, kg, float(c[0]), nm))
            continue
        if nm.startswith('puck'):   # ring: outer barrel + two end annuli (7 mm deep), before its dot-grid
            R_, W_ = m.extents[0] / 2, m.extents[1]
            A = (2 * math.pi * R_ * W_ + 2 * math.pi * (R_ ** 2 - (R_ - 7.0) ** 2)) * 1e-6
        elif mat in ('skin', 'vent'):
            A = m.convex_hull.area * 0.85 * 1e-6   # outer area only (hull: the dot-grid's hole walls don't count)
        elif nm.startswith('ring-'):   # a trim strip: perimeter x width (the stand-in is the sleeve's whole section)
            sec = m.area * 0.5
            A = 4 * math.sqrt(sec) * min(m.extents) * 1e-6
        else:
            A = m.area * 1e-6 * 0.5
        c = m.vertices.mean(0) / 1e3 + np.array(F.ORIGIN[link])
        rows.append((link, RHO_SKIN * WALL_THIN.get(nm, WALL) * A, float(c[0]), nm))
    for link, x0, x1, h, q in PANELS:
        a = (x1 - x0) * h * 1e-6 * q
        rows.append((link, (2680 * PANEL_T + RHO_PAD * PAD_T) * a * PANEL_FILL, (x0 + x1) / 2e3, 'panels'))
    if V108:   # J3: 1 mm 6061 band over the RS02 can + two 12 mm flanges to the end plates, 0.25 mm pad, 6 M3
        m3 = F.J3M
        kg = 2700 * 0.001 * (math.pi * m3['d'] * m3['L'] + 4 * 0.012 * m3['L']) + 3000 * 0.00025 * math.pi * m3['d'] * m3['L'] + 6 * 0.0008
        rows.append(('upperd', kg, F.X3_OUT, 'j3-band'))   # the J3 cartridge at the upper / upperd split
    for link, kg, x in FASTEN:
        rows.append((link, kg, x, 'fastening'))
    return rows


if __name__ == '__main__':
    if len(sys.argv) > 1 and sys.argv[1] == '--mass':
        import json
        R = skin_mass()
        json.dump([r[:3] for r in R], open(os.path.join(HERE, mass_file()), 'w'), indent=1)
        print('skin + panels: %.2f kg' % sum(r[1] for r in R))
        for r in R:
            print('  %-8s %-10s %5.0f g at x %.0f mm' % (r[0], r[3], r[1] * 1e3, r[2] * 1e3))
        sys.exit()
    d = sys.argv[1] if len(sys.argv) > 1 else '.'
    for nm, link, m, mat in skin_meshes():
        print('%-10s %-7s %6d faces  %s  extents %s' % (nm, link, len(m.faces), mat, np.round(m.extents, 1)))
