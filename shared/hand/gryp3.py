"""gryp v3 "last joint": the look pass on gryp (gen_gryp.py, v2 made buildable) and the first drawn gryp mini.

Same drive as gen_gryp.py (EduLite 05 on a hub, stock m1 pinion, two POM racks on guide bars, chuk tool plate on
plate_top). What changes is what you see:
  - a two-half PA12 (MJF) shell, wide enough to swallow the racks at every opening, split on the y = 0 plane
  - the frame is cut short (z 30..90, was 0..90) and the palm plate is gone: the shell is the palm
  - every plate is black anodized; plate_top is the visible top deck, flush in the shell
  - the EduLite stays in the air as a black drum with a 5052 end cap (thermal pad), like the arm's joints
  - fingers are laser-cut tapered blades inside printed PA12 jaws with a warm TPU pad on the grip face
  - the chuk tool plate grows a 2 mm neck so the bayonet ring's skirt clears plate_top

Frame as gen_gryp.py: Z-up, mm, tools hang -Z, opening along X, EduLite axis +Y, chuk on top.

    uv run -q --with numpy --with manifold3d python gryp3.py --size gryp|mini --open MM --out DIR [--flip] [--bare]

writes DIR/<size>.loon (flat let/root, posed) + the skin STLs beside it. Import build() for scenes and masses.
"""
import argparse
import hashlib
import math
import os

import numpy as np
from manifold3d import Manifold, Mesh

RHO = dict(alu=2.70, pa12=1.01, pom=1.41, steel=7.85, tpu=1.20)
BH, ZP, Z0, TT = 90.0, 55.0, 30.0, 6.0      # frame top, pinion axis, frame bottom (v2: 0), finger offset from the contact plane
NECK = 2.0         # Ø52 neck under the chuk tool plate (ring skirt hangs 1.5 below the plate)
CHUK_R, CHUK_T = 26.0, 5.0
SIZES = {
    #            plate  pinion  body w  half gap  stroke/side  rack section  finger len / width  shell corner
    'gryp': dict(W=1.6, SMALL=29.0, T=3.175, R=10.0, BW=70.0, GY=25.0, TRAVEL=50.0, RK=10.0, FL=80.0, FW=20.0, RC=15.0),
    'mini': dict(W=1.2, SMALL=8.0, T=2.0, R=8.0, BW=56.0, GY=20.0, TRAVEL=30.0, RK=8.0, FL=62.0, FW=16.0, RC=12.0),
}
# colourway follows the lymb (V10.8 §5): GRYP_CW / LYMB_CW = black | white. white: shell + jaws #ECECE9 like the
# links; plates, drum and chuk stay black like the joints. the pad accent is unchanged.
CW = os.environ.get('GRYP_CW', os.environ.get('LYMB_CW', 'black'))
SHELL = '0.925 0.925 0.914 0.0 0.45' if CW == 'white' else '0.071 0.071 0.075 0.0 0.55'
MATS = '\n'.join([
    '[material "g_shell" %s]' % SHELL,                     # PA12 satin: black dyed, or white (SLS PA12 natural / dyed white)
    '[material "g_plate" 0.02 0.02 0.022 0.8 0.35]',       # 6061 / 5052, black anodized
    '[material "g_drum" 0.071 0.071 0.075 0.6 0.40]',      # EduLite can + end cap: the arm's drum finish
    '[material "g_warm" 0.95 0.33 0.045 0.0 0.50]',        # pilot-light amber TPU: the one accent
    '[material "g_steel" 0.30 0.30 0.34 0.9 0.35]',
    '[material "g_pom" 0.05 0.05 0.055 0.0 0.5]',          # black POM racks
    '[material "g_lens" 0.01 0.01 0.012 0.2 0.05]',
]) + '\n'

f = lambda v: ('%.3f' % v).rstrip('0').rstrip('.')


def box(x0, y0, z0, x1, y1, z1):
    return '[translate %s %s %s [cube %s %s %s]]' % (f(min(x0, x1)), f(min(y0, y1)), f(min(z0, z1)), f(abs(x1 - x0)), f(abs(y1 - y0)), f(abs(z1 - z0)))


