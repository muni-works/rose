#!/usr/bin/env python3
"""skul tilt module as native loon (vcad only): the geometry tilt_module.py built, as [let]s on stdout.

  tilt_loon.py [DR [HL [SUFFIX]]] > tm.loon      DR drum radius, HL drum half-length
    mini: 24 23  (EduLite 05, 46 x 46 x 44)     full: 29.5 28  (RS00, Ø57 x 51)

Lets (each + SUFFIX): tm-base (drum + neck flare), tm-caps, tm-yoke, tm-chuk-top, tm-chuk-bot, tm-foot, tm-rx (chest
receiver). The pitch axis is y at z PZ = 17.5 + DR; skul sits at PZ + DR + 7.5 (printed as a comment)."""
import sys

DR = float(sys.argv[1]) if len(sys.argv) > 1 else 24.0
HL = float(sys.argv[2]) if len(sys.argv) > 2 else 23.0
SUF = sys.argv[3] if len(sys.argv) > 3 else ''
PZ, ET = 16.0 + DR + 1.5, 3.0
f = lambda v: f'{v:.3f}'
L = []
def let(n, e): L.append(f'[let {n}{SUF} {e}]'); return n + SUF
def T(x, y, z, e): return f'[translate {f(x)} {f(y)} {f(z)} {e}]'
def zc(h, r0, z, r1=None, x=0.0, y=0.0): return T(x, y, z, f'[cone {f(r0)} {f(r0 if r1 is None else r1)} {f(h)}]')
def yc(h, r, y0): return T(0, y0, PZ, f'[rotate -90 0 0 [cylinder {f(r)} {f(h)}]]')   # along +y from y0, on the pitch axis
def D(t, s): return f'[difference {t} {s}]'
def U(a, b): return f'[union {b} {a}]'
def H(*xs): return '[hull ' + ' '.join(xs) + ']'

drum = D(U(yc(1.0, DR - 7.5, HL - 0.8), yc(1.0, DR - 7.5, -HL - 0.2)), H(yc(2 * HL - 4, DR, -HL + 2), yc(2 * HL, DR - 2.0, -HL)))
neck = H(zc(2.0, 29.0, 16.0), zc(4.0, min(20.0, DR - 4.0), 21.0))
let('tm-base', U(drum, neck))
let('tm-caps', U(yc(0.8, DR - 7.7, HL - 0.8), yc(0.8, DR - 7.7, -HL)))
ears = U(yc(ET, 17.0, HL + 0.6), yc(ET, 17.0, -HL - 0.6 - ET))
top = U(zc(3.5, 26.0, PZ + DR), U(zc(3.5, 8.0, PZ + DR, y=HL + 0.6), zc(3.5, 8.0, PZ + DR, y=-HL - 0.6)))
# yoke (skin pass): a slim U-fork - two flat cheeks (the Ø34 ear discs hulled up to Ø16 pads) under a Ø(2HL+7) top
# disc that clears the turned drum skin by 0.5 (the old hulled saddle read as a cowl over the drum)
TZ = PZ + DR + 2.0
pad = lambda y0: T(0, y0, TZ - 6.5, f'[rotate -90 0 0 [cylinder 8 {f(ET)}]]')   # Ø16, tangent under the top disc
cheeks = U(H(yc(ET, 17.0, HL + 0.6), pad(HL + 0.6)), H(yc(ET, 17.0, -HL - 0.6 - ET), pad(-HL - 0.6 - ET)))
let('tm-yoke', U(cheeks, zc(1.5, HL + 0.6 + ET, TZ)))
let('tm-chuk-top', zc(4.0, 28.0, PZ + DR + 3.5))
let('tm-chuk-bot', zc(6.0, 31.0, 10.0))
let('tm-foot', D(zc(1.0, 31.5, 9.01), zc(10.0, 52.0, 0.0)))
let('tm-rx', zc(4.0, 36.0, 6.0))
# SKIN (Cam 2026-12-18: "a clean skin like the newest lymb designs") - lymb tube language (arm/skin_v10, LYMB_ID tube +
# FINISH): the drum turned in one piece, 1.5 standoff, 3 mm edge roundover, a 4 mm land carrying a 0.8 x 0.6 hairline
# ring 2 mm inside the edge, the face inside it dished 1 mm (the yoke ears sit in the dish); the neck is one turned
# form - the chuk plate coves up into a round post that disappears 6 mm inside the drum (no stacked pucks).
import math
P = lambda pts: '#[' + ' '.join(f'{f(a)} {f(b)}' for a, b in pts) + ']'
R, RE, LAND, D0, DD = DR + 1.5, 3.0, 4.0, 1.2, 1.0
Ri, RG, HY = R - RE - LAND, R - RE - 2.0, HL
arc = lambda yc, sg: [(R - RE + RE * math.cos(math.radians(t)), yc + sg * RE * math.sin(math.radians(t))) for t in (range(0, 91, 10) if sg > 0 else range(90, -1, -10))]
dish = [(r, D0 + DD * 0.5 * (1 + math.cos(math.pi * r / (Ri - 0.6)))) for r in [(Ri - 0.6) * k / 12 for k in range(13)]]
groove = [(RG - 0.4, 0.0), (RG - 0.4, 0.6), (RG + 0.4, 0.6), (RG + 0.4, 0.0)]
lo = [(r, -HY + z) for r, z in dish] + [(Ri, -HY)] + [(r, -HY + z) for r, z in groove]
hi = [(r, HY - z) for r, z in groove[::-1]] + [(Ri, HY)] + [(r, HY - z) for r, z in dish[::-1]]
prof = lo + arc(-HY + RE, -1) + arc(HY - RE, 1) + hi
let('tm-sk-drum', f'[revolve 0 0 {f(PZ)} 0 1 0 360 [sketch 0 0 {f(PZ)} 1 0 0 0 1 0 #[[polygon {P(prof)}]]]]')
RP = min(20.0, DR - 4.0); CV, CH = 31.0 - RP, PZ - DR + 6.0 - 15.0   # elliptical cove: 11 out, up to 6 inside the drum
neck = ([(0.0, 10.0), (30.0, 10.0), (31.0, 11.0)]
        + [(31.0 - CV * math.sin(math.radians(t)), 15.0 + CH - CH * math.cos(math.radians(t))) for t in range(0, 91, 6)]
        + [(0.0, PZ - DR + 6.0)])
let('tm-sk-neck', f'[revolve 0 0 0 0 0 1 360 [sketch 0 0 0 1 0 0 0 0 1 #[[polygon {P(neck)}]]]]')
print(f';; tilt module DR {DR} HL {HL}: PZ {PZ} skul_z {PZ + DR + 7.5}')
print('\n'.join(L))
