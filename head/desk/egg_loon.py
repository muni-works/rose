#!/usr/bin/env python3
"""skul egg as native loon (vcad only, no manifold3d / trimesh): the same geometry egg.py built, written as [let]s.
Ellipsoids are lofts of elliptical rings (loon's scale is uniform). Prints the loon to stdout:

  egg_loon.py [SX SY SZ [SUFFIX]] > egg.loon

SX SY SZ scale the shell about the foot centre (x 4, y 0, z 0) for skul-full (adult: 1.55 1.2 1.45, SUFFIX -adult);
holes, walls, bosses and boards keep their size. Lets (each NAME + SUFFIX):
  egg-face egg-crown   the print halves (cap, crown)      egg-solid  the outer volume
  egg-bezels egg-lenses egg-cams                            el-ring    the muni-orange neck ring (lymb J7 cue)
Check / export:  vcad eval-json egg.loon ; vcad export egg.loon egg.stl"""
import math, sys

SX, SY, SZ = (float(v) for v in sys.argv[1:4]) if len(sys.argv) > 3 else (1.0, 1.0, 1.0)
SUF = sys.argv[4] if len(sys.argv) > 4 else ''
X = lambda x: 4.0 + (x - 4.0) * SX      # scale about the foot centre
Y = lambda y: y * SY
Z = lambda z: z * SZ
CX, A, B, C, ZC, XF = X(1.0), 67.0 * SX, 63.0 * SY, 82.0 * SZ, Z(74.0), X(48.0)
W, SPLIT, EY, EZ = 2.5, X(18.0), Y(25.0), Z(88.0)
TOP = ZC + C
f = lambda v: f'{v:.3f}'
L = []                                   # the lets, in order


def let(n, e): L.append(f'[let {n} {e}]'); return n
def T(x, y, z, e): return f'[translate {f(x)} {f(y)} {f(z)} {e}]'
def box(x0, y0, z0, x1, y1, z1): return T(x0, y0, z0, f'[cube {f(x1 - x0)} {f(y1 - y0)} {f(z1 - z0)}]')
def zcyl(h, r, x, y, z): return T(x, y, z, f'[cylinder {f(r)} {f(h)}]')
def xcyl(h, r0, r1, x0, y, z): return T(x0, y, z, f'[rotate 0 90 0 [cone {f(r0)} {f(r1)} {f(h)}]]')
def ycyl(h, r, x, y0, z, s=1): return T(x, y0, z, f'[rotate {-90 * s} 0 0 [cylinder {f(r)} {f(h)}]]')   # along s*y
def sph(r, x, y, z): return T(x, y, z, f'[sphere {f(r)}]')
def D(tool, subj): return f'[difference {tool} {subj}]'
def I(a, b): return f'[intersection {a} {b}]'
def U(*xs):
    xs = [x for x in xs if x]
    while len(xs) > 1:                   # balanced binary unions
        xs = [f'[union {xs[i + 1]} {xs[i]}]' if i + 1 < len(xs) else xs[i] for i in range(0, len(xs), 2)]
    return xs[0]


def ell(a, b, c, n=72, k=40):
    """ellipsoid radii a b c about (CX, 0, ZC): a loft of k elliptical rings, closer at the poles"""
    rs = []
    for i in range(k + 1):
        t = -math.cos(math.pi * (0.012 + 0.976 * i / k))       # -0.9993 .. 0.9993
        g = math.sqrt(1 - t * t)
        pts = ' '.join(f'{f(a * g * math.cos(2 * math.pi * j / n))} {f(b * g * math.sin(2 * math.pi * j / n))}' for j in range(n))
        rs.append(f'[sketch {f(CX)} 0 {f(ZC + c * t)} 1 0 0 0 1 0 #[[polygon #[{pts}]]]]')
    return '[loft #[' + ' '.join(rs) + ']]'