def cyl(x, y, z, r, h, ax='z'):   # base centre (x,y,z), extends +h along ax
    rot = {'z': '', 'x': '[rotate 0 90 0 %s]', 'y': '[rotate -90 0 0 %s]'}[ax]
    c = '[cylinder %s %s]' % (f(r), f(h))
    return '[translate %s %s %s %s]' % (f(x), f(y), f(z), rot % c if rot else c)


def U(items):
    s = items[-1]
    for it in reversed(items[:-1]):
        s = '[union %s %s]' % (it, s)
    return s


def DIFF(body, cutters):   # NB loon [difference A B] evaluates as B - A
    return '[difference %s %s]' % (U(cutters), body)


# ---------------------------------------------------------------- mesh helpers (skin parts)
def mbox(x0, y0, z0, x1, y1, z1):
    return Manifold.cube([abs(x1 - x0), abs(y1 - y0), abs(z1 - z0)]).translate([min(x0, x1), min(y0, y1), min(z0, z1)])


def mcyl(p, r, h, ax='z', seg=64):
    c = Manifold.cylinder(h, r, r, seg)
    if ax == 'y':
        c = c.rotate([-90, 0, 0])
    elif ax == 'x':
        c = c.rotate([0, 90, 0])
    return c.translate(list(p))


def msph(p, r, seg=40):
    return Manifold.sphere(r, seg).translate(list(p))


def hull(ms):
    return Manifold.batch_hull(ms)


def vol(m):
    return m.volume() / 1000.0     # cm3


