"""gryp v4 "wrist": the EduLite stands inside the gripper's own wrist, coaxial with the tool axis (Cam, 2026-12-16:
"A, with B's integration ... integrating the actuator into the gripper's wrist").

Same drive parts as v3 / gen_gryp.py, turned 90 degrees: the stock m1 pinion sits on the tool axis and the two racks
lie flat either side of it (y = +R and y = -R), so one turn of the motor moves the jaws apart symmetrically.
Force, stroke, pinion radius, hub, spacer and chuk interface are unchanged. What you see:
  - a round Ø66 column (the chuk ring is Ø64) holding the motor, flowing into a low crossbar that hides the racks
  - two black anodized 6061 spines, flush in flats on the column: the frame, and the motor's heat path (gap pads)
  - a stack of flat laser-cut plates: bottom plate, rack layer between two POM backing bars, motor plate, top disc
  - each rack ends in a 1/4" carrier that drops through a notch in the bottom plate; a flat blade hangs from it, in a printed jaw with the warm pad

Frame: Z-up, mm, z = 0 is the bottom plate's underside, chuk on top, opening along X, tool axis = Z.

    uv run -q --with numpy --with manifold3d python -P gryp4.py --size gryp|mini --open MM --out DIR [--flip] [--bare]
"""
import argparse
import math
import os

import numpy   # noqa: before the path insert (this folder's numbers.py shadows the stdlib module numpy needs)
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gryp3 as G
from gryp3 import box, cyl, U, DIFF, mbox, mcyl, msph, hull, vol, RHO, MATS, FLIP, f, TT, NECK, CHUK_R, CHUK_T

GY = 25.0                            # spine inner half-gap (EduLite Ø46 + pads)
TUBE_T = 1.24                        # 2.5" x 0.049" 6061 tube (stock): the gryp column sleeve, Ø63.5 to match the chuk ring's Ø64
DECK_T = 1.6                         # 6061 deck ring on top of the sleeve
SIZES = {
    'gryp': dict(PL=35.0, BAR=99.0, W=1.6, SMALL=29.0, T=3.175, R=10.0, TRAVEL=50.0, RK=10.0, FW=20.0, JAW=43.0, RB=12.0, LITE=True,
                 SPW=22.0, RCOL=31.75, SLEEVE=True, TB=3.175),
    'mini': dict(PL=28.0, BAR=5.0, W=1.3, SMALL=8.0, T=2.0, R=8.0, TRAVEL=30.0, RK=8.0, FW=16.0, JAW=30.0, RB=11.0, LITE=True,
                 SPW=20.0, RCOL=31.75, SLEEVE=False, TB=3.175),
}


