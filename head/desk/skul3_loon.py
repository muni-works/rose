#!/usr/bin/env python3
"""skul v3 FORM STUDY (not locked; v2 is tag skul-v2): a simplified human head instead of an egg.
Solid outer form only, no shell / seams / internals yet. Mini scale, same frame as egg_loon.py
(x forward, z up from the foot, yaw axis x 4). Prints [let]s:
  s3-head    head + brows + nose + ears (one solid)      s3-lenses  the two eyes (camera lenses in sockets)
Silhouette rules from the human skull (SKUL-V3.md): longer than wide, face is a flat front plane,
cranium carries back and up past the ears, the brow is the most forward point above the nose."""
import math

f = lambda v: f'{v:.3f}'
# side + front silhouette, mini mm: z, front x, back x, half width
P = [(0, 40, -36, 36), (15, 43, -45, 40), (30, 45, -56, 44), (45, 47, -65, 47), (60, 48, -71, 50), (72, 48.5, -75, 52),
     (84, 48, -77, 53), (96, 49, -76, 53), (106, 47.5, -72, 52), (118, 43, -65, 48.5), (130, 35, -55, 42),
     (140, 25, -44, 36), (148, 15, -33, 27), (153, 5, -21, 17), (156, -5, -11, 5)]
PF, PB = 3.0, 2.2                                       # superellipse power: flat face, round back


def lerp(z, i):
    for a, b in zip(P, P[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0]); return a[i] + t * (b[i] - a[i])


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
zs = sorted({round(z, 2) for a, b in zip(P, P[1:]) for z in [a[0] + (b[0] - a[0]) * k / max(1, round((b[0] - a[0]) / 4)) for k in range(max(1, round((b[0] - a[0]) / 4)))]} | {P[-1][0]})
skull = '[loft #[' + ' '.join(ring(z, lerp(z, 1), lerp(z, 2), lerp(z, 3)) for z in zs) + ']]'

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