# ---------------------------------------------------------------- the design
class Gryp:
    def __init__(self, size='gryp', opening=None, detail=True):
        self.size, self.detail = size, detail
        self.__dict__.update(SIZES[size])
        W = self.W
        self.RL = self.TRAVEL + 2 * self.R + 2
        self.q = (self.TRAVEL if opening is None else min(max(opening / 2.0, 0.0), self.TRAVEL))
        self.ZF1 = ZP
        self.ZF0 = ZP - self.FL
        self.Y_EL = self.GY + self.T + 7.0                         # EduLite output face
        self.zr_top = ZP + self.R + 1 + (self.RK - 3)              # top of the upper rack's body
        self.HX = self.RL - (TT + self.T) + 2.2 + W                # shell half width: the closed racks' far ends + clearance
        self.HY = self.GY + self.T + 1.0 + W
        rin, dy = self.RC - W, self.GY + self.T + 0.5 - (self.HY - self.RC)
        self.ZB = Z0 - 0.5 - self.RC + math.sqrt(rin * rin - dy * dy)   # shell bottom: the soft lower edge just clears the side plates' corners
        self.ZS = max(self.zr_top + self.T + 7.8, 80.0)            # top of the wide body (shoulders rise from here to the deck)
        self.ZD = BH + self.T                                      # top deck = plate_top's top face
        self.items = []      # (name, kind 'loon'|'mesh', payload, material, dx)
        self.mass = []       # (line, grams, how)
        self._mech()
        self._skin()

    def add(self, name, payload, mat, dx=0.0, rot=None):
        kind = 'loon' if isinstance(payload, str) else 'mesh'
        self.items.append((name, kind, payload, mat, dx, rot))

    # ------------------------------------------------------------ mechanism (loon primitives), black
    def _mech(s):
        T, R, BW, GY, RK = s.T, s.R, s.BW, s.GY, s.RK
        al = lambda mm3: mm3 * RHO['alu'] / 1000.0
        # side plates, z Z0..BH (v2: 0..BH); plate_l keeps the split window round the 688ZZ boss
        win = [box(-BW / 2 + 15, -GY - T - 1, 38, -11, -GY + 1, 75), box(11, -GY - T - 1, 38, BW / 2 - 15, -GY + 1, 75)]
        s.add('plate_l', DIFF(box(-BW / 2, -GY - T, Z0, BW / 2, -GY, BH), win), 'g_plate')
        a_l = BW * (BH - Z0) - 2 * (BW / 2 - 26) * 37
        s.add('plate_r', DIFF(box(-BW / 2, GY, Z0, BW / 2, GY + T, BH), [cyl(0, GY - 1, ZP, 17.5, T + 2, 'y')]), 'g_plate')
        a_r = BW * (BH - Z0) - math.pi * 17.5 ** 2
        s.add('plate_top', DIFF(box(-BW / 2, -GY - T, BH, BW / 2, GY + T, BH + T), [cyl(0, 0, BH - 1, 6, T + 2)]), 'g_plate')
        a_t = BW * 2 * (GY + T) - math.pi * 36
        a_g = 0.0
        for sg, nm in ((-1, 'guide_top'), (1, 'guide_bot')):       # guide bar behind each rack, POM rub strip on it
            z = s.zr_top if sg < 0 else ZP - R - 1 - (RK - 3) - T
            s.add(nm, DIFF(box(-BW / 2, -GY, z, BW / 2, GY, z + T), [box(-BW / 2 + 5, -GY + 7, z - 1, BW / 2 - 5, GY - 7, z + T + 1)]), 'g_plate')
            a_g += BW * 2 * GY - (BW - 10) * (2 * GY - 14)
        s.mass += [('plate_l + plate_r, z %g..%g, black anodized' % (Z0, BH), al((a_l + a_r) * T), 'geometry'),
                   ('plate_top (the visible deck)', al(a_t * T), 'geometry'),
                   ('2x guide bar frame + POM rub strips', al(a_g * T) + 3.0, 'geometry + est')]
        # chuk tool plate + neck (the plate itself is gen_chuk's; this is its envelope)
        s.add('chuk_neck', DIFF(cyl(0, 0, BH + T, CHUK_R, NECK), [cyl(0, 0, BH + T - 1, 15, NECK + 2)]), 'g_plate')
        s.add('chuk_tool_plate', cyl(0, 0, BH + T + NECK, CHUK_R, CHUK_T), 'g_plate')
        s.mass.append(('shim ring Ø52/Ø30 x %g under the chuk tool plate (ring skirt clearance)' % NECK, al(math.pi * (CHUK_R ** 2 - 15 ** 2) * NECK), 'geometry'))
        # drive
        s.add('hub', cyl(0, s.Y_EL - 6.2, ZP, 16, 6, 'y'), 'g_plate')
        s.add('el05_spacer', DIFF(cyl(0, GY + T, ZP, 23, 7, 'y'), [cyl(0, GY + T - 1, ZP, 17.5, 9, 'y')]), 'g_drum')
        s.add('bearing_688', DIFF(cyl(0, -GY - T, ZP, 8, 5, 'y'), [cyl(0, -GY - T - 1, ZP, 4, 7, 'y')]), 'g_steel')
        y0 = s.Y_EL                                               # EduLite 05: Ø46 x 44 (manual 1.1), connector block clocked up
        s.add('el05', U([cyl(0, y0 + 3, ZP, 23, 41, 'y'), cyl(0, y0, ZP, 12, 3, 'y')]), 'g_drum')
        s.add('el05_conn', box(-8, y0 + 13, ZP + 22, 8, y0 + 33, ZP + 27), 'g_drum')
        s.add('el05_cap', cyl(0, y0 + 44, ZP, 24.0, 1.0, 'y'), 'g_drum')      # 5052 end cap on a thermal pad
        s.mass += [('EduLite 05', 242.0, 'sheet'),
                   ('hub disc Ø32x6 + spacer ring Ø46/Ø35x7, 6061', 26.0, 'gen_gryp numbers'),
                   ('EduLite end cap Ø48 x 1.0, 5052 + pad', al(math.pi * 24 ** 2 * 1.0) + 1.0, 'geometry + est')]
        fw = RK                                                    # pinion face = rack width
        pin = [cyl(0, -fw / 2, 0, R - 1, fw, 'y'), cyl(0, -GY - T + 1, 0, 4, s.Y_EL - 0.5 + GY + T - 1, 'y')]
        if s.detail:
            for k in range(int(round(2 * R))):
                pin.append('[rotate 0 %s 0 %s]' % (f(360.0 * k / round(2 * R)), box(-0.7, -fw / 2, R - 1.2, 0.7, fw / 2, R + 1)))
        s.add('pinion', U(pin), 'g_steel', rot=(0, ZP, -math.degrees(s.q / R)))
        s.mass += [('steel m1 %dT pinion + Ø8 shaft' % round(2 * R), 22.0 if R == 10 else 12.0, 'est'), ('688ZZ', 3.0, 'est')]
        # racks + fingers
        for sg, side in ((-1, 'l'), (1, 'r')):
            dx = sg * s.q
            x0 = sg * (TT + T)
            x1 = x0 - sg * s.RL
            if sg < 0:
                zt0, zt1, zb0, zb1 = ZP + R - 1, ZP + R + 1, ZP + R + 1, s.zr_top
            else:
                zt0, zt1, zb0, zb1 = ZP - R - 1, ZP - R + 1, ZP - R - 1 - (RK - 3), ZP - R - 1
            g = [box(x0, -RK / 2, zb0, x1, RK / 2, zb1)]
            if s.detail:
                xx = min(x0, x1) + 2
                while xx < max(x0, x1) - 2:
                    g.append(box(xx, -RK / 2, zt0, xx + 1.4, RK / 2, zt1)); xx += math.pi
            else:
                g.append(box(x0, -RK / 2, zt0, x1, RK / 2, zt1))
            g.append(box(x0, -s.FW / 2, s.ZF1 - 3, x0 - sg * 6, s.FW / 2, zb1) if sg < 0 else box(x0, -s.FW / 2, zb0, x0 - sg * 6, s.FW / 2, s.ZF1))
            s.add('rack_' + side, U(g), 'g_pom', dx)
            # finger: laser-cut blade, FW wide down to the shell, tapering to FW-8 at the tip (sketch on the x = const plane)
            xa, xb = sg * TT, sg * (TT + T)
            zk = s.ZB - 2.0
            pts = [(-s.FW / 2, s.ZF1), (s.FW / 2, s.ZF1), (s.FW / 2, zk), (s.FW / 2 - 4, s.ZF0), (-s.FW / 2 + 4, s.ZF0), (-s.FW / 2, zk)]
            segs = ' '.join('[line %s %s %s %s]' % (f(a[0]), f(a[1]), f(b[0]), f(b[1])) for a, b in zip(pts, pts[1:] + pts[:1]))
            s.add('finger_' + side, '[extrude %s 0 0 [sketch %s 0 0  0 1 0  0 0 1  #[%s]]]' % (f(T), f(min(xa, xb)), segs), 'g_plate', dx)
            zc = s.ZF0 + 10                                        # tip socket (v2): 2 dowels + magnet, now inside the jaw
            for k, dz in ((1, -6), (2, 6)):
                s.add('dowel_%s%d' % (side, k), cyl(min(sg * (TT - 2), sg * (TT + T)), 0, zc + dz, 2, T + 2, 'x'), 'g_steel', dx)
        a_f = s.FW * (s.ZF1 - (s.ZB - 2)) + (s.FW - 4) * (s.ZB - 2 - s.ZF0)
        s.mass += [('2x POM m1 rack %gx%gx%g' % (RK, RK, s.RL), 20.0 if RK == 10 else 9.0, 'gen_gryp numbers'),
                   ('2x finger blade, tapered, black anodized', al(2 * a_f * T), 'geometry'),
                   ('magnets + dowels + fasteners' + (' + palm camera' if s.size == 'gryp' else ' (no camera)'), s.SMALL, 'gen_gryp numbers')]

    # ------------------------------------------------------------ skin (meshes): shell halves, jaws, pads
    def _body(s, d):
        """outer hull, shrunk by d (the cavity is the same hull at d = W)."""
        W = s.W
        rc = s.RC - d
        cx, cy = s.HX - s.RC, s.HY - s.RC
        P = [msph((sx * cx, sy * cy, z), rc) for sx in (-1, 1) for sy in (-1, 1) for z in (s.ZB + s.RC, s.ZS - s.RC)]
        dx, dy, r = s.BW / 2 + 0.3 + W - 4.0, s.HY - 4.0, 4.0 - d       # top deck: a rounded rectangle round plate_top
        P += [mcyl((sx * dx, sy * dy, s.ZD - 3.0), r, 3.0, seg=24) for sx in (-1, 1) for sy in (-1, 1)]
        return hull(P)

    def _skin(s):
        T, GY, W = s.T, s.GY, s.W
        outer = s._body(0.0)
        outer += mcyl((0, -s.HY - 1.0, ZP), 23.0, 3.0, 'y')            # -Y face: a raised disc, the drum's other end
        y0 = s.Y_EL                                                    # saddle: covers the EduLite's connector block, carries its lead to the deck
        sad = hull([msph((sx * 7.5, y, z), 3.0, 16) for sx in (-1, 1) for y in (s.HY - 4, y0 + 33) for z in (ZP + 21, ZP + 26.5)])
        sad -= mcyl((0, 0, ZP), 23.3, 200, 'y')
        sad -= mbox(-8.4, y0 + 12.6, ZP + 15, 8.4, y0 + 33.4, ZP + 27.4)
        shell = (outer - s._body(W)) + (sad - s._body(W))
        shell -= mbox(-s.BW / 2 - 0.3, -GY - T - 0.3, BH - 1.0, s.BW / 2 + 0.3, GY + T + 0.3, s.ZD + 2)   # plate_top sits flush in the deck
        shell -= mcyl((0, 0, ZP), 23.6, s.HY + 5, 'y')                 # the EduLite passes through the +Y half
        xs = s.TRAVEL + TT + T + 1.5
        shell -= mbox(-xs, -s.FW / 2 - 1.0, s.ZB - 1, xs, s.FW / 2 + 1.0, s.ZB + 6)                         # finger slot
        if s.size == 'gryp':                                           # palm camera: inside, lens through the bottom
            yc = -(s.FW / 2 + 1.0 + (s.HY - W - s.FW / 2 - 1.0) / 2)
            shell -= mcyl((0, yc, s.ZB - 1), 3.5, W + 2)
            s.add('cam_lens', cyl(0, yc, s.ZB + 0.3, 3.2, 1.5), 'g_lens')
        big = 500.0
        for nm, half in (('shell_a', mbox(-big, -big, -big, big, -0.2, big)), ('shell_b', mbox(-big, 0.2, -big, big, big, big))):
            h = shell ^ half
            s.add(nm, h, 'g_shell')
            s.mass.append(('%s, PA12 MJF, %.1f mm wall' % (nm, W), vol(h) * RHO['pa12'], 'mesh volume'))
        s.mass.append(('shell screws + inserts (2x M3 from below, 2 at the deck)', 4.0 if s.size == 'gryp' else 3.0, 'est'))
        for sg, side in ((-1, 'l'), (1, 'r')):
            dx = sg * s.q
            X = lambda a: sg * a
            zk, zb, r = s.ZB - 2.0, s.ZF0 - 6.0, 2.5
            xo, xi = TT + T + 2.2, 1.5                                 # back wall .. pad seat
            P = [msph((X(a), sy * (hw - r), z), r, 16)
                 for z, hw, a0, a1 in ((zk - r, s.FW / 2 + 2.2, xi + r, xo - r), (s.ZF0, s.FW / 2 - 1.8, xi + r, xo - r), (zb + r, s.FW / 2 - 3.0, xi + r, TT + 1.0))
                 for a in (a0, a1) for sy in (-1, 1)]
            jaw = hull(P)
            pk = lambda z, hw: mbox(X(TT - 0.15), -hw, z - 0.2, X(TT + T + 0.15), hw, z)
            jaw -= hull([pk(zk + 5, s.FW / 2 + 0.2), pk(zk, s.FW / 2 + 0.2), pk(s.ZF0, s.FW / 2 - 3.8)])            # the tapered blade's pocket
            pz0, pz1, ph = zb + 3.0, min(zb + 3.0 + 30.0, zk - 6.0), s.FW / 2 - 4.0
            pad = mbox(X(0), -ph, pz0, X(xi + 0.6), ph, pz1)
            jaw -= pad
            s.add('jaw_' + side, jaw, 'g_shell', dx)
            s.add('pad_' + side, pad, 'g_warm', dx)
            s.mass.append(('jaw_%s, PA12 MJF' % side, vol(jaw) * RHO['pa12'], 'mesh volume'))
            s.mass.append(('pad_%s, TPU 95A' % side, vol(pad) * RHO['tpu'], 'mesh volume'))

    # ------------------------------------------------------------ outputs
    def total(s):
        return sum(g for _, g, _ in s.mass)

    def seat(s):
        """z of the chuk tool plate's top face (= gen_chuk's interface plane when mounted)."""
        return BH + s.T + NECK + CHUK_T

    def loon(s, outdir, prefix='g', R=None, t=(0.0, 0.0, 0.0), place=None, skip=(), tag=None):
        """Flat let/root text, posed. R (3x3) / t (mm) place it in the world; `place(body)` wraps a loon solid the same way
        (meshes are transformed here and imported untransformed, as arm/skin_v10.py does)."""
        R = np.eye(3) if R is None else np.array(R, float)
        t = np.array(t, float)
        L, roots = [], []
        for name, kind, payload, mat, dx, rot in s.items:
            if name in skip:
                continue
            key = '%s_%s' % (prefix, name)
            if kind == 'loon':
                body = payload
                if rot and rot[0] == 'z':
                    body = '[rotate 0 0 %s %s]' % (f(rot[1]), body)
                elif rot:
                    body = '[translate 0 0 %s [rotate 0 %s 0 %s]]' % (f(rot[1]), f(rot[2]), body)
                if dx:
                    body = '[translate %s 0 0 %s]' % (f(dx), body)
                L.append('[let %s %s]' % (key, place(body) if place else body))
            else:
                m = payload.translate([dx, 0, 0]) if dx else payload
                me = m.to_mesh()
                V = np.asarray(me.vert_properties)[:, :3] @ R.T + t
                Fc = np.asarray(me.tri_verts)
                fn = '%s-%s-%s-%s.stl' % (tag or s.size, prefix, name, hashlib.sha1(V.tobytes()).hexdigest()[:8])
                write_stl(os.path.join(outdir, fn), V, Fc)
                L.append('[let %s [import-mesh-scaled 0.001 0.001 0.001 "%s"]]' % (key, fn))
            roots.append('[root %s "%s"]' % (key, mat))
        return '\n'.join(L + roots) + '\n'