E = lambda d: ell(A - d, B - d, C - d)
outer = let('o' + SUF, I(ell(A, B, C), box(-200, -200, 0, XF, 200, 300)))
inner = let('i' + SUF, I(E(W), box(-200, -200, W, XF - W, 200, 300)))
e05 = let('e05' + SUF, E(0.5))
shell = D(inner, outer)
# eyes: a lens socket (Ø13 -> Ø17 cone) and a Ø8 camera bore through the face, a Ø19 boss behind each
eyes_cut = U(*[U(xcyl(2.5, 6.5, 8.5, XF - 2.5, s * EY, EZ), xcyl(22.0, 4.0, 4.0, XF - 22.0, s * EY, EZ)) for s in (1, -1)])
eye_boss = U(*[D(U(xcyl(10.0, 4.0, 4.0, XF - 12.0, s * EY, EZ), xcyl(2.6, 6.5, 8.5, XF - 2.5, s * EY, EZ)),
                 xcyl(8.0, 9.5, 9.5, XF - W - 8.0, s * EY, EZ)) for s in (1, -1)])
# seam: 1.2 tongue on the cap into a 0.2-clearance groove in the crown; 0.5 reveal outside
band = let('band' + SUF, D(E(W + 1.2), E(W - 0.05)))
tongue = I(band, box(SPLIT - 4.0, -200, W + 4, SPLIT + 0.5, 200, 300))
groove = let('groove' + SUF, I(D(E(W + 1.4), E(W - 0.25)), box(SPLIT - 4.2, -200, W + 4, SPLIT, 200, 300)))
reveal = I(D(e05, outer), box(SPLIT - 0.25, -200, 0, SPLIT + 0.25, 200, 300))
# fastening: brow snap hooks (cap) into crown windows; an M2.5 from the foot into a chin boss
HZ = TOP - 15.0
hooks = I(U(*[U(box(SPLIT - 7.0, s * 18 - 5, HZ, SPLIT + 0.5, s * 18 + 5, HZ + 2), box(SPLIT - 7.0, s * 18 - 5, HZ + 2, SPLIT - 5.0, s * 18 + 5, HZ + 4))
              for s in (1, -1)]), U(inner, band))
hook_win = let('hw' + SUF, U(*[box(SPLIT - 7.4, s * 18 - 5.4, HZ + 1.6, SPLIT - 4.6, s * 18 + 5.4, HZ + 7) for s in (1, -1)]))
chin_boss = let('cb' + SUF, I(D(zcyl(14.0, 1.8, X(30.0), 0, W), zcyl(14.0, 4.5, X(30.0), 0, W)), inner))
chin_hole = U(zcyl(10.0, 1.4, X(30.0), 0, -1.0), zcyl(1.6, 2.6, X(30.0), 0, -0.01))
# nogn: two M2.5 standoff posts off the floor to z 58 (boards keep their size)
posts = I(U(*[D(zcyl(8.0, 1.8, x, -12.0, 50.0), zcyl(58.0 - W + 0.5, 3.0, x, -12.0, W - 0.5)) for x in (-48.0, 33.0)]), inner)
# speakers: a Ø36 field of Ø1.4 holes on each side (28 mm drivers); mics: 4 x Ø1.0 round the apex
spk = []
for s in (1, -1):
    for i in range(-6, 7):
        for j in range(-6, 7):
            u, v = i * 3.2 + (j % 2) * 1.6, j * 2.77
            if math.hypot(u, v) <= 18.0:
                spk.append(ycyl(14.0, 0.7, X(-10.0) + u, s * (B - 8.0), Z(82.0) + v, s))
