"""frog leg v2: Unitree-style layout in rose's plate idiom.

Per leg (left leg drawn, y outward; leg frame: hip axis along y through the origin, x fore, z up):

    ab/ad motor (axis x) in the body corner; its output bolts to the yoke base, a YZ plate behind the hip
    yoke: base + inner flange F1 + outer flange F2 (3.2 mm, one bent U + the base)
    KNEE motor: inboard of F1, mounted by its front ring, output through F1 -> a crank inside the thigh box
    HIP motor: inboard face of F2 (back mount), output faces in -> the outer thigh plate
    thigh box: outer plate (on the hip output) + inner plate, spacered off the outer (no bearing on the knee hub: clearance)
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
# envelopes and bolt patterns from the RS spec book dimension drawings [manual] (pp 10, 18, 22, 30, read 2026-12-16):
# out = output-face pattern (pcd, n) and its clearance hole_out; front / back = stator ear ring (pcd, n), hole = its
# clearance; pilot = the output boss diameter that stands proud of the stator face (a flange on that face clears it).
# back rings: the ear holes show on the back view at the same pcd; VERIFY tapped-from-back on a real part.
# knee pushrod per knee motor (frog/linkage.py sizes it: peak x 2 at the worst lever): tube OD, wall, material;
# rod-end thread / pin diameter; rod-end eye OD and ball width [est, catalogue class]; crank + shin layers of 3.2 mm
ROD = {
    'rs02': dict(tube=(10.0, None, '6061-T6 solid rod, ends drilled + tapped M6 (RH / LH)'), pin=6.0, rod_end='M6 male rod end, PTFE-lined (POSA6 class), RH + LH', eye=18.0, ball=8.0, lay=2, axle=8.0),
    'rs06': dict(tube=(12.0, None, '6061-T6 solid rod, ends drilled + tapped M8 (RH / LH)'), pin=8.0, rod_end='M8 male rod end, PTFE-lined (POSA8 class), RH + LH', eye=24.0, ball=10.0, lay=2, axle=8.0),
    'rs03': dict(tube=(14.0, None, '6061-T6 solid rod, ends drilled + tapped M8 (RH / LH)'), pin=8.0, rod_end='M8 male rod end, PTFE-lined (POSA8 class), RH + LH', eye=24.0, ball=10.0, lay=2, axle=10.0),
    'rs04': dict(tube=(16.0, None, '6061-T6 solid rod, ends drilled + tapped M10 (RH / LH)'), pin=10.0, rod_end='M10 male rod end, PTFE-lined (POSA10 class), RH + LH', eye=28.0, ball=14.0, lay=2, axle=12.0),
}
# linkage pins: ISO 7379 shoulder bolts (12.9), shoulder in the rod-end ball, threaded into a nut behind the plate stack:
# cantilevered (one plate stack per side of the rod), sized in bending by frog/linkage.py.
# yoke + body joints: 15 x 15 x 3 6061 angle, 15 mm long, one bolt per leg (M5 on the yoke, M4 on the body)
BR = 15.0
MOT = {
    'rs02': dict(D=78.5, L=41.5, kg=0.380, out=(24.0, 6), hole_out=4.5, front=(73.0, 9), back=(73.0, 9), hole=3.4, ph=0.0, pilot=43.0),
    'rs06': dict(D=82.6, L=49.0, kg=0.621, out=(24.0, 6), hole_out=4.5, front=(82.0, 8), back=(82.0, 8), hole=3.4, ph=22.5, pilot=52.0),
    'rs03': dict(D=98.0, L=54.1, kg=0.900, out=(30.36, 6), hole_out=4.5, front=(98.0, 8), back=(98.0, 8), hole=4.5, ph=22.5, pilot=70.0),
    'rs04': dict(D=120.0, L=52.2, kg=1.420, out=(36.0, 9), hole_out=5.5, front=(106.0, 10), back=(106.0, 10), hole=4.5, ph=0.0, pilot=94.0),
}


def xz(prof, y0, t):
    return L.tri(L.to_world(CrossSection(L.rings(prof), FillRule.EvenOdd).extrude(t).translate((0, 0, y0)), 'xz'))


def boolean(a, subs):
    from manifold3d import Manifold, Mesh
    M = lambda m: Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))
    r = M(a)
    for b in subs:
        r = r - M(b)
    g = r.to_mesh()
    return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts), process=False)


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
        self.rod = ROD[mot]
        nl = self.rod['lay']
        self.CRK = (self.TI[1] + g, self.TI[1] + g + nl * T)              # knee crank layers
        self.ROD = (self.CRK[1] + g, self.CRK[1] + g + max(self.rod['tube'][0], self.rod['ball']) + 1.0)   # tube pushrod + rod ends
        self.SH = (self.ROD[1] + g, self.ROD[1] + g + nl * T)             # shin layers
        self.TO = (self.SH[1] + g, self.SH[1] + g + T)                    # outer thigh plate, on the hip output
        self.HM = (self.TO[1] + 1.0, self.TO[1] + 1.0 + m['L'])           # hip motor, output face at HM[0]
        self.F2 = (self.HM[1], self.HM[1] + T)                            # outer flange (hip motor back)
        self.c = (self.SH[0] + self.SH[1]) / 2                            # leg plane (shin centre) y
        self.W = m['D'] + 6.0                                             # thigh box width at the hip
        self.rod = ROD[mot]
        self.base_x = -(max(m['D'] / 2, self.a['D'] / 2, self.CR + self.rod['eye'] / 2 + 2.0) + 5.0)   # yoke base face: clears the motors and the crank's sweep
        # ab/ad: its axis at z = 0, y = y_ab (absolute, from the body centre line); leg frame y is absolute too
        self.lever = self.c - self.y_ab
        self.stop_lo, self.stop_hi = (36.0, 112.0) if self.pick == -1 else (40.0, 138.0)   # knee hard stops, frog/linkage.py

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

    def spacer_pts(self, th):
        """two thigh-box spacers, placed off the pushrod's sweep (knee stop to stop): offset across the thigh at
        0.42 and 0.70 of its length, on whichever side keeps the most room to the rod."""
        if not hasattr(self, '_sp'):
            self.rod_len_c = self.rod_len()
            th0, _ = self.stance()
            ax = np.array(pol(1.0, th0))
            nrm = np.array([-ax[1], ax[0]])
            segs = []
            for q in np.linspace(self.stop_lo, self.stop_hi, 24):
                try:
                    P1 = np.array(self.crank(th0, q)); P2 = np.array(self.pose(th0, q)[2])
                except Exception:
                    continue
                segs.append((P1, P2))

            def dist(p):
                d = 1e9
                for a_, b_ in segs:
                    t = np.clip(np.dot(p - a_, b_ - a_) / np.dot(b_ - a_, b_ - a_), 0, 1)
                    d = min(d, np.linalg.norm(p - (a_ + t * (b_ - a_))))
                return d
            r_sp, rr = 6.0 * self.k, self.rod['eye'] / 2
            sp = []
            for f in (0.42, 0.70):
                half = self.W / 2 + (23.0 * self.k - self.W / 2) * f
                lim = half - r_sp - 3.0
                best = max(((dist(ax * self.LT * f + nrm * o), o) for o in np.linspace(-lim, lim, 41)))
                sp.append((f, best[1], best[0] - r_sp - rr))
            self._sp = sp
        ax = np.array(pol(1.0, th))
        nrm = np.array([-ax[1], ax[0]])
        return [tuple(ax * self.LT * f + nrm * o) for f, o, _ in self._sp]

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
        sp = self.spacer_pts(th)
        ax_d = self.rod['axle']
        keep = keep + [(*p, 7.0) for p in sp]
        sp_h = L.unary_union([L.circle(*p, 4.5) for p in sp])            # M4 into the tapped spacers
        to = Q.pocket(thigh, keep, struts=tr).difference(hon(m['out'], hd=m['hole_out'])).difference(L.circle(0, 0, 6.0)).difference(L.circle(*K, ax_d + 0.4)).difference(sp_h)
        ti = Q.pocket(thigh, keep, struts=tr).difference(L.circle(0, 0, m['pilot'] + 2)).difference(L.circle(*K, ax_d + 0.4)).difference(sp_h)
        out['thigh-outer'] = (xz(to, self.TO[0], T), 'aluminium')
        out['thigh-inner'] = (xz(ti, self.TI[0], T), 'aluminium')
        out['spacers'] = (trimesh.util.concatenate([cyl_y(6 * k, self.TI[1], self.TO[0], *p) for p in sp]), 'aluminium')
        out['knee-axle'] = (cyl_y(ax_d / 2, self.TI[0], self.TO[1], *K), 'steel')   # shoulder bolt; PTFE flanged bushings in the shin
        # knee crank (on the knee motor output, through F1 and the inner plate) + pushrod
        rd = self.rod
        ph_ = rd['pin'] + 0.4                                             # cut undersize, ream to the pin (H7)
        crank = L.stadium([(0, 0, hub_d), (*P1, rd['eye'] + 6)]).difference(hon(m['out'], hd=m['hole_out'])).difference(L.circle(0, 0, 6.0)).difference(L.circle(*P1, ph_))
        out['knee-crank'] = (trimesh.util.concatenate([xz(crank, self.CRK[0], rd['lay'] * T),
                                                        cyl_y(hub_d / 2 - 2, self.KM[1], self.CRK[0])]), 'gunmetal')
        yc = (self.ROD[0] + self.ROD[1]) / 2
        u = np.array([P2[0] - P1[0], 0.0, P2[1] - P1[1]]); Lr = np.linalg.norm(u); u /= Lr
        a3, b3 = np.array([P1[0], yc, P1[1]]), np.array([P2[0], yc, P2[1]])
        eye_l = rd['eye'] * 0.9
        tube = trimesh.creation.cylinder(radius=rd['tube'][0] / 2, segment=[a3 + u * eye_l, b3 - u * eye_l], sections=32)
        eyes = [trimesh.creation.cylinder(radius=rd['eye'] / 2, segment=[[p[0], yc - rd['ball'] / 2, p[1]], [p[0], yc + rd['ball'] / 2, p[1]]], sections=32) for p in (P1, P2)]
        necks = [trimesh.creation.cylinder(radius=rd['tube'][0] / 2 + 1.5, segment=[a3 + u * rd['eye'] * 0.4, a3 + u * eye_l]),
                 trimesh.creation.cylinder(radius=rd['tube'][0] / 2 + 1.5, segment=[b3 - u * rd['eye'] * 0.4, b3 - u * eye_l])]
        out['pushrod'] = (trimesh.util.concatenate([tube]), 'aluminium')
        out['rod-ends'] = (trimesh.util.concatenate(eyes + necks), 'steel')
        out['pins'] = (trimesh.util.concatenate([cyl_y(rd['pin'] / 2, self.CRK[0] - 0.5, self.ROD[1] + 0.5, *P1),
                                                  cyl_y(rd['pin'] / 2, self.ROD[0] - 0.5, self.SH[1] + 0.5, *P2)]), 'steel')
        # shin: lobe behind the knee (P2) + the leg down to the paw
        shin = L.unary_union([L.stadium([(*K, 40 * k), (*F, 22 * k)]), L.stadium([(*K, 40 * k), (*P2, max(22 * k, 3.2 * self.rod['pin']))])])   # pin edge distance >= 1.5 d
        shin = Q.pocket(shin, [(*K, 14 * k), (*P2, max(9 * k, 1.6 * self.rod['pin'])), (*F, 10 * k)], rim=6.0,
                        struts=[((K[0] + (F[0] - K[0]) * 0.3, K[1] + (F[1] - K[1]) * 0.3), (K[0] + (F[0] - K[0]) * 0.85, K[1] + (F[1] - K[1]) * 0.85))]) \
            .difference(L.circle(*K, ax_d + 2.0)).difference(L.circle(*P2, ph_))   # knee: bushing OD
        out['shin'] = (xz(shin, self.SH[0], rd['lay'] * T), 'aluminium')
        paw_r = 21.0 * k
        out['paw'] = (trimesh.creation.icosphere(subdivisions=3, radius=paw_r).apply_translation([F[0], self.c, F[1] - 4 * k]), 'sole_rubber')
        # motors on the hip axis
        out[f'{self.mot}-knee'] = (cyl_y(m['D'] / 2, *self.KM), 'motor_dark')
        out[f'{self.mot}-hip'] = (cyl_y(m['D'] / 2, *self.HM), 'motor_dark')
        # yoke: two flanges + base plate (YZ) behind the hip, the ab/ad output on its inner face
        fl = L.unary_union([L.circle(0, 0, m['D'] + 8), L.box(self.base_x, -m['D'] / 2 + 6, 0, m['D'] / 2 - 2)])   # abuts the base's face
        br, bd = (10.0, 4.5) if m['D'] < 80 else (BR, 5.5)                 # 10 x 10 angle + M4 on small motors, else 15 x 15 + M5
        zb = m['D'] / 2 - 2.5 - br / 2                                    # bracket centres z = +-zb
        xb = self.base_x + 0.6 * br
        bh = L.unary_union([L.circle(xb, z, bd) for z in (zb, -zb)])
        f1 = fl.difference(L.circle(0, 0, m['pilot'] + 2)).difference(hon(m['front'], ph=m['ph'])).difference(bh)   # clears the turning output boss
        f2 = Q.pocket(fl, [(0, 0, m['back'][0] / 2 + 6), (xb, zb, br / 2), (xb, -zb, br / 2)], rim=7.0).difference(hon(m['back'], ph=m['ph'])).difference(bh)
        out['yoke-f1'] = (xz(f1, self.F1[0], T), 'aluminium')
        out['yoke-f2'] = (xz(f2, self.F2[0], T), 'aluminium')
        yb0 = self.y_ab - a['D'] / 2 + 2
        base = L.unary_union([L.rounded(self.F1[0] - 1 - BR - 2, 10, self.F2[1], m['D'] / 2 - 2, 8),          # bridge over the thigh box's swing
                              L.rounded(self.F2[0] - BR - 3, -m['D'] / 2 + 6, self.F2[1], m['D'] / 2 - 2, 8),  # behind the hip motor, full height
                              L.rounded(yb0, -a['D'] / 2 + 4, self.F1[1], m['D'] / 2 - 2, 10)])   # the ab/ad output pad
        base = base.difference(L.holes_on(a['out'][0], a['out'][1], a['hole_out'], at=(self.y_ab, 0))) \
            .difference(L.circle(self.y_ab, 0, 6.0)) \
            .difference(L.unary_union([L.circle(yf - 0.6 * br, z, bd) for yf in (self.F1[0], self.F2[0]) for z in (zb, -zb)]))
        out['yoke-base'] = (L.tri(L.to_world(CrossSection(L.rings(base), FillRule.EvenOdd).extrude(2 * T)
                                             .translate((0, 0, self.base_x - 2 * T)), 'yz')), 'aluminium')
        brs = []
        for yf in (self.F1[0], self.F2[0]):
            for z in (zb, -zb):
                brs += [trimesh.creation.box((br, 3.0, br), trimesh.transformations.translation_matrix((self.base_x + br / 2, yf - 1.5, z))),
                        trimesh.creation.box((3.0, br, br), trimesh.transformations.translation_matrix((self.base_x + 1.5, yf - br / 2, z)))]
        out['yoke-brackets'] = (trimesh.util.concatenate(brs), 'aluminium')
        # ab/ad motor: axis x at (y_ab, 0), output face on the base plate's inner face
        x1 = self.base_x - 2 * T
        out[f'{self.ab}-abad'] = (trimesh.creation.cylinder(radius=a['D'] / 2, segment=[[x1 - 1 - a['L'], self.y_ab, 0], [x1 - 1, self.y_ab, 0]], sections=72), 'motor_dark')
        # covers: hip-motor cap (outer), knee-motor cap (inner end), thigh side cover, orange ring
        out['cap-hip'] = (trimesh.util.concatenate([cyl_y(m['D'] / 2 + 3, self.F2[1] + 0.5, self.F2[1] + 6 * k),
                                                     trimesh.creation.icosphere(3, m['D'] / 2 + 3).apply_scale([1, 0.16, 1]).apply_translation([0, self.F2[1] + 6 * k, 0])]), 'satin_black')
        out['cap-hip-ring'] = (cyl_y(m['D'] / 2 + 3.6, self.F2[1] + 1.5 * k, self.F2[1] + 3.5 * k), 'municipal_orange')
        out['cap-hip'] = (boolean(out['cap-hip'][0], [out['cap-hip-ring'][0], cyl_y(m['D'], self.F2[0] - 20, self.F2[1] + 0.5)]), 'satin_black')
        out['cap-knee'] = (trimesh.util.concatenate([cyl_y(m['D'] / 2 + 2, self.KM[0] - 4 * k, self.KM[1] - 2),
                                                      trimesh.creation.icosphere(3, m['D'] / 2 + 2).apply_scale([1, 0.12, 1]).apply_translation([0, self.KM[0] - 4 * k, 0])]), 'satin_black')
        cov = L.stadium([(0, 0, self.W - 6), (*K, 40 * k)]).difference(L.circle(0, 0, m['D'] + 7))
        out['thigh-cover'] = (xz(cov.buffer(-2), self.TO[1] + 0.6, 2.4), 'satin_black')
        # printed parts hollow / slotted: the knee cap clears its motor, the paw takes the shin end, the cover clears the axle head
        out['cap-knee'] = (boolean(out['cap-knee'][0], [cyl_y(m['D'] / 2 + 0.4, self.KM[0] - 0.4, self.KM[1] + 0.4)]), 'satin_black')
        out['paw'] = (boolean(out['paw'][0], [out['shin'][0]]), 'sole_rubber')
        out['thigh-cover'] = (boolean(out['thigh-cover'][0], [cyl_y(ax_d + 4, self.TO[1], self.TO[1] + 4, *K), cyl_y(ax_d, self.TO[1], self.TO[1] + 4, *[0, 0])]), 'satin_black')
        return out

    def mass(self, th, kq, al=2.68e-3, petg=1.27e-3):
        p = self.parts(th, kq)
        plates = sum(abs(m.volume) for n, (m, mat) in p.items() if mat in ('aluminium', 'gunmetal', 'steel')) * al
        covers = sum(m.area / 2 * 2.0 for n, (m, mat) in p.items() if n.startswith(('cap', 'thigh-cover'))) * petg   # 2 mm printed shells
        paw = abs(p['paw'][0].volume) * 1.21e-3 * 0.4
        return dict(plates=plates / 1000, covers=covers / 1000, paw=paw / 1000)