def write_stl(path, V, Fc):
    tri = V[Fc].astype('<f4')
    n = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    rec = np.zeros(len(tri), dtype=[('n', '<f4', 3), ('v', '<f4', (3, 3)), ('a', '<u2')])
    rec['n'], rec['v'] = n, tri
    with open(path, 'wb') as fh:
        fh.write(b'gryp3'.ljust(80, b' ')); fh.write(np.uint32(len(tri)).tobytes()); fh.write(rec.tobytes())


FLIP = dict(R=[[1, 0, 0], [0, -1, 0], [0, 0, -1]], place=lambda b: '[rotate 180 0 0 %s]' % b)    # jaws up, standing on the chuk plate

if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('--size', default='gryp', choices=list(SIZES)); ap.add_argument('--open', type=float, default=None)
    ap.add_argument('--out', default='.'); ap.add_argument('--flip', action='store_true'); ap.add_argument('--bare', action='store_true', help='no shell: show the mechanism')
    A = ap.parse_args()
    g = Gryp(A.size, A.open)
    os.makedirs(A.out, exist_ok=True)
    kw = dict(FLIP) if A.flip else {}
    src = MATS + g.loon(A.out, skip=('shell_a', 'shell_b') if A.bare else (), **kw)
    fn = os.path.join(A.out, A.size + '.loon')
    open(fn, 'w').write(src)
    print(fn)
    for line, grams, how in g.mass:
        print('  %-62s %6.1f g  (%s)' % (line, grams, how))
    print('  %-62s %6.1f g' % ('TOTAL without the chuk tool half', g.total()))
