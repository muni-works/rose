#!/usr/bin/env python3
"""skul v3 FORM STUDY (not locked; v2 is tag skul-v2): a simplified human head instead of an egg.
Solid outer form only, no shell / seams / internals yet. Mini scale, same frame as egg_loon.py
(x forward, z up from the foot, yaw axis x 4). Prints [let]s:
  s3-head    head + brows + nose + ears (one solid)      s3-lenses  the two eyes (camera lenses in sockets)
Silhouette rules from the human skull (SKUL-V3.md): longer than wide, face is a flat front plane,
cranium carries back and up past the ears, the brow is the most forward point above the nose."""
import math, sys

HSZ, PZ = (float(v) for v in sys.argv[1:3]) if len(sys.argv) > 2 else (50.0, 41.5)   # head foot z, pitch axis z (world)

f = lambda v: f'{v:.3f}'
# side + front silhouette, mini mm: z, front x, back x, half width
# the head sits low over the tilt module: its base wraps the neck column (Ø~60) with a jaw 4-6 mm outside it;
# the chin stays pulled in, the jaw line runs back into the neck
P = [(0, 36, -34, 38), (8, 38.5, -42, 41), (20, 41, -51, 44), (33, 43.5, -59, 46), (46, 46.5, -66, 49), (60, 48, -71, 50), (72, 48.5, -75, 52),
     (84, 48, -77, 53), (96, 49, -76, 53), (106, 47.5, -72, 52), (118, 43, -65, 48.5), (130, 35, -55, 42),
     (140, 25, -44, 36), (148, 15, -33, 27), (153, 5, -21, 17), (156, -5, -11, 5)]
PF, PB = 3.0, 2.2                                       # superellipse power: flat face, round back


def lerp(z, i):
    for a, b in zip(P, P[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0]); return a[i] + t * (b[i] - a[i])


ZS, ZT = 96.0, 157.0                                  # crown: an elliptical dome from ZS to the apex ZT
_lerp = lerp
def lerp(z, i):
    if z <= ZS: return _lerp(z, i)
    g = math.sqrt(max(0.0, 1 - ((z - ZS) / (ZT - ZS)) ** 2))
    xf, xb, w = _lerp(ZS, 1), _lerp(ZS, 2), _lerp(ZS, 3); cx = (xf + xb) / 2 - 6.0 * (1 - g)   # apex a little behind centre
    return {1: cx + (xf - xb) / 2 * g, 2: cx - (xf - xb) / 2 * g, 3: w * g}[i]


# jaw + chin are built into the rings (no boolean creases): below UZ0 the half width follows a U (tangent to the
# cheek at UZ0), below CZc the face follows the R30 chin arc; the loft starts at Z0 above the neck socket
UZ0, UB, CR, CXc, CZc, Z0 = 40.0, 34.0, 30.0, 12.0, 30.0, 8.0
UA = _lerp(UZ0, 3)
_dome = lerp
def lerp(z, i):
    v = _dome(z, i)
    if i == 3 and z < UZ0: v = min(v, UA * math.sqrt(max(0.0, 1 - ((UZ0 - z) / UB) ** 2)))
    if i == 1 and z < CZc: v = min(v, CXc + math.sqrt(max(0.0, CR * CR - (CZc - z) ** 2)))
    return v


def front_x(z, y):
    """x on the face surface at height z, offset y (front superellipse)"""
    xf, xb, w = lerp(z, 1), lerp(z, 2), lerp(z, 3); cx, a = (xf + xb) / 2, (xf - xb) / 2
    return cx + a * max(0.0, 1 - abs(y / w) ** PF) ** (1 / PF)


def ring(z, xf, xb, w, n=96):
    cx, a, pts = (xf + xb) / 2, (xf - xb) / 2, []
    for j in range(n):
        t = 2 * math.pi * j / n; c, s = math.cos(t), math.sin(t); p = PF if c > 0 else PB
        pts.append(f'{f(cx + a * math.copysign(abs(c) ** (2 / p), c))} {f(w * math.copysign(abs(s) ** (2 / p), s))}')
    return f'[sketch 0 0 {f(z)} 1 0 0 0 1 0 #[[polygon #[{" ".join(pts)}]]]]'


def T(x, y, z, e): return f'[translate {f(x)} {f(y)} {f(z)} {e}]'
def sph(r, x, y, z): return T(x, y, z, f'[sphere {f(r)}]')
def hull(*xs): return '[hull ' + ' '.join(xs) + ']'
def U(*xs):
    while len(xs) > 1: xs = [f'[union {xs[i]} {xs[i + 1]}]' if i + 1 < len(xs) else xs[i] for i in range(0, len(xs), 2)]
    return xs[0]


