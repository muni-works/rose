"""frog leg v2: Unitree-style layout in rose's plate idiom.

Per leg (left leg drawn, y outward; leg frame: hip axis along y through the origin, x fore, z up):

    ab/ad motor (axis x) in the body corner; its output bolts to the yoke base, a YZ plate behind the hip
    yoke: base + inner flange F1 + outer flange F2 (3.2 mm, one bent U + the base)
    KNEE motor: inboard of F1, mounted by its front ring, output through F1 -> a crank inside the thigh box
    HIP motor: inboard face of F2 (back mount), output faces in -> the outer thigh plate
    thigh box: outer plate (on the hip output) + inner plate (riding the knee hub on a bearing), spacers
    pushrod inside the thigh box: knee crank (CR) -> shin crank (CR2 > CR) behind the knee: a four-bar,
      ~CR2/CR reduction at stance (Go2 runs its calf ~1.5:1 through a linkage too)
    shin: two layers between the thigh plates, TPU ball paw

Both pitch motors sit on the hip axis, so the swinging leg carries only plates, the rod and the paw. All
knees point back. Everything is drawn in the leg frame from 2D (x, z) profiles; nothing is posed by matrices
except the whole-leg placement in frog.py.
"""
import math
import os
import sys

import numpy as np
import trimesh

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'body'))
import leg as L          # noqa: E402
import quad as Q         # noqa: E402
from manifold3d import CrossSection, FillRule   # noqa: E402

T = L.T
LOBE = -10.0           # deg the shin lobe sits off the shin's line, toward the back
# envelope D x H from the RS spec book outline table [manual]; bolt patterns from quad.MOTORS (RS06's ASSUMED there)
MOT = {
    'rs00': dict(D=57.0, L=51.0, kg=0.310, **{k: Q.MOTORS['rs00'][k] for k in ('out', 'back', 'front', 'hole')}),
    'rs02': dict(D=78.5, L=41.5, kg=0.380, **{k: Q.MOTORS['rs02'][k] for k in ('out', 'back', 'front', 'hole')}),
    'rs06': dict(D=82.6, L=49.0, kg=0.621, **{k: Q.MOTORS['rs06'][k] for k in ('out', 'back', 'front', 'hole')}),
    'rs03': dict(D=98.0, L=54.1, kg=0.900, out=(36.0, 8), back=(76.0, 8), front=(92.0, 8), hole=4.5),   # patterns ASSUMED
    'rs04': dict(D=120.0, L=52.2, kg=1.420, **{k: Q.MOTORS['rs04'][k] for k in ('out', 'back', 'front', 'hole')}),
}


def xz(prof, y0, t):
    return L.tri(L.to_world(CrossSection(L.rings(prof), FillRule.EvenOdd).extrude(t).translate((0, 0, y0)), 'xz'))


def cyl_y(r, y0, y1, x=0.0, z=0.0, n=72):
    return trimesh.creation.cylinder(radius=r, segment=[[x, y0, z], [x, y1, z]], sections=n)


def pol(r, a_deg):
    """point at distance r, angle a from straight down (+ toward +x)."""
    a = math.radians(a_deg)
    return (r * math.sin(a), -r * math.cos(a))


def circ_int(p0, r0, p1, r1, pick):
    """intersection of two circles; pick(+1/-1) chooses the side."""
    (x0, z0), (x1, z1) = p0, p1
    d = math.hypot(x1 - x0, z1 - z0)
    a = (r0 ** 2 - r1 ** 2 + d ** 2) / (2 * d)
    h = math.sqrt(max(0.0, r0 ** 2 - a ** 2))
    xm, zm = x0 + a * (x1 - x0) / d, z0 + a * (z1 - z0) / d
    return (xm + pick * h * (z1 - z0) / d, zm - pick * h * (x1 - x0) / d)