mics = [zcyl(10.0, 0.5, CX + dx, dy, TOP - 8.0) for dx in (-20, 20) for dy in (-20, 20)]
# 0.5 chamfer-like edge where the face flat meets the crown
edge = I(D(e05, outer), box(XF - 0.5, -200, 0, XF + 1, 200, 300))
# mouth: 13 x Ø1.4 in two staggered rows, a light / acoustic chamber boss behind
mouth = U(*[xcyl(8.0, 0.7, 0.7, XF - 7.0, y, Z(z)) for z, ys in ((57.4, [-9 + 3 * k for k in range(7)]), (54.8, [-7.5 + 3 * k for k in range(6)])) for y in ys])
mz0, mz1 = Z(57.4) - 7.4, Z(57.4) + 4.8
mouth_box = D(box(XF - W - 6.0, -12.0, mz0 + 2, XF - W + 0.1, 12.0, mz1 - 2), I(box(XF - W - 8.0, -14.0, mz0, XF - W, 14.0, mz1), inner))
# pan in the head: yaw RS00 seat ring on the floor, Ø59.2 opening down to the chuk
yaw_seat = I(D(zcyl(6.0, 29.0, 4.0, 0, W - 1.0), zcyl(6.0, 33.0, 4.0, 0, W - 0.5)), inner)
# USB-C under the occiput: 9.2 x 3.4 slot through the back wall at z 34, inner boss
UZ = Z(34.0)
usb = '[hull ' + ' '.join(T(X(-50.0), y, UZ, '[rotate 0 -90 0 [cylinder 1.7 14]]') for y in (-2.9, 2.9)) + ']'
usb_boss = I(box(X(-50.0) - 10.0, -9.0, UZ - 6, X(-50.0), 9.0, UZ + 6), inner)
# sticker flat (Cam 2026-12-18): the back below the occiput is planed flat 1.5 deep, normal to the shell at z 40, so the
# USB-C slot sits in a ~25 x 30 flat that takes a label / serial sticker (the USB boss behind keeps the wall thick)
SZ0 = Z(40.0)
sx0 = CX - A * math.sqrt(1 - ((SZ0 - ZC) / C) ** 2)
nx, nz = (sx0 - CX) / A ** 2, (SZ0 - ZC) / C ** 2
nn = math.hypot(nx, nz); nx, nz = nx / nn, nz / nn
SD = 1.5
flat = T(sx0 - SD * nx, 0, SZ0 - SD * nz, f'[rotate 0 {f(math.degrees(math.atan2(-nz, nx)))} 0 [translate 0 -100 -100 [cube 100 200 200]]]')
chuk = zcyl(3.5, 30.0, 4.0, 0, -1.0)                   # chuk tool-plate recess in the foot
body = U(shell, eye_boss, mouth_box, yaw_seat, usb_boss, posts, chin_boss)
# USB-C recess (Cam 2026-12-18 "recess the usbc port like the eyes"): a stadium countersink round the slot, the eye
# socket's language - 2.5 deep, r 3.4 at the floor flaring to r 5.4 at the flat (the plug overmould still seats)
qx, qz = sx0 - SD * nx, SZ0 - SD * nz
UX = qx - (UZ - qz) * nz / nx                       # the flat's surface at the slot height
usb_rec = '[hull ' + ' '.join(T(UX + 2.5, y, UZ, '[rotate 0 -90 0 [cone 3.4 5.4 3.5]]') for y in (-2.9, 2.9)) + ']'
cuts = U(eyes_cut, chuk, flat, usb_rec, edge, mouth, groove, usb, zcyl(10.0, 29.6, 4.0, 0, -2.0), reveal, hook_win, chin_hole, *spk, *mics)
shell = let('sh' + SUF, D(cuts, body))
capbox = box(SPLIT, -200, -10, 300, 200, 300)
let('egg-face' + SUF, U(I(shell, capbox), tongue, I(chin_boss, capbox), hooks))
let('egg-crown' + SUF, D(U(capbox, groove, hook_win), shell))
let('egg-solid' + SUF, outer)
let('egg-bezels' + SUF, U(*[D(xcyl(3.0, 4.6, 4.6, XF - 5.0, s * EY, EZ), xcyl(1.2, 6.5, 6.5, XF - 3.7, s * EY, EZ)) for s in (1, -1)]))
let('egg-lenses' + SUF, U(*[I(sph(9.0, XF - 10.5, s * EY, EZ), box(XF - 4.0, s * EY - 6, EZ - 6, XF - 1.0, s * EY + 6, EZ + 6)) for s in (1, -1)]))
let('egg-cams' + SUF, U(*[box(XF - W - 20.0, s * EY - 15, EZ - 15, XF - W - 8.0, s * EY + 15, EZ + 15) for s in (1, -1)]))
let('el-ring' + SUF, D(zcyl(3.0, 28.0, 4.0, 0, 3.0), zcyl(3.0, 31.0, 4.0, 0, 3.0)))
print('\n'.join(L))
