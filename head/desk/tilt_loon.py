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
saddle = f'[intersection {D(yc(2 * HL + 1.2, DR + 1.0, -HL - 0.6), H(ears, top))} {T(-100, -100, PZ - 2, "[cube 200 200 200]")}]'
let('tm-yoke', U(saddle, ears))
let('tm-chuk-top', zc(4.0, 28.0, PZ + DR + 3.5))
let('tm-chuk-bot', zc(6.0, 31.0, 10.0))
let('tm-foot', D(zc(1.0, 31.5, 9.01), zc(10.0, 52.0, 0.0)))
let('tm-rx', zc(4.0, 36.0, 6.0))
print(f';; tilt module DR {DR} HL {HL}: PZ {PZ} skul_z {PZ + DR + 7.5}')
print('\n'.join(L))