class Leg:
    """one variant's leg. th = thigh angle from straight down (+ = foot side forward; knees back -> th < 0),
    kq = knee interior angle (deg)."""

    def __init__(self, mot='rs06', ab='rs06', LT=200.0, LS=200.0, CR=None, CR2=None, y_ab=None, lobe=None, pick=1):
        self.m, self.a = MOT[mot], MOT[ab]
        self.mot, self.ab = mot, ab
        self.LT, self.LS = LT, LS
        self.CR, self.CR2 = CR or 38.0 * LT / 200, CR2 or 45.0 * LT / 200     # four-bar tuned by scan: knee 34-144 deg interior
        self.lobe, self.pick = LOBE if lobe is None else lobe, pick
        m = self.m
        k = m['D'] / 82.6
        self.k = k
        # y stack (outward +), from the ab/ad axis plane
        self.y_ab = y_ab if y_ab is not None else self.a['D'] / 2 + 3.0                   # ab/ad pair 6 mm apart
        # shift the stack outboard until the thigh's inner face clears the ab/ad can (+8 mm): the thigh then
        # swings past the body's sides, like Go2's
        y0 = max(8.0, self.y_ab + self.a['D'] / 2 + 8.0 - (m['L'] + T + 1.0))
        self.KM = (y0, y0 + m['L'])
        self.F1 = (self.KM[1] + 8.0 - 8.0, self.KM[1] + T)                # front ring of the knee motor on F1
        g = 1.0
        self.TI = (self.F1[1] + g, self.F1[1] + g + T)                    # inner thigh plate
        self.CRK = (self.TI[1] + g, self.TI[1] + g + 2 * T)               # knee crank layer
        self.ROD = (self.CRK[1] + g, self.CRK[1] + g + 2 * T)             # pushrod layer (pins to crank + shin lobe)
        self.SH = (self.ROD[1] + g, self.ROD[1] + g + 2 * T)              # shin (two layers)
        self.TO = (self.SH[1] + g, self.SH[1] + g + T)                    # outer thigh plate, on the hip output
        self.HM = (self.TO[1] + 1.0, self.TO[1] + 1.0 + m['L'])           # hip motor, output face at HM[0]
        self.F2 = (self.HM[1], self.HM[1] + T)                            # outer flange (hip motor back)
        self.c = (self.SH[0] + self.SH[1]) / 2                            # leg plane (shin centre) y
        self.W = m['D'] + 6.0                                             # thigh box width at the hip
        self.base_x = -(max(m['D'], self.a['D']) / 2 + 5.0)               # yoke base inner face, behind the hip
        # ab/ad: its axis at z = 0, y = y_ab (absolute, from the body centre line); leg frame y is absolute too
        self.lever = self.c - self.y_ab

    # ------------------------------------------------------------------ kinematics
    def pose(self, th, kq):
        K = pol(self.LT, th)
        sh_dir = th + (180.0 - kq)                         # shin angle from down: knee bends back (th < 0, shin fwd)
        F = (K[0] + self.LS * math.sin(math.radians(sh_dir)), K[1] - self.LS * math.cos(math.radians(sh_dir)))
        lob = pol(self.CR2, sh_dir + 180.0 + self.lobe)        # shin crank lobe: behind / above the knee
        P2 = (K[0] + lob[0], K[1] + lob[1])
        return K, F, P2, sh_dir

    def rod_len(self):
        """fixed at the reference stance: rod parallel-ish to the thigh."""
        th0, kq0 = self.stance()
        K, F, P2, _ = self.pose(th0, kq0)
        P1 = self.crank_ref(th0, kq0)
        return math.hypot(P2[0] - P1[0], P2[1] - P1[1])

    def crank_ref(self, th, kq):
        _, _, _, sh = self.pose(th, kq)
        return pol(self.CR, sh + 180.0 + self.lobe)             # parallel to the shin lobe at stance: rod ~ along the thigh

    def crank(self, th, kq):
        K, F, P2, _ = self.pose(th, kq)
        return circ_int((0.0, 0.0), self.CR, P2, self.rod_len_c, self.pick)

    def stance(self, hh=None):
        """foot under the hip at hip height hh (default 0.78 x leg length): th, kq."""
        hh = hh or 0.78 * (self.LT + self.LS)
        c = (self.LT ** 2 + self.LS ** 2 - hh ** 2) / (2 * self.LT * self.LS)
        kq = math.degrees(math.acos(c))
        a1 = math.degrees(math.acos((self.LT ** 2 + hh ** 2 - self.LS ** 2) / (2 * self.LT * hh)))
        return -a1, kq                                      # thigh leans back (knee behind the hip)

    def ratio(self, th, kq, dq=0.2):
        """knee motor turn per knee turn (the reduction) at a pose."""
        self.rod_len_c = self.rod_len()
        def ang(q):
            P1 = self.crank(th, q)
            return math.degrees(math.atan2(P1[0], -P1[1]))
        return abs(ang(kq + dq) - ang(kq - dq)) / (2 * dq)

    # ------------------------------------------------------------------ geometry
    def parts(self, th, kq):
        m, a, k = self.m, self.a, self.k
        self.rod_len_c = self.rod_len()
        K, F, P2, sh = self.pose(th, kq)
        P1 = self.crank(th, kq)
        H = m['hole']
        hon = lambda pat, at=(0, 0), ph=0.0, hd=H: L.holes_on(pat[0], pat[1], hd, phase=ph, at=at)
        out = {}
        # thigh plates
        hub_d = m['out'][0] + 12
        thigh = L.stadium([(0, 0, self.W), (*K, 46 * k)])
        keep = [(0, 0, hub_d / 2 + 6), (*K, 14 * k)]
        tr = Q.warren((0, 0), K, 14 * k, max(2, int(self.LT / 55)))
        tr = [((K[0] * 0.33, K[1] * 0.33), (K[0] * 0.9, K[1] * 0.9))]
        to = Q.pocket(thigh, keep, struts=tr).difference(hon(m['out'])).difference(L.circle(*K, 8.4 * k))
        ti = Q.pocket(thigh, keep, struts=tr).difference(L.circle(0, 0, hub_d + 1)).difference(L.circle(*K, 8.4 * k))
        out['thigh-outer'] = (xz(to, self.TO[0], T), 'aluminium')
        out['thigh-inner'] = (xz(ti, self.TI[0], T), 'aluminium')
        out['spacers'] = (trimesh.util.concatenate([cyl_y(6 * k, self.TI[1], self.TO[0], *pol(self.LT * f, th)) for f in (0.45, 0.72)]
                                                   + [cyl_y(5 * k, self.TI[1], self.TO[0], *K)]), 'steel')
        # knee crank (on the knee motor output, through F1 and the inner plate) + pushrod
        crank = L.stadium([(0, 0, hub_d), (*P1, 18 * k)]).difference(hon(m['out'])).difference(L.circle(*P1, 6.4))
        out['knee-crank'] = (trimesh.util.concatenate([xz(crank, self.CRK[0], 2 * T),
                                                        cyl_y(hub_d / 2 - 2, self.KM[1], self.CRK[0])]), 'gunmetal')
        rod = L.stadium([(*P1, 15 * k), (*P2, 15 * k)]).difference(L.circle(*P1, 6.4)).difference(L.circle(*P2, 6.4))
        out['pushrod'] = (xz(rod, self.ROD[0], 2 * T), 'aluminium')
        out['pins'] = (trimesh.util.concatenate([cyl_y(3.0, self.CRK[0] - 0.5, self.ROD[1] + 0.5, *P1),
                                                  cyl_y(3.0, self.ROD[0] - 0.5, self.SH[1] + 0.5, *P2)]), 'steel')
        # shin: lobe behind the knee (P2) + the leg down to the paw
        shin = L.unary_union([L.stadium([(*K, 40 * k), (*F, 22 * k)]), L.stadium([(*K, 40 * k), (*P2, 22 * k)])])
        shin = Q.pocket(shin, [(*K, 14 * k), (*P2, 9 * k), (*F, 10 * k)], rim=6.0,
                        struts=[((K[0] + (F[0] - K[0]) * 0.3, K[1] + (F[1] - K[1]) * 0.3), (K[0] + (F[0] - K[0]) * 0.85, K[1] + (F[1] - K[1]) * 0.85))]) \
            .difference(L.circle(*K, 8.4 * k)).difference(L.circle(*P2, 6.4))
        out['shin'] = (xz(shin, self.SH[0], 2 * T), 'aluminium')
        paw_r = 21.0 * k
        out['paw'] = (trimesh.creation.icosphere(subdivisions=3, radius=paw_r).apply_translation([F[0], self.c, F[1] - 4 * k]), 'sole_rubber')
        # motors on the hip axis
        out[f'{self.mot}-knee'] = (cyl_y(m['D'] / 2, *self.KM), 'motor_dark')
        out[f'{self.mot}-hip'] = (cyl_y(m['D'] / 2, *self.HM), 'motor_dark')
        # yoke: two flanges + base plate (YZ) behind the hip, the ab/ad output on its inner face
        fl = L.unary_union([L.circle(0, 0, m['D'] + 8), L.box(self.base_x - 2 * T, -m['D'] / 2 + 6, 0, m['D'] / 2 - 2)])
        f1 = fl.difference(L.circle(0, 0, hub_d + 1)).difference(hon(m['front'], ph=22.5))
        f2 = Q.pocket(fl, [(0, 0, m['back'][0] / 2 + 6)], rim=7.0).difference(hon(m['back'], ph=45))
        out['yoke-f1'] = (xz(f1, self.F1[0], T), 'aluminium')
        out['yoke-f2'] = (xz(f2, self.F2[0], T), 'aluminium')
        yb0 = self.y_ab - a['D'] / 2 + 2
        base = L.unary_union([L.rounded(self.F1[0] - 1, 10, self.F2[1], m['D'] / 2 - 2, 8),          # bridge over the thigh box
                              L.rounded(yb0, -a['D'] / 2 + 4, self.F1[1], m['D'] / 2 - 2, 10)])   # the ab/ad output pad
        base = base.difference(L.holes_on(a['out'][0], a['out'][1], a['hole'], at=(self.y_ab, 0))) \
            .difference(L.circle(self.y_ab, 0, 12))
        out['yoke-base'] = (L.tri(L.to_world(CrossSection(L.rings(base), FillRule.EvenOdd).extrude(2 * T)
                                             .translate((0, 0, self.base_x - 2 * T)), 'yz')), 'aluminium')
        # ab/ad motor: axis x at (y_ab, 0), output face on the base plate's inner face
        x1 = self.base_x - 2 * T
        out[f'{self.ab}-abad'] = (trimesh.creation.cylinder(radius=a['D'] / 2, segment=[[x1 - 1 - a['L'], self.y_ab, 0], [x1 - 1, self.y_ab, 0]], sections=72), 'motor_dark')
        # covers: hip-motor cap (outer), knee-motor cap (inner end), thigh side cover, orange ring
        out['cap-hip'] = (trimesh.util.concatenate([cyl_y(m['D'] / 2 + 3, self.F2[1], self.F2[1] + 6 * k),
                                                     trimesh.creation.icosphere(3, m['D'] / 2 + 3).apply_scale([1, 0.16, 1]).apply_translation([0, self.F2[1] + 6 * k, 0])]), 'satin_black')
        out['cap-hip-ring'] = (cyl_y(m['D'] / 2 + 3.6, self.F2[1] + 1.5 * k, self.F2[1] + 3.5 * k), 'municipal_orange')
        out['cap-knee'] = (trimesh.util.concatenate([cyl_y(m['D'] / 2 + 2, self.KM[0] - 4 * k, self.KM[1] - 2),
                                                      trimesh.creation.icosphere(3, m['D'] / 2 + 2).apply_scale([1, 0.12, 1]).apply_translation([0, self.KM[0] - 4 * k, 0])]), 'satin_black')
        cov = L.stadium([(0, 0, self.W - 6), (*K, 40 * k)]).difference(L.circle(0, 0, m['D'] + 7))
        out['thigh-cover'] = (xz(cov.buffer(-2), self.TO[1] + 0.6, 2.4), 'satin_black')
        return out

    def mass(self, th, kq, al=2.68e-3, petg=1.27e-3):
        p = self.parts(th, kq)
        plates = sum(abs(m.volume) for n, (m, mat) in p.items() if mat in ('aluminium', 'gunmetal', 'steel')) * al
        covers = sum(m.area / 2 * 2.0 for n, (m, mat) in p.items() if n.startswith(('cap', 'thigh-cover'))) * petg   # 2 mm printed shells
        paw = abs(p['paw'][0].volume) * 1.21e-3 * 0.4
        return dict(plates=plates / 1000, covers=covers / 1000, paw=paw / 1000)