class Gryp4(G.Gryp):
    def __init__(self, size='gryp', opening=None, detail=True):
        self.size, self.detail = size, detail
        self.__dict__.update(SIZES[size])
        T = self.T
        self.RL = self.TRAVEL + 2 * self.R + 2
        self.q = self.TRAVEL if opening is None else min(max(opening / 2.0, 0.0), self.TRAVEL)
        self.z1 = T                              # rack layer
        self.z2 = T + self.RK + 0.4              # motor plate underside
        self.z3 = self.z2 + T
        self.zm = self.z3 + 7.0                  # EduLite output face (hub disc under it, as v2)
        self.ZT = self.zm + 44.0 + 1.2           # top disc underside
        self.ZD = self.ZT + T                    # deck
        self.zb0, self.zb1 = -13.0, self.z3 + self.W + 0.8      # crossbar shell, bottom / top
        self.CAR = 10.0                          # carrier length along the travel
        self.XB = TT + self.TB                   # blade outer face, closed (the rack's inner end and the carrier start here)
        self.HX = max(self.RL - self.XB, self.TRAVEL + self.XB + self.CAR) + 1.5 + self.W
        self.HY = GY + T + 0.3 + self.W
        self.zk = self.zb0 - 2.0                 # jaw top
        self.zflat = max(self.zb1, self.zb0 + 2 * self.RB + 0.5) + 21.5   # the spines show above the flare
        self.ZF0 = self.zk - self.JAW            # blade tip
        self.items, self.mass = [], []
        self._mech()
        self._skin()

    # Cam 2026-12-17 after the engineering screen (checks4.py): aluminium racks (keep the 6 N.m peak), a 6061 column sleeve as
    # heat sink on gryp, firmware keeps bare metal <= 60 C. Column Ø63.5 on both (stock tube; the chuk ring is Ø64). Blades
    # TB thick. LITE now on both sizes. gryp mini keeps a 3.8 N.m firmware peak cap: its r 8 pinion loads the 8 mm rack teeth
    # 25% harder than gryp's, and the cap keeps it under the 10% mass line (no wider racks).
    # LITE (gryp mini, Cam 2026-12-17 "slim the mini"): no shim ring. The top disc (Ø57, = NECK thick) stands proud of the
    # shell and is itself the 2 mm under the chuk tool plate that keeps the ring skirt (r 29.2-32) clear; the shell stops
    # at the disc underside. Spines end under a lid, with a tab up into the disc. EduLite on 4 standoffs, not a ring.
    # Plates windowed where nothing rides. Top disc bore Ø30.
    def neck(self):
        return 0.0 if self.LITE else NECK

    def zs(self):                                # shell top
        return self.ZT if self.LITE else self.ZD

    def zcol(self):                              # where the column starts (top of the flare)
        return max(self.zb1, self.zb0 + 2 * self.RB + 0.5) + 20.0

    def seat(self):
        return self.ZD + self.neck() + CHUK_T

    def _mech(s):
        T, R, RK, z1, z2, z3, zm = s.T, s.R, s.RK, s.z1, s.z2, s.z3, s.zm
        al = lambda mm3: mm3 * RHO['alu'] / 1000.0
        ya, yb = R + 1.2, R + RK - 2              # a carrier's span in y: the rack body's own width (rack side +y)
        xs0, xs1 = s.XB - 0.5, s.TRAVEL + s.XB + s.CAR + 1.0
        slots = [box(-xs1, ya - 0.5, -1, -xs0, yb + 0.5, T + 1), box(xs0, -yb - 0.5, -1, xs1, -ya + 0.5, T + 1)]   # narrow notches: the plate stays one piece
        PW = GY + T
        bar_t = min(GY - (yb + 0.3), s.BAR)
        win = lambda z0, xc: []
        a_w = lambda xc: 0.0
        if s.LITE:      # windows where nothing rides: the outer corners past the bars and spines, and the centre past the pinion
            yo, xo = yb + 0.3 + bar_t + 1.0, s.SPW / 2 + 3.0
            def win(z0, xc):
                w = [box(sx * xo, sy * yo, z0 - 1, sx * (s.PL + 1), sy * (PW + 1), z0 + T + 1) for sx in (-1, 1) for sy in (-1, 1)]
                return w + [box(sx * xc, -(R - 3), z0 - 1, sx * (s.PL - 3), R - 3, z0 + T + 1) for sx in (-1, 1)]
            a_w = lambda xc: 4 * (s.PL - xo) * (PW - yo) + 2 * (s.PL - 3 - xc) * 2 * (R - 3)
        s.add('plate_bottom', DIFF(box(-s.PL, -PW, 0, s.PL, PW, T), slots + [cyl(0, 0, -1, 8, T + 2)] + win(0, 13.0)), 'g_plate')
        a_b = 2 * s.PL * 2 * PW - 2 * (s.PL - xs0) * (yb - ya + 1) - math.pi * 64 - a_w(13.0)
        s.add('plate_motor', DIFF(box(-s.PL, -PW, z2, s.PL, PW, z3), [cyl(0, 0, z2 - 1, 17.5, T + 2)] + win(z2, 19.0)), 'g_plate')
        a_m = 2 * s.PL * 2 * PW - math.pi * 17.5 ** 2 - a_w(19.0)
        if s.LITE:      # spines end under the shell's lid; a tab (inside r 29) runs up into a slot in the top disc
            ztop = s.ZT - (DECK_T if s.SLEEVE else s.W) - 0.2
            tab = min(8.0, math.sqrt(28.4 ** 2 - (GY + T) ** 2))          # the tab stays inside the Ø57 disc and r 29
            for sy, nm in ((-1, 'spine_a'), (1, 'spine_b')):
                s.add(nm, U([box(-s.SPW / 2, sy * GY, 0, s.SPW / 2, sy * (GY + T), ztop), box(-tab, sy * GY, ztop - 1, tab, sy * (GY + T), s.ZD)]), 'g_drum')
            a_s = 2 * (s.SPW * ztop + 2 * tab * (s.ZD - ztop))
            rt, rh = 28.5, 15.0
        else:
            for sy, nm in ((-1, 'spine_a'), (1, 'spine_b')):
                s.add(nm, box(-s.SPW / 2, sy * GY, 0, s.SPW / 2, sy * (GY + T), s.ZD), 'g_drum')
            a_s = 2 * s.SPW * s.ZD
            rt, rh = s.RCOL - s.W - 0.3, 6.0
        s.add('plate_top', DIFF(cyl(0, 0, s.ZT, rt, T), [cyl(0, 0, s.ZT - 1, rh, T + 2)]), 'g_plate')
        if s.SLEEVE:    # the column: 6061 tube, black anodized, padded to the spines (heat sink); a 6061 deck ring closes its top
            zc, zt = s.zcol(), s.ZT - DECK_T
            s.add('sleeve', DIFF(cyl(0, 0, zc, s.RCOL, zt - zc), [cyl(0, 0, zc - 1, s.RCOL - TUBE_T, zt - zc + 2)]), 'g_drum')
            s.add('deck_ring', DIFF(cyl(0, 0, zt, s.RCOL, DECK_T), [cyl(0, 0, zt - 1, 25.0, DECK_T + 2)]), 'g_drum')
            s.mass += [('column sleeve, 2.5" x 0.049" 6061 tube, %.0f long, black anodized' % (zt - zc),
                        al(math.pi * (s.RCOL ** 2 - (s.RCOL - TUBE_T) ** 2) * (zt - zc)), 'geometry'),
                       ('deck ring Ø%.1f/Ø50 x %g, 6061' % (2 * s.RCOL, DECK_T), al(math.pi * (s.RCOL ** 2 - 625) * DECK_T), 'geometry'),
                       ('gap pads, spines to sleeve', 3.0, 'est')]
        a_t = math.pi * (rt ** 2 - rh ** 2)
        s.mass += [('bottom plate + motor plate, %.0f x %.0f, black anodized' % (2 * s.PL, 2 * PW), al((a_b + a_m) * T), 'geometry'),
                   ('2x spine %g x %.0f (frame + heat path), black anodized' % (s.SPW, s.ZD), al(a_s * T), 'geometry'),
                   ('top disc Ø%.0f/Ø%.0f (the visible deck)' % (2 * rt, 2 * rh), al(a_t * T), 'geometry')]
        # mini: a 5 mm strip on tabs from the plates, not a full block
        for sy, nm in ((-1, 'bar_a'), (1, 'bar_b')):                 # POM backing bars: each rack runs between the pinion and one
            s.add(nm, box(-s.PL, sy * (yb + 0.3), z1, s.PL, sy * (yb + 0.3 + bar_t), z2), 'g_pom')
        s.mass.append(('2x POM backing bar %.0f x %.1f x %.1f' % (2 * s.PL, bar_t, z2 - z1), 2 * 2 * s.PL * bar_t * (z2 - z1) * RHO['pom'] / 1000.0, 'geometry'))
        if not s.LITE:
            s.add('chuk_neck', DIFF(cyl(0, 0, s.ZD, CHUK_R, NECK), [cyl(0, 0, s.ZD - 1, 15, NECK + 2)]), 'g_plate')
        s.add('chuk_tool_plate', cyl(0, 0, s.ZD + s.neck(), CHUK_R, CHUK_T), 'g_plate')
        if not s.LITE:
            s.mass.append(('shim ring Ø52/Ø30 x %g under the chuk tool plate (ring skirt clearance)' % NECK, al(math.pi * (CHUK_R ** 2 - 225) * NECK), 'geometry'))
        s.add('hub', cyl(0, 0, zm - 6.2, 16, 6), 'g_plate')
        if s.LITE:      # 4 standoffs on 4 of the EduLite's 8x M3 on Ø41.5 (gen_gryp.py), in place of the ring
            sd = [cyl(20.75 * math.cos(math.radians(45 + 90 * k)), 20.75 * math.sin(math.radians(45 + 90 * k)), z3, 3.5, 7) for k in range(4)]
            s.add('el05_spacer', U(sd), 'g_drum')
            a_sp = 4 * math.pi * (3.5 ** 2 - 1.6 ** 2) * 7
        else:
            s.add('el05_spacer', DIFF(cyl(0, 0, z3, 23, 7), [cyl(0, 0, z3 - 1, 17.5, 9)]), 'g_drum')
        s.add('el05', U([cyl(0, 0, zm + 3, 23, 41), cyl(0, 0, zm, 12, 3)]), 'g_drum')
        s.add('el05_conn', box(22, -8, zm + 13, 27, 8, zm + 33), 'g_drum')
        s.add('bearing_688', DIFF(cyl(0, 0, -1.8, 8, 5), [cyl(0, 0, -2.8, 4, 7)]), 'g_steel')
        s.mass += [('EduLite 05', 242.0, 'sheet'), ('hub disc Ø32x6, 6061', 13.0, 'gen_gryp numbers'),
                   ('4x standoff Ø7/Ø3.2 x 7, 6061' if s.LITE else 'spacer ring Ø46/Ø35x7, 6061', al(a_sp) if s.LITE else 13.0, 'geometry' if s.LITE else 'gen_gryp numbers'),
                   ('thermal gap pads, EduLite can to both spines', 4.0, 'est')]
        pin = [cyl(0, 0, z1 + 0.2, R - 1, RK), cyl(0, 0, -1.0, 4, zm - 0.5 + 1.0)]
        if s.detail:
            for k in range(int(round(2 * R))):
                pin.append('[rotate 0 0 %s %s]' % (f(360.0 * k / round(2 * R)), box(R - 1.2, -0.7, z1 + 0.2, R + 1, 0.7, z1 + 0.2 + RK)))
        s.add('pinion', U(pin), 'g_steel', rot=('z', math.degrees(s.q / R)))
        s.mass += [('steel m1 %dT pinion + Ø8 shaft' % round(2 * R), 22.0 if R == 10 else 12.0, 'est'), ('688ZZ', 3.0, 'est')]
        a_f = a_c = 0.0
        for sg, sy, side in ((-1, 1, 'l'), (1, -1, 'r')):
            dx = sg * s.q
            x0, x1 = sg * s.XB, sg * s.XB - sg * s.RL
            g = [box(x0, sy * (R + 1), z1 + 0.2, x1, sy * yb, z1 + 0.2 + RK)]
            if s.detail:
                xx = min(x0, x1) + 2
                while xx < max(x0, x1) - 2:
                    g.append(box(xx, sy * (R - 1), z1 + 0.2, xx + 1.4, sy * (R + 1), z1 + 0.2 + RK)); xx += math.pi
            else:
                g.append(box(x0, sy * (R - 1), z1 + 0.2, x1, sy * (R + 1), z1 + 0.2 + RK))
            s.add('rack_' + side, U(g), 'g_plate', dx)
            # carrier: 1/4" 6061, flat in the x-z plane, bolted to the rack's end, down through the plate's notch.
            # It is long along the travel, so the grip moment goes through a deep section, and it stays outside the pinion when closed.
            zc0 = s.zb0 + 3.0
            s.add('carrier_' + side, box(x0, sy * ya, zc0, x0 + sg * s.CAR, sy * yb, z2 - 0.3), 'g_plate', dx)
            a_c += s.CAR * (z2 - 0.3 - zc0)
            # blade: flat in the y-z plane, under the bottom plate (clear of the bearing), screwed to the carrier's inner end face
            h, zt = s.FW / 2, -2.5
            pts = [(-h, zt), (yb, zt), (yb, zc0 + 2.0), (h, zc0 - 1.0), (h, s.zk), (h - 4, s.ZF0), (-h + 4, s.ZF0), (-h, s.zk)]
            pts = [(sy * y, z) for y, z in pts]
            if sy < 0:
                pts = pts[::-1]
            segs = ' '.join('[line %s %s %s %s]' % (f(a[0]), f(a[1]), f(b[0]), f(b[1])) for a, b in zip(pts, pts[1:] + pts[:1]))
            s.add('finger_' + side, '[extrude %s 0 0 [sketch %s 0 0  0 1 0  0 0 1  #[%s]]]' % (f(s.TB), f(min(sg * TT, sg * s.XB)), segs), 'g_plate', dx)
            a_f += (yb + h) * (zt - zc0 - 2) + (yb + 3 * h) / 2 * 3 + 2 * h * (zc0 - 1 - s.zk) + (2 * h - 4) * (s.zk - s.ZF0)
        s.mass += [('2x m1 rack %gx%gx%g, 6061 hard anodized' % (RK, RK, s.RL), al(2 * RK * RK * s.RL), 'geometry'),
                   ('2x finger blade, flat, %.2f 6061, black anodized' % s.TB, al(a_f * s.TB), 'geometry'),
                   ('2x rack carrier, 1/4" 6061, %.0f long' % s.CAR, al(a_c * (yb - ya)), 'geometry'),
                   ('magnets + dowels + fasteners' + (' + palm camera' if s.size == 'gryp' else ' (no camera)'), s.SMALL, 'gen_gryp numbers')]

    def _body(s, d):
        rb = s.RB - d
        bar = lambda hx, z0, z1: [msph((sx * (hx - s.RB), sy * (s.HY - s.RB), z), rb) for sx in (-1, 1) for sy in (-1, 1) for z in (z0 + s.RB, z1 - s.RB)]
        zlo, zhi = s.zb0, max(s.zb1, s.zb0 + 2 * s.RB + 0.5)
        ztop = s.zs() - (d if s.LITE else 0.0)                                    # LITE: closed lid at the top
        flare = hull([mcyl((0, 0, zhi + 20.0), s.RCOL - d, 1.0, seg=96)] + bar(s.HX * 0.80, zlo, zhi))
        if s.SLEEVE:    # the shell stops at the flare top; the aluminium sleeve is the column
            return hull(bar(s.HX, zlo, zhi)) + flare
        col = mcyl((0, 0, zhi + 20.0), s.RCOL - d, ztop - zhi - 20.0, seg=96)       # starts where the flare tops out: nothing pokes through the bar
        return hull(bar(s.HX, zlo, zhi)) + col + flare

    def _skin(s):
        T, W = s.T, s.W
        shell = s._body(0.0) - s._body(W)
        if s.SLEEVE:
            shell -= mcyl((0, 0, s.zcol() - 0.5), s.RCOL - W, 5, seg=96)                          # open into the sleeve
        elif s.LITE:
            shell -= mcyl((0, 0, s.ZT - W - 1), 25.0, W + 2, seg=96)                              # lid opening; the top disc sits on the lid
        else:
            shell -= mcyl((0, 0, s.ZT - 0.5), s.RCOL - W, 20, seg=96)                            # the top disc sits flush in the deck
        if not s.SLEEVE:
            for sy in (-1, 1):                                                                   # flats: the spines show, flush
                shell -= mbox(-s.SPW / 2 - 0.2, sy * (GY - 0.2), s.zflat, s.SPW / 2 + 0.2, sy * 60, (s.ZT - W - 0.2) if s.LITE else s.ZD + 5)
        xs = s.TRAVEL + s.XB + 1.5
        shell -= mbox(-xs, -s.FW / 2 - 1.0, s.zb0 - 1, xs, s.FW / 2 + 1.0, s.zb0 + W + 1)        # jaw slot
        if s.size == 'gryp':
            shell -= mcyl((0, -21.5, s.zb0 - 1), 3.5, W + 2)          # 8 mm camera module: clear of the blades when closed
            s.add('cam_lens', cyl(0, -21.5, s.zb0 + 0.3, 3.2, 1.5), 'g_lens')
        big = 500.0
        for nm, half in (('shell_a', mbox(-big, -big, -big, big, -0.2, big)), ('shell_b', mbox(-big, 0.2, -big, big, big, big))):
            h = shell ^ half
            s.add(nm, h, 'g_shell')
            s.mass.append(('%s, PA12 MJF, %.1f mm wall' % (nm, W), vol(h) * RHO['pa12'], 'mesh volume'))
        s.mass.append(('shell screws + inserts', 4.0 if s.size == 'gryp' else 3.0, 'est'))
        for sg, side in ((-1, 'l'), (1, 'r')):
            dx = sg * s.q
            X = lambda a: sg * a
            zk, zb, r = s.zk, s.ZF0 - 6.0, 2.5
            xo, xi = s.XB + 2.2, 1.5
            P = [msph((X(a), sy * (hw - r), z), r, 16)
                 for z, hw, a0, a1 in ((zk - r, s.FW / 2 + 2.2, xi + r, xo - r), (s.ZF0, s.FW / 2 - 1.8, xi + r, xo - r), (zb + r, s.FW / 2 - 3.0, xi + r, TT + 1.0))
                 for a in (a0, a1) for sy in (-1, 1)]
            jaw = hull(P)
            pk = lambda z, hw: mbox(X(TT - 0.15), -hw, z - 0.2, X(s.XB + 0.15), hw, z)
            jaw -= hull([pk(zk + 1, s.FW / 2 + 0.2), pk(zk, s.FW / 2 + 0.2), pk(s.ZF0, s.FW / 2 - 3.8)])
            pz0, pz1, ph = zb + 3.0, min(zb + 33.0, zk - 6.0), s.FW / 2 - 4.0
            pad = mbox(X(0), -ph, pz0, X(xi + 0.6), ph, pz1)
            jaw -= pad
            s.add('jaw_' + side, jaw, 'g_shell', dx); s.add('pad_' + side, pad, 'g_warm', dx)
            s.mass.append(('jaw_%s, PA12 MJF' % side, vol(jaw) * RHO['pa12'], 'mesh volume'))
            s.mass.append(('pad_%s, TPU 95A' % side, vol(pad) * RHO['tpu'], 'mesh volume'))


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('--size', default='gryp', choices=list(SIZES)); ap.add_argument('--open', type=float, default=None)
    ap.add_argument('--out', default='.'); ap.add_argument('--flip', action='store_true'); ap.add_argument('--bare', action='store_true')
    A = ap.parse_args()
    g = Gryp4(A.size, A.open)
    os.makedirs(A.out, exist_ok=True)
    src = MATS + g.loon(A.out, prefix='h', tag=A.size + '4', skip=('shell_a', 'shell_b') if A.bare else (), **(FLIP if A.flip else {}))
    fn = os.path.join(A.out, A.size + '4.loon')
    open(fn, 'w').write(src)
    print(fn)
    for line, grams, how in g.mass:
        print('  %-70s %6.1f g  (%s)' % (line, grams, how))
    print('  %-70s %6.1f g   (%.0f with the tool half)' % ('TOTAL without the chuk tool half', g.total(), g.total() + 34))
