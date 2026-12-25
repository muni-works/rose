"""Three looks for gryp, as quick sketches on the same mechanism (gryp3.Gryp). A is the one developed in gryp3.py.

    uv run -q --with numpy --with manifold3d --with pillow python -P directions.py WORK   (VCAD_RENDER = a --photoreal vcad-render)

A "last joint"  : a soft black shell over the racks, the EduLite left out as a drum like the arm's joints, warm jaw pads.
B "pebble"      : one closed pebble, motor and all inside (the knub ball / skul shell idea). Seals the motor.
C "instrument"  : no shell. Black anodized plates grown into closed wings that hide the rack ends; bare blades.
"""
import math, os, subprocess, sys
import numpy   # before the path insert: this folder's numbers.py shadows the stdlib module numpy needs
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'shared', 'hand'))
import gryp3 as G
from gryp3 import *   # noqa
from manifold3d import Manifold


class Pebble(G.Gryp):
    def _body(s, d):
        e = lambda p, a, b, c: Manifold.sphere(1.0, 48).scale([a - d, b - d, c - d]).translate(list(p))
        zc = (s.ZB + s.ZD) / 2
        P = [e((sx * (s.HX - 30), 0, zc), 30, s.HY + 4, (s.ZD - s.ZB) / 2) for sx in (-1, 1)]
        P.append(e((0, s.Y_EL + 20, ZP), 30, 30, 30))
        return G.hull(P)

    def _skin(s):
        W = s.W
        shell = s._body(0.0) - s._body(W)
        shell -= G.mcyl((0, 0, s.ZD - 3.0), CHUK_R + 4, 20)
        xs = s.TRAVEL + TT + s.T + 1.5
        shell -= G.mbox(-xs, -s.FW / 2 - 1.0, s.ZB - 12, xs, s.FW / 2 + 1.0, s.ZB + 8)
        s.items = [it for it in s.items if it[0] != 'el05_cap']
        s.add('shell', shell, 'g_shell'); s.mass.append(('pebble shell', G.vol(shell) * RHO['pa12'], 'mesh volume'))
        for sg, side in ((-1, 'l'), (1, 'r')):
            X = lambda a: sg * a
            zk, zb = s.ZB - 4.0, s.ZF0 - 6.0
            jaw = G.hull([Manifold.sphere(1.0, 24).scale([5.0, s.FW / 2 + 2, 6]).translate([X(7.0), 0, zk - 6]),
                          Manifold.sphere(1.0, 24).scale([3.5, s.FW / 2 - 2, 5]).translate([X(5.0), 0, zb + 5])])
            jaw = jaw - G.mbox(X(0), -50, -200, X(-20), 50, 200)
            pad = G.mbox(X(0), -s.FW / 2 + 5, zb + 4, X(2.0), s.FW / 2 - 5, zb + 30)
            s.add('jaw_' + side, jaw - pad, 'g_shell', sg * s.q); s.add('pad_' + side, pad, 'g_warm', sg * s.q)
            s.mass.append(('jaw', G.vol(jaw) * RHO['pa12'], 'mesh volume'))


class Instrument(G.Gryp):
    def _skin(s):
        T, GY = s.T, s.GY
        h = (BH - Z0) / 2
        zc, xw = Z0 + h, s.HX - h
        keep = []
        for it in s.items:
            if it[0] in ('plate_l', 'plate_r'):
                y0 = -GY - T if it[0] == 'plate_l' else GY
                wing = U([box(-xw, y0, Z0, xw, y0 + T, BH), cyl(-xw, y0, zc, h, T, 'y'), cyl(xw, y0, zc, h, T, 'y')])
                cut = [cyl(0, y0 - 1, ZP, 17.5 if it[0] == 'plate_r' else 4.0, T + 2, 'y')]
                keep.append((it[0], 'loon', DIFF(wing, cut), 'g_plate', 0.0, None))
            else:
                keep.append(it)
        s.items = keep
        extra = 2 * ((2 * xw * 2 * h + math.pi * h * h) - s.BW * 2 * h) * T * RHO['alu'] / 1000.0
        s.mass.append(('winged side plates, extra over the short frame', extra, 'geometry'))
        for sg, side in ((-1, 'l'), (1, 'r')):
            pad = G.mbox(sg * 0, -s.FW / 2 + 4, s.ZF0 + 1, sg * TT, s.FW / 2 - 4, s.ZF0 + 30)
            s.add('pad_' + side, pad, 'g_warm', sg * s.q); s.mass.append(('pad', G.vol(pad) * RHO['tpu'], 'mesh volume'))


LOOKS = [('A-last-joint', G.Gryp), ('B-pebble', Pebble), ('C-instrument', Instrument)]
VIEWS = [('front', 40, 16), ('drum', -42, 16)]

if __name__ == '__main__':
    work = os.path.abspath(sys.argv[1]); os.makedirs(work, exist_ok=True)
    R = os.environ['VCAD_RENDER']
    from PIL import Image, ImageDraw
    tiles = []
    for name, cls in LOOKS:
        g = cls('gryp', 70.0, detail=False)
        fn = os.path.join(work, name + '.loon')
        open(fn, 'w').write(G.MATS + g.loon(work, tag=name, **G.FLIP))
        print('%s  %.0f g without the tool half' % (name, g.total()), flush=True)
        for v, az, el in VIEWS:
            png = os.path.join(work, '%s-%s.png' % (name, v))
            subprocess.run([R, fn, '--photoreal', '--spp', '96', '--backdrop', 'cyc', '--tonemap', 'neutral', '--vignette', '0.15', '--edge-radius', '0.4',
                            '--azimuth=%s' % az, '--elevation=%s' % el, '--size', '900x800', '--fill', '0.62', '--seed', '7', '-o', png],
                           check=True, timeout=540, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            tiles.append((name, png))
    sheet = Image.new('RGB', (1800, 2400), 'white')
    for i, (name, png) in enumerate(tiles):
        sheet.paste(Image.open(png).convert('RGB'), ((i % 2) * 900, (i // 2) * 800))
    sheet.save(os.path.join(work, 'directions.png')); print(os.path.join(work, 'directions.png'))