# dense rings where the curvature is: interpolate the table every ~4 mm
zs0 = sorted({round(z, 2) for a, b in zip(P, P[1:]) for z in [a[0] + (b[0] - a[0]) * k / max(1, round((b[0] - a[0]) / 4)) for k in range(max(1, round((b[0] - a[0]) / 4)))]} | {P[-1][0]})
zs = [Z0, Z0 + 1.5, Z0 + 3.5] + [z for z in zs0 if Z0 + 5 < z < ZS] + [ZS + (ZT - ZS) * math.sin(math.pi / 2 * k / 20) for k in range(20)] + [ZT - 0.4]
skull = '[loft #[' + ' '.join(ring(z, lerp(z, 1), lerp(z, 2), lerp(z, 3)) for z in zs) + ']]'
d = 0.5                                                 # skin 0.5 in, for the seam reveal
skin_in = '[loft #[' + ' '.join(ring(z, lerp(z, 1) - d, lerp(z, 2) + d, lerp(z, 3) - d) for z in zs if z < ZT - 2) + ']]'

EY, EZ, BZ = 22.0, 86.0, 98.5                          # eye centre, brow line
# brow: one soft bar following the face round, ~2.5 mm proud at the middle, fading into the temples
brow = hull(*[sph(4.0, front_x(BZ + dz, y) - 1.8 + 0.8 * math.cos(y / 22), y, BZ + dz) for y in (-31, -22, -11, 0, 11, 22, 31) for dz in (-2.0, 2.0)])
# eyes: a spherical socket under the brow (Ø~18, 5 deep), the lens a dome rising from its floor
sock = U(*[sph(11.0, front_x(EZ, s * EY) + 6.0, s * EY, EZ) for s in (1, -1)])
lens = U(*[sph(5.5, front_x(EZ, s * EY) - 7.0, s * EY, EZ) for s in (1, -1)])
# nose: a wedge from the brow down to a tip 7 proud at z 68, narrow bridge, wider base
nose = hull(sph(2.2, front_x(BZ, 0) + 1.0, 0, BZ - 1), sph(2.6, front_x(68, 0) + 6.5, 0, 68.5),
            *[sph(2.2, front_x(66, s * 6) + 1.0, s * 6.0, 66.0) for s in (1, -1)])
# ears: a stadium 14 x 34 on each side, centred behind the head's middle, eye-to-nose height (the speaker grilles)
EX, EZ0, EZ1 = -10.0, 68.0, 92.0
def stad(r, y0, y1, s): return hull(*[T(EX, y0, z, f'[rotate {-90 * s} 0 0 [cylinder {f(r)} {f(abs(y1 - y0))}]]') for z in (EZ0, EZ1)])
ears = U(*[stad(8.0, s * 40.0, s * 55.5, s) for s in (1, -1)])
ear_dish = U(*[stad(5.4, s * 54.3, s * 58.0, s) for s in (1, -1)])
head = f'[difference {U(sock, ear_dish)} {U(skull, brow, nose, ears)}]'
print(f'[let s3-head {head}]\n[let s3-lenses {lens}]')

# s3-plain: the v2 face language (no brow / nose / ears) on the v3 form. Flat-lens eyes in a bezel, two-row mouth
# grille, a dot speaker field each side, the cap/crown seam as a 0.5 reveal ring round the face.
def xc(h, r0, r1, x0, y, z): return T(x0, y, z, f'[rotate 0 90 0 [cone {f(r0)} {f(r1)} {f(h)}]]')
def yc(h, r, x, y, z, s): return T(x, y, z, f'[rotate {-90 * s} 0 0 [cylinder {f(r)} {f(h)}]]')
SEAM, PEZ = 22.0, 88.0
def fx(s): return front_x(PEZ, s * EY)
# eyes as v2: a 2.5-deep lens socket (Ø13 -> Ø17 at the skin), a Ø8 camera bore, an anodised bezel ring, a lens dome
eye_cut = U(*[U(xc(5.5, 6.5, 10.9, fx(s) - 2.5, s * EY, PEZ), xc(22.0, 4.0, 4.0, fx(s) - 22.0, s * EY, PEZ)) for s in (1, -1)])
bez = U(*[f'[difference {xc(3.0, 4.6, 4.6, fx(s) - 5.0, s * EY, PEZ)} {xc(1.2, 6.5, 6.5, fx(s) - 3.7, s * EY, PEZ)}]' for s in (1, -1)])
plens = U(*[f'[intersection {sph(9.0, fx(s) - 10.5, s * EY, PEZ)} {T(fx(s) - 4.0, s * EY - 6, PEZ - 6, "[cube 3 12 12]")}]' for s in (1, -1)])
mouth = U(*[xc(9.0, 0.7, 0.7, front_x(z, y) - 6.0, y, z) for z, ys in ((51.0, [-9 + 3 * k for k in range(7)]), (48.4, [-7.5 + 3 * k for k in range(6)])) for y in ys])
spk = []
for sg in (1, -1):
    for i in range(-6, 7):
        for j in range(-6, 7):
            u, v = i * 3.2 + (j % 2) * 1.6, j * 2.77
            if math.hypot(u, v) <= 18.0: spk.append(yc(10.0, 0.7, -10.0 + u, sg * 45.0, 84.0 + v, sg))
reveal = f'[intersection [difference {skin_in} {skull}] {T(SEAM - 0.25, -100, -1, "[cube 0.5 200 170]")}]'
# neck socket: the tilt drum (pitch axis) lives inside the skull. In the head's frame the fixed neck swings by -pitch
# about the axis (x 4, z PZ - HSZ); cut the swept neck column + drum (-30..60 deg) out of the base, hulled pairwise
AZ = PZ - HSZ
def neck_at(a):
    col = U(T(4.0, 0, -HSZ - 5, f'[cylinder 31.5 {f(HSZ + AZ + 5)}]'), sph(30.0, 4.0, 0, AZ))
    return T(4.0, 0, AZ, f'[rotate 0 {f(-a)} 0 {T(-4.0, 0, -AZ, col)}]')
ang = [-15, 0, 15, 30, 45, 60]   # nod up 15 (was 30): a wider up-sweep notched the chin
sock3 = U(*[hull(neck_at(a), neck_at(b)) for a, b in zip(ang, ang[1:])])
jaw = T(38.0, 0, 0, '[rotate 0 22 0 [translate -300 -150 -100 [cube 400 300 100]]]')

print(f'[let s3-plain [difference {U(eye_cut, mouth, jaw, sock3, *spk)} {skull}]]\n[let s3-pbez {bez}]\n[let s3-plens {plens}]')

# ---- access mockups (visual only: seams, parts, open poses) ----
plain = 's3-plain'
def half(x0, y0, z0, x1, y1, z1): return T(x0, y0, z0, f'[cube {f(x1 - x0)} {f(y1 - y0)} {f(z1 - z0)}]')
# 4: twist-lock back shell. Vertical split at XS through the ears; the rear shell turns ~15 deg about x on a bayonet
#    ring (3 lugs) and pulls off backwards. Seam gap 0.6.
XS, RZ4, RR = -6.0, 92.0, 40.0
print(f'[let s3-front4 [intersection {plain} {half(XS + 0.3, -100, -10, 100, 100, 200)}]]')
print(f'[let s3-back4 [intersection {plain} {half(-150, -100, -10, XS - 0.3, 100, 200)}]]')
lugs = U(*[T(XS - 6.0, 0, RZ4, f'[rotate {a} 0 0 {T(0, -4, RR - 1.5, "[cube 4 8 4]")}]') for a in (0, 120, 240)])
ring = f'[difference {T(XS - 7.0, 0, RZ4, "[rotate 0 -90 0 [translate 0 0 -7.3 [cylinder " + f(RR - 3.5) + " 7.3]]]")} {T(XS - 7.0, 0, RZ4, "[rotate 0 -90 0 [translate 0 0 -7.3 [cylinder " + f(RR) + " 7.3]]]")}]'
print(f'[let s3-ring4 {U(ring, lugs)}]')
# 2: hinged crown. Split plane at ZH above brow + ears; hinge barrel across the back at the split.
ZH = 106.0
XBH = lerp(ZH, 2)
print(f'[let s3-low2 [intersection {plain} {half(-150, -100, -10, 100, 100, ZH - 0.3)}]]')
print(f'[let s3-top2 [union [intersection {plain} {half(-150, -100, ZH + 0.3, 100, 100, 200)}] {T(XBH + 1.5, -14, ZH, "[rotate -90 0 0 [cylinder 3 28]]")}]]')
print(f'hinge2 {f(XBH + 1.5)} {f(ZH)}', file=sys.stderr)
