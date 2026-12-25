"""gryp v4 "wrist": the EduLite stands inside the gripper's own wrist, coaxial with the tool axis (Cam, 2026-12-16:
"A, with B's integration ... integrating the actuator into the gripper's wrist").

Same drive parts as v3 / gen_gryp.py, turned 90 degrees: the stock m1 pinion sits on the tool axis and the two racks
lie flat either side of it (y = +R and y = -R), so one turn of the motor moves the jaws apart symmetrically.
Force, stroke, pinion radius, hub and chuk interface are unchanged. What you see:
  - a round Ø63.5 column (the chuk ring is Ø64) holding the motor, flowing into a low crossbar that hides the racks
  - two black anodized spines, flush in flats on the column: the frame, and the motor's heat path (gap pads)
  - a stack of flat laser-cut plates: bottom plate, rack layer between two POM backing bars, motor plate, top disc
  - each rack end carries a blade (the finger) and a carrier behind it; the blade hangs in a printed jaw with the warm pad

Fab detail (2026-12-17, the prototype order; see GRYP-LOOK.md "Fab package" and fab4.py). Every laser part is one 2D
definition (class LP): the loon solid, the manifold twin (overlap checks, mass) and the DXF all come from it.
Joints, both sizes (fastener size F = M3 gryp / M2.5 mini for the frame):
  - spines: mini 5052-H32 with one 90 deg bend: the foot (|x| <= 5, under the bottom plate) takes one M2.5 up through
    the bottom plate and the POM bar into the tapped motor plate. gryp 6061 flat: its POM bar touches the spine, so
    2x M3 flat heads (countersunk, flush on the outer face) tie it to the bar. The motor plate's tab sits in a slot in the spine;
    the spine's top tab sits in an open notch in the top disc's rim (and, gryp, in the deck ring's notch).
  - motor plate to bottom plate: the two POM bars are the spacers; the foot bolts and the 4 shell bolts (from below,
    through the printed bosses) clamp bottom plate + bar + motor plate (tapped).
  - EduLite: 4 of its 8 front M3 on Ø41.5 through Ø7 x 7 standoffs. gryp: 4x M3 countersunk flat heads from the motor
    plate's underside (flush over the racks), at 45 + 90k. mini (no countersink on .080): 2x M3 low heads under the
    plate at 11 / 191 deg (clear of the racks, y < 6.8), 2x M3 through-bolts from under the bottom plate through
    the bar at 59.5 / 239.5 deg. The EduLite is clocked so its back-face M3s sit at 0/90/180/270; its connector then faces 217 deg.
  - top disc: 3x M3 button heads (0/90/270 deg) down into the EduLite's back face (4x M3 on Ø38.5 at 37+90k in el05.stp; motor rotated -37 deg) over 1.2 shims;
    the chuk v3 tool plate (gen_chuk3.py --gryp): 4x M3 flat heads down into the tapped disc at r 17.5, 40 / -30 / +-140 deg,
    under the 0.8 mm pad PCB ring that the pogo pins wipe (so no hole opens on the r 17.6-22.4 band); button-head
    pockets 2.5 deep (was 3) so 1.7 mm stays under the ring. The disc is the load path: tool plate -> disc -> EduLite -> standoffs -> frame.
  - hub (turned): 6x M4 x 6 low heads in counterbores up into the output (depth 3), 3x Ø4 pins, Ø17.7 pilot
    recess, Ø8 shaft pressed in from below. Pinion on the shaft: Loctite 648 + a cross spring pin.
  - 688ZZ: in a Ø16 bore in the bottom plate (Loctite 641), its top 0.1 above the plate, 1.7 / 2.9 below;
    the blades' top edge is dropped to clear it (internal).
  - rack end: the blade's ear and the carrier stack on the rack's inner end; 2 screws (12.9) through both into
    the rack end (drilled + tapped axially: a secondary op), 2 more through the carrier into the tapped blade.
  - jaw: 2 low-head screws from the pad seat through the jaw into the tapped blade, under the TPU pad (bonded).
  - shell halves: each held by 2 bolts from below (counterbored, the only fasteners seen from outside: the
    crossbar's underside), into bosses that land on the bottom plate; crossbar ends pinned (Ø3 dowel across the split);
    top: gryp a spigot lip inside the sleeve, mini the spine tabs in notches of the lid (under the disc).
Labels: modelled = geometry here; est = assumption; TBC = to measure on the part.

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
from gryp3 import box, cyl, U, DIFF, mbox, mcyl, msph, hull, vol, RHO, MATS, FLIP, f, TT, NECK, CHUK_R
CHUK_R = 24.0   # chuk v3 tool plate Ø48 (Cam picked v3, 2026-12-18); gryp3 keeps v2's Ø52
from manifold3d import CrossSection, Manifold

GY = 25.0                            # spine inner half-gap (EduLite Ø46 + pads)
TUBE_T = 1.24                        # 2.5" x 0.049" 6061 tube (stock): the gryp column sleeve, Ø63.5 to match the chuk ring's Ø64
DECK_T = 1.6                         # 6061 deck ring on top of the sleeve (.063" stock)
RHO['al5052'] = 2.68
# T: laser stock (.125" / .080"), TN: the nominal stack the envelope was drawn with (kept, so the outside doesn't move)
SIZES = {
    'gryp': dict(PL=35.0, BAR=99.0, W=1.6, T=3.175, TN=3.175, R=10.0, TRAVEL=50.0, RK=10.0, FW=20.0, JAW=43.0, RB=12.0, LITE=True,
                 SPW=22.0, RCOL=31.75, SLEEVE=True, TB=3.175, TC=6.35, FB='M3', FR='M2.5', BORE_T=14.0, BORE_M=15.0),
    'mini': dict(PL=28.0, BAR=5.0, W=1.3, T=2.032, TN=2.0, R=8.0, TRAVEL=30.0, RK=8.0, FW=16.0, JAW=30.0, RB=11.0, LITE=True,
                 SPW=20.0, RCOL=31.75, SLEEVE=False, TB=3.175, TC=4.75, FB='M2.5', FR='M2.5', BORE_T=15.0, BORE_M=16.5),
}
CLR = {'M2': 2.4, 'M2.5': 2.9, 'M3': 3.4, 'M4': 4.5}            # clearance holes (ISO medium)
TAP = {'M2': 1.6, 'M2.5': 2.05, 'M3': 2.5, 'M4': 3.3}           # tap drills; SendCutSend tapping: draw their tap hole size (TBC per their list)
HEAD = {'M2': (3.8, 2.0), 'M2.5': (4.5, 2.5), 'M3': (5.5, 3.0), 'M4': (7.0, 4.0)}   # SHCS head Ø, height (ISO 4762)
R_SD = 41.5 / 2                      # EduLite front 8x M3 on Ø41.5 (README)
R_BK = 38.5 / 2                      # EduLite back face 4x M3 on Ø38.5, depth 8 on the sheet, thread starts 1.9 behind the face; at 53+90k in el05.stp (its parts put in place), motor rotated +37 deg
A_SD = 14.5                          # so the front's 8x M3 (22.5+45k in el05.stp, 5.0 deep) land on 14.5+45k, and the connector on 217
Z_SD = 4.6                           # longest reach into those front holes
R_PIN = 17.7 / 2                     # the output's own three Ø4 pins, 3.0 proud, between the M4s; its face is level, there is no spigot
R_PLUG, A_CONN = 28.5, 217.0         # XT30(2+2) plug in the EduLite's side: solder cups end at r 28.5, the column's inside is r 30.45
R_TP, A_TP = 17.5, (40.0, -30.0, 140.0, -140.0)   # chuk v3 tool plate 4x M3 into the disc (gen_chuk3.py --gryp, rose claude/gryp-nub)
CHUK_T = 7.0                          # chuk tool plate: the final arm half's claws reach 6.0 behind its face, so 1.0 stays to the top disc (was 5)
SHIM = 1.2                           # EduLite back face to top disc (shims, chosen at assembly)


# ---------------------------------------------------------------- laser parts: one 2D definition each
def _cs(prims):
    out = None
    for p in prims:
        if p[0] == 'r':
            _, u0, v0, u1, v1 = p[:5]
            c = CrossSection.square([abs(u1 - u0), abs(v1 - v0)]).translate([min(u0, u1), min(v0, v1)])
        elif p[0] == 'c':
            c = CrossSection.circle(p[3], 96).translate([p[1], p[2]])
        else:
            pts = list(p[1])
            a = sum(x0 * y1 - x1 * y0 for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]))
            c = CrossSection([pts if a > 0 else pts[::-1]])
        out = c if out is None else out + c
    return out


class LP:
    """A flat part. plane 'xy' | 'xz' | 'yz' (u, v) with the thickness along the third axis from n0 to n0 + t.
    add / cut: ('r', u0, v0, u1, v1[, tag]) | ('c', u, v, r[, tag]) | ('p', [(u, v), ...]).
    cut tags: 'clr M3', 'tap M3', 'cs M3' (countersink, face given in notes), 'press', ..."""
    def __init__(s, part, mat, t, plane, n0, add, cut=(), notes=()):
        s.part, s.mat, s.t, s.plane, s.n0 = part, mat, t, plane, n0
        s.add, s.cut, s.notes = list(add), list(cut), list(notes)

    def cs(s):
        c = _cs(s.add)
        return c - _cs(s.cut) if s.cut else c

    def solid(s):
        m = Manifold.extrude(s.cs(), s.t)
        n0, t = s.n0, s.t
        if s.plane == 'xy':
            return m.translate([0, 0, n0])
        if s.plane == 'xz':
            return m.transform([[1, 0, 0, 0], [0, 0, -1, n0 + t], [0, 1, 0, 0]])
        return m.transform([[0, 0, 1, n0], [1, 0, 0, 0], [0, 1, 0, 0]])

    def _3d(s, p, cut):
        e = 1.0 if cut else 0.0
        n0, t = s.n0 - e, s.t + 2 * e
        if p[0] == 'r':
            _, u0, v0, u1, v1 = p[:5]
            if s.plane == 'xy':
                return box(u0, v0, n0, u1, v1, n0 + t)
            if s.plane == 'xz':
                return box(u0, n0, v0, u1, n0 + t, v1)
            return box(n0, u0, v0, n0 + t, u1, v1)
        if p[0] == 'c':
            u, v, r = p[1:4]
            return {'xy': lambda: cyl(u, v, n0, r, t), 'xz': lambda: cyl(u, n0, v, r, t, 'y'), 'yz': lambda: cyl(n0, u, v, r, t, 'x')}[s.plane]()
        assert s.plane == 'yz', 'polygons only in the y-z plane (the blade)'
        pts = list(p[1])
        segs = ' '.join('[line %s %s %s %s]' % (f(a[0]), f(a[1]), f(b[0]), f(b[1])) for a, b in zip(pts, pts[1:] + pts[:1]))
        return '[extrude %s 0 0 [sketch %s 0 0  0 1 0  0 0 1  #[%s]]]' % (f(t), f(n0), segs)

    def loon(s):
        body = U([s._3d(p, False) for p in s.add])
        return DIFF(body, [s._3d(p, True) for p in s.cut]) if s.cut else body


def ring_m(r0, r1, z0, h, seg=96):
    return mcyl((0, 0, z0), r1, h, seg=seg) - mcyl((0, 0, z0 - 1), r0, h + 2, seg=seg)


class Gryp4(G.Gryp):
    def __init__(self, size='gryp', opening=None, detail=True):
        self.size, self.detail = size, detail
        self.__dict__.update(SIZES[size])
        T, TN = self.T, self.TN
        self.RL = self.TRAVEL + 2 * self.R + 2
        self.q = self.TRAVEL if opening is None else min(max(opening / 2.0, 0.0), self.TRAVEL)
        self.z1 = T                              # rack layer
        self.z2 = T + self.RK + 0.4              # motor plate underside
        self.z3 = self.z2 + T
        self.zm = self.z3 + 7.0                  # EduLite output face (the hub hangs under it)
        self.ZT = 2 * TN + self.RK + 0.4 + 7.0 + 44.0 + 1.2   # top disc underside: the nominal stack (stock T goes into the shims; mini deck top sits 0.032 proud)
        self.shim = self.ZT - (self.zm + 44.0)
        self.ZD = self.ZT + T                    # deck
        self.zb0, self.zb1 = -13.0, (2 * TN + self.RK + 0.4) + self.W + 0.8      # crossbar shell, bottom / top
        self.CAR = 10.0                          # carrier envelope along the travel (screw heads included)
        self.CL = self.CAR - 1.2                 # carrier body (the rack-end screws are countersunk flush in its outer end)
        self.XB = TT + self.TB                   # blade outer face = carrier inner face; the rack's inner end is at TT
        self.yb = self.R + self.RK - 1           # rack back: bought m1 rack, pitch line RK - 1 above its back (stock)
        self.ye0 = self.R + 1.0                  # blade ear inner edge (the rack body's inner face; clear of the pinion tip at x >= TT)
        self.yc = (self.ye0 + self.yb) / 2       # ear / carrier centre line (the rack-end screws)
        self.ya = self.yc - self.TC / 2          # carrier, TC thick, centred on the ear
        self.ycb = self.yc + self.TC / 2
        self.HX = max(self.RL - self.XB, self.TRAVEL + self.XB + self.CAR) + 1.5 + self.W
        self.HY = GY + TN + 0.3 + self.W
        self.zk = self.zb0 - 2.0                 # jaw top
        self.zflat = max(self.zb1, self.zb0 + 2 * self.RB + 0.5) + 21.5   # the spines show above the flare
        self.ZF0 = self.zk - self.JAW            # blade tip
        self.items, self.mass, self.mf, self.lps, self.fast, self.bom, self.ops = [], [], {}, {}, [], [], []
        self._mech()
        self._skin()

    def add(self, name, payload, mat, dx=0.0, rot=None, m=None):
        kind = 'loon' if isinstance(payload, str) else 'mesh'
        self.items.append((name, kind, payload, mat, dx, rot))
        self.mf[name] = payload if kind == 'mesh' else m

    def add_lp(self, name, lps, mat, dx=0.0):
        lps = lps if isinstance(lps, list) else [lps]
        self.lps[name] = lps
        m = None
        for lp in lps:
            m = lp.solid() if m is None else m + lp.solid()
        self.add(name, U([lp.loon() for lp in lps]), mat, dx, m=m)
        return m

    def screw(self, joint, spec, qty, L, head='shcs', mat='A2-70', note=''):
        """Fastener line; mass est from the geometry of ISO screws (steel 7.9, Al 7075 2.8 g/cm3)."""
        d = float(spec[1:])
        rho = 2.81e-3 if '7075' in mat else 7.9e-3
        sh = math.pi / 4 * d * d * 0.82 * L
        hd = {'shcs': math.pi / 4 * (1.5 * d) ** 2 * d * 0.8, 'low': math.pi / 4 * (1.6 * d) ** 2 * 0.65 * d * 0.8,
              'button': math.pi / 4 * (1.75 * d) ** 2 * 0.55 * d * 0.6, 'flat': math.pi / 12 * (2 * d) ** 2 * 0.6 * d}[head]
        name = {'shcs': 'socket head ISO 4762', 'low': 'low head DIN 7984', 'button': 'button head ISO 7380', 'flat': 'flat head ISO 10642'}[head]
        self.fast.append(dict(joint=joint, spec='%sx%g %s, %s' % (spec, L, name, mat), qty=qty, g=(sh + hd) * rho, note=note))

    def item(self, joint, spec, qty, g, note=''):
        self.fast.append(dict(joint=joint, spec=spec, qty=qty, g=g, note=note))

    # Cam 2026-12-17 after the engineering screen (checks4.py): aluminium racks (keep the 6 N.m peak), a 6061 column sleeve as
    # heat sink on gryp, firmware keeps bare metal <= 60 C. Column Ø63.5 on both (stock tube; the chuk ring is Ø64). Blades
    # TB thick. LITE on both sizes. gryp mini keeps a 3.8 N.m firmware peak cap.
    # LITE: no shim ring. The top disc (Ø57) stands proud of the shell and is itself the 2 mm under the chuk tool plate that
    # keeps the ring skirt (r 29.2-32) clear. EduLite on 4 standoffs, not a ring. Plates windowed where nothing rides.
    def neck(self):
        return 0.0

    def zs(self):                                # shell top
        return self.ZT

    def zcol(self):                              # where the column starts (top of the flare)
        return max(self.zb1, self.zb0 + 2 * self.RB + 0.5) + 20.0

    def seat(self):
        return self.ZD + CHUK_T

    def _mech(s):
        T, R, RK, z1, z2, z3, zm = s.T, s.R, s.RK, s.z1, s.z2, s.z3, s.zm
        ya, yb, FB, FR = s.ya, s.yb, s.FB, s.FR
        al = lambda m: m.volume() * RHO['alu'] / 1000.0
        PW = GY + T
        bar_t = min(GY - (yb + 0.3), s.BAR)
        s.bar_t = bar_t
        yc, ye0, ycb = s.yc, s.ye0, s.ycb
        xs0, xs1 = TT - 0.5, s.TRAVEL + s.XB + s.CAR + 1.0
        # ---- fastener positions (modelled)
        s.BENT = s.size == 'mini'                            # mini: bent 5052 spine foot; gryp: flat 6061 spine tied to the POM bar it touches
        ybf_bend = GY - T - 2 * T - CLR[FB] / 2              # bend rule (est): hole edge 2 T past the bend's inside radius (ri = T)
        ybf_bore = (17.5 if s.size == 'mini' else s.BORE_M) + TAP[FB] / 2 + 0.5 * T + 0.05   # motor plate: tap hole clear of the shaft bore by 50% T
        ybf = max(ybf_bend, ybf_bore)                        # mini: the bore wins, the hole sits ~1 T from the bend tangent (flagged in DFM)
        s.foot_bend_gap = GY - T - (ybf + CLR[FB] / 2)       # hole edge to the bend tangent on the foot
        yf = ybf - CLR[FB] / 2 - 0.5 * T                     # foot inner edge
        if s.size == 'gryp':
            xsb, ysb = s.PL - 4.0, 23.0                      # shell bolts (clear of the carriers' y band)
        else:
            xsb, ysb = s.PL - 4.0, 18.5
        s.pos = dict(foot=[(0.0, sy * ybf) for sy in (-1, 1)] if s.BENT else [], tie=[] if s.BENT else [(sx * 6.0, sy) for sx in (-1, 1) for sy in (-1, 1)], shell=[(sx * xsb, sy * ysb) for sx in (-1, 1) for sy in (-1, 1)])
        pol = lambda r, a: (r * math.cos(math.radians(a)), r * math.sin(math.radians(a)))
        if s.size == 'gryp':
            sd_cs = [pol(R_SD, A_SD + 45 + 90 * k) for k in range(4)]; sd_hd, sd_thru = [], []
        else:
            sd_cs = [pol(R_SD, A_SD + a) for a in (0, 180)]; sd_hd = []; sd_thru = [pol(R_SD, A_SD + a) for a in (45, 225)]
        s.pos.update(sd_cs=sd_cs, sd_hd=sd_hd, sd_thru=sd_thru)
        bk = [pol(R_BK, a) for a in (0, 90, 270)]       # 3 of the back face's 4x M3: 180 deg sits under the chuk pad-strip pocket (gryp-nub, f415620)
        tp = [pol(R_TP, a) for a in A_TP]
        # ---- bottom + motor plate: y +-GY in the spine zone, +-(GY + T) outside it; the motor plate keeps a tab into each spine
        sz = s.SPW / 2 + 0.3
        TAB = 4.0
        def plate_outline(tabs):
            add = [('r', -s.PL, -PW, s.PL, PW)]
            cut = []
            for sy in (-1, 1):
                if tabs:
                    cut += [('r', -sz, sy * GY, -TAB, sy * (PW + 1)), ('r', TAB, sy * GY, sz, sy * (PW + 1))]
                else:
                    cut += [('r', -sz, sy * GY, sz, sy * (PW + 1))]
            return add, cut
        def windows(xc):
            w = []
            if not s.LITE:
                return w
            yo, xo = yb + 0.3 + bar_t + 1.0, s.SPW / 2 + 3.0
            if PW - 0.75 * T - yo >= 3.0:
                w += [('r', sx * xo, sy * yo, sx * (s.PL + 1), sy * (PW - 0.75 * T)) for sx in (-1, 1) for sy in (-1, 1)]
            if xc is not None:
                w += [('r', sx * xc, -(R - 3), sx * (s.PL - 3), R - 3) for sx in (-1, 1)]
            return w
        holes_stack = [('c', x, y, CLR[FB] / 2, 'clr ' + FB) for x, y in s.pos['foot'] + s.pos['shell']]
        add, cut = plate_outline(False)
        cut += [('r', -xs1, ye0 - 0.5, -xs0, yb + 0.5), ('r', xs0, -yb - 0.5, xs1, -ye0 + 0.5)]     # carrier + blade-ear slots
        cut += [('c', 0, 0, 8.0, 'bearing seat Ø16 slip fit, Loctite 641')] + windows(13.0) + holes_stack
        cut += [('c', x, y, CLR['M3'] / 2, 'clr M3') for x, y in sd_thru]
        bot = LP('plate_bottom', '6061', T, 'xy', 0.0, add, cut)
        add, cut = plate_outline(True)
        cut += [('c', 0, 0, s.BORE_M, 'shaft / hub clearance')] + windows(19.0 if s.size == 'gryp' else None)
        cut += [('c', x, y, TAP[FB] / 2, 'tap ' + FB) for x, y in s.pos['foot'] + s.pos['shell']]
        cut += [('c', x, y, CLR['M3'] / 2, 'cs M3' if (x, y) in sd_cs and s.size == 'gryp' else 'clr M3') for x, y in sd_cs + sd_hd + sd_thru]
        mot = LP('plate_motor', '6061', T, 'xy', z2, add, cut,
                 notes=['4x M3 countersunk 90 deg on the UNDERSIDE (rack side), flush'] if s.size == 'gryp' else [])      # mini: 2 mm sheet, countersunk by us (fab4)
        m_b = s.add_lp('plate_bottom', bot, 'g_plate'); m_m = s.add_lp('plate_motor', mot, 'g_plate')
        # ---- spines. mini: 5052-H32, bent foot under the bottom plate. gryp: flat 6061; 2x M3 flat heads, countersunk in the
        # spine's outer face (flush, inside the crossbar shell), into the POM bar that touches its inner face (tapped along y)
        ztop = (s.ZT - DECK_T) if s.SLEEVE else (s.ZT - s.W - 0.2)
        tab = min(8.0, math.sqrt(28.4 ** 2 - PW ** 2))       # the top tab stays inside the Ø57 disc
        s.tab, s.ztop, s.yf, s.TAB = tab, ztop, yf, TAB
        FX = 5.0                                             # foot half width (clear of the blade ears at |x| >= TT)
        m_s = 0.0
        s.ztie = (z1 + z2) / 2
        smat = '5052' if s.BENT else '6061'
        for sy, nm in ((-1, 'spine_a'), (1, 'spine_b')):
            n0 = GY if sy > 0 else -PW
            wc = [('r', -TAB - 0.1, z2 - 0.05, TAB + 0.1, z3 + 0.05, 'slot: motor plate tab')]
            wc += [('c', x, s.ztie, CLR['M3'] / 2, 'cs M3') for x, y in s.pos['tie'] if y == sy]
            web = LP('spine', smat, T, 'xz', n0, [('r', -s.SPW / 2, -T if s.BENT else 0.0, s.SPW / 2, ztop), ('r', -tab, ztop - 1, tab, s.ZD)], wc,
                     notes=[] if s.BENT else ['2x M3 countersunk 90 deg on the OUTER face, flush'])
            parts = [web]
            if s.BENT:
                parts.append(LP('spine_foot', '5052', T, 'xy', -T, [('r', -FX, sy * yf, FX, sy * GY)],
                                [('c', 0.0, sy * ybf, CLR[FB] / 2, 'clr ' + FB)]))
            m_s += al(s.add_lp(nm, parts, 'g_drum')) * (RHO['al5052'] / RHO['alu'] if s.BENT else 1.0)
        # ---- top disc: bore, open rim notches for the spine tabs, cable notch at 180 deg
        rt = 28.5
        cut = [('c', 0, 0, s.BORE_T)]
        cut += [('r', -tab - 0.1, sy * (GY - 0.1), tab + 0.1, sy * (rt + 1), 'notch: spine tab') for sy in (-1, 1)]
        cut += [('r', -(rt + 1), 4.0, -21.0, 12.0, 'cable notch')]
        cut += [('c', x, y, TAP['M3'] / 2, 'tap M3') for x, y in tp] + [('c', x, y, CLR['M3'] / 2, 'clr M3') for x, y in bk]
        m_t = s.add_lp('plate_top', LP('plate_top', '6061', T, 'xy', s.ZT, [('c', 0, 0, rt)], cut), 'g_plate')
        if s.SLEEVE:    # the column: 6061 tube, black anodized, padded to the spines (heat sink); a 6061 deck ring closes its top
            zc, zt = s.zcol(), s.ZT - DECK_T
            zc += 1.0                                        # sits on the flare's top face
            sl = ring_m(s.RCOL - TUBE_T, s.RCOL, zc, zt - zc)
            s.add('sleeve', DIFF(cyl(0, 0, zc, s.RCOL, zt - zc), [cyl(0, 0, zc - 1, s.RCOL - TUBE_T, zt - zc + 2)]), 'g_drum', m=sl)
            dcut = [('c', 0, 0, 25.0)] + [('r', -tab - 0.1, sy * 24.0, tab + 0.1, sy * (PW + 0.1), 'notch: spine tab') for sy in (-1, 1)]
            dcut += [('r', -28.5, 4.0, -20.0, 12.0, 'cable notch')]
            m_d = s.add_lp('deck_ring', LP('deck_ring', '6061', DECK_T, 'xy', zt, [('c', 0, 0, s.RCOL)], dcut), 'g_drum')
            s.mass += [('column sleeve, 2.5" x 0.049" 6061 tube, %.1f long, black anodized' % (zt - zc), al(sl), 'geometry'),
                       ('deck ring Ø%.1f/Ø50 x %g, 6061, tab + cable notches' % (2 * s.RCOL, DECK_T), al(m_d), 'geometry'),
                       ('gap pads, spines to sleeve', 3.0, 'est')]
        s.mass += [('bottom plate + motor plate, %.0f x %.0f, %.3f 6061, black anodized' % (2 * s.PL, 2 * PW, T), al(m_b) + al(m_m), 'geometry'),
                   ('2x spine %g x %.0f%s, %.3f %s (frame + heat path), black anodized' % (s.SPW, s.ZD, ' + bent foot' if s.BENT else '', T, '5052-H32' if s.BENT else '6061'), m_s, 'geometry'),
                   ('top disc Ø%.0f/Ø%.0f (the visible deck)' % (2 * rt, 2 * s.BORE_T), al(m_t), 'geometry')]
        # ---- POM backing bars (machined strip): each rack runs between the pinion and one; drilled for the stack bolts
        m_bar = 0.0
        for sy, nm in ((-1, 'bar_a'), (1, 'bar_b')):
            y0, y1 = sy * (yb + 0.3), sy * (yb + 0.3 + bar_t)
            hs = [(x, y) for x, y in s.pos['foot'] + s.pos['shell'] if y * sy > 0]
            hm = [(x, y) for x, y in sd_thru if y * sy > 0]
            mb = mbox(-s.PL, y0, z1, s.PL, y1, z2)
            for x, y in hs + hm:
                mb -= mcyl((x, y, z1 - 1), (CLR[FB] if (x, y) in hs else CLR['M3']) / 2, z2 - z1 + 2, seg=32)
            ties = [x for x, y in s.pos['tie'] if y == sy]
            for x in ties:                                   # spine tie: tapped M3 x 5.5 along y from the bar's outer face
                mb -= mcyl((x, GY - 5.5 if sy > 0 else -GY, s.ztie), TAP['M3'] / 2, 5.5, 'y', seg=16)
            m_bar += mb.volume() * RHO['pom'] / 1000.0
            s.add(nm, DIFF(box(-s.PL, y0, z1, s.PL, y1, z2), [cyl(x, y, z1 - 1, (CLR[FB] if (x, y) in hs else CLR['M3']) / 2, z2 - z1 + 2) for x, y in hs + hm] +
                           [cyl(x, GY - 5.5 if sy > 0 else -GY, s.ztie, TAP['M3'] / 2, 5.5, 'y') for x in ties]), 'g_pom', m=mb)
        s.mass.append(('2x POM backing bar %.0f x %.1f x %.1f, drilled' % (2 * s.PL, bar_t, z2 - z1), m_bar, 'geometry'))
        # ---- chuk tool plate (gen_chuk's part; its envelope here) with the holes this tool needs (a gen_chuk change)
        tpc = [cyl(x, y, s.ZD - 1, CLR['M3'] / 2, CHUK_T + 2) for x, y in tp] + [cyl(x, y, s.ZD - 1, 3.25, 3.5) for x, y in bk]
        tpm = mcyl((0, 0, s.ZD), CHUK_R, CHUK_T)
        for x, y in tp:
            tpm -= mcyl((x, y, s.ZD - 1), CLR['M3'] / 2, CHUK_T + 2, seg=24)
        for x, y in bk:
            tpm -= mcyl((x, y, s.ZD - 1), 3.25, 3.0, seg=24)
        s.add('chuk_tool_plate', DIFF(cyl(0, 0, s.ZD, CHUK_R, CHUK_T), tpc), 'g_plate', m=tpm)
        # ---- hub (turned): Ø32 x 6 under the output face
        hz = zm - 6.0
        hcut = [cyl(0, 0, hz - 1, 4.0, 8)]
        hm_ = mcyl((0, 0, hz), 16, 6) - mcyl((0, 0, hz - 1), 4.0, 8, seg=32)
        for k in range(6 if s.size == 'gryp' else 3):
            x, y = pol(12.0, (60 if s.size == 'gryp' else 120) * k)
            hcut += [cyl(x, y, hz - 1, CLR['M4'] / 2, 8), cyl(x, y, hz - 1, 3.75, 3.4)]
            hm_ = hm_ - mcyl((x, y, hz - 1), CLR['M4'] / 2, 8, seg=24) - mcyl((x, y, hz - 1), 3.75, 3.4, seg=24)
        for k in range(3):
            x, y = pol(R_PIN, 30 + 120 * k)
            hcut.append(cyl(x, y, zm - 3.3, 2.0, 4)); hm_ -= mcyl((x, y, zm - 3.3), 2.0, 4, seg=24)
        s.add('hub', DIFF(cyl(0, 0, hz, 16, 6), hcut), 'g_plate', m=hm_)
        # ---- 4 standoffs on 4 of the EduLite's 8 front M3
        sdp = sd_cs + sd_hd + sd_thru
        sdm = None
        for x, y in sdp:
            c = mcyl((x, y, z3), 3.5, 7, seg=32) - mcyl((x, y, z3 - 1), 1.6, 9, seg=24)
            sdm = c if sdm is None else sdm + c
        s.add('el05_spacer', U([DIFF(cyl(x, y, z3, 3.5, 7), [cyl(x, y, z3 - 1, 1.6, 9)]) for x, y in sdp]), 'g_drum', m=sdm)
        s.add('el05', cyl(0, 0, zm, 23, 44), 'g_drum', m=mcyl((0, 0, zm), 23, 44))
        s.add('el05_conn', '[rotate 0 0 %s %s]' % (f(A_CONN), box(22, -7, zm + 33.7, R_PLUG, 7, zm + 39)), 'g_drum',
              m=mbox(22, -7, zm + 33.7, R_PLUG, 7, zm + 39).rotate([0, 0, A_CONN]))   # with its plug in
        zbr = T + 0.1 - 5.0
        s.zbr = zbr
        s.add('bearing_688', DIFF(cyl(0, 0, zbr, 8, 5), [cyl(0, 0, zbr - 1, 4, 7)]), 'g_steel', m=ring_m(4, 8, zbr, 5, seg=48))
        s.mass += [('EduLite 05', 242.0, 'sheet'), ('hub disc Ø32x6, 6061, turned, counterbored', al(hm_), 'geometry'),
                   ('4x standoff Ø7/Ø3.2 x 7, 6061', al(sdm), 'geometry'),
                   ('thermal gap pads, EduLite can to both spines', 4.0, 'est')]
        pin = [cyl(0, 0, z1 + 0.2, R - 1, RK), cyl(0, 0, zbr, 4, zm - 1.5 - zbr)]
        if s.detail:
            for k in range(int(round(2 * R))):
                pin.append('[rotate 0 0 %s %s]' % (f(360.0 * k / round(2 * R)), box(R - 1.2, -0.7, z1 + 0.2, R + 1, 0.7, z1 + 0.2 + RK)))
        s.add('pinion', U(pin), 'g_steel', rot=('z', math.degrees(s.q / R)),
              m=mcyl((0, 0, z1 + 0.2), R + 1, RK) + mcyl((0, 0, zbr), 4, zm - 1.5 - zbr, seg=32))
        s.mass += [('steel m1 %dT pinion + Ø8 shaft' % round(2 * R), 22.0 if R == 10 else 12.0, 'est'), ('688ZZ', 3.0, 'est')]
        # ---- racks, blades, carriers
        zr = z1 + 0.2 + RK / 2                               # rack centre height
        dr = 2.5 if s.size == 'gryp' else 2.05               # rack-end screws at zs +- dr
        zs = zr if s.size == 'gryp' else zr - 0.15           # (mini: 0.15 down, so the carrier's countersink stays inside its top edge)
        zl = (-2.6, -6.6)                                    # carrier -> blade screws
        zt = min(-2.5, zbr - 0.5)                            # blade top edge (clears the 688ZZ)
        zear = z2 - 0.3
        zc0 = s.zb0 + 3.0                                    # carrier / ear bottom (the carrier's outer-bottom corner is stepped 4 x 2.5)
        h = s.FW / 2
        pz0, pz1 = s.ZF0 - 6.0 + 3.0, min(s.ZF0 - 6.0 + 33.0, s.zk - 6.0)
        zj = (pz0 + (pz1 - pz0) * 0.27, pz0 + (pz1 - pz0) * 0.73)   # jaw screws, under the pad
        s.zr, s.zrs, s.dr, s.zl, s.zj, s.zc0, s.zear, s.zt_blade, s.yc = zr, zs, dr, zl, zj, zc0, zear, zt, yc
        FJ = 'M3' if s.size == 'gryp' else 'M2.5'
        FL = 'M2.5' if s.size == 'gryp' else 'M2'            # blade ear -> carrier
        s.FJ, s.FL = FJ, FL
        m_f = m_c = m_r = 0.0
        for sg, sy, side in ((-1, 1, 'l'), (1, -1, 'r')):
            dx = sg * s.q
            x0, x1 = sg * TT, sg * TT - sg * s.RL
            mr = mbox(x0, sy * (R - 1), z1 + 0.2, x1, sy * yb, z1 + 0.2 + RK)
            for z in (zs - dr, zs + dr):     # rack end: drilled + tapped axially (secondary op)
                mr -= mcyl((x0 - sg * 8.0 if sg > 0 else x0, sy * yc, z), TAP[FR] / 2, 8.0, 'x', seg=16) if sg > 0 else \
                    mcyl((x0, sy * yc, z), TAP[FR] / 2, 8.0, 'x', seg=16)
            m_r += mr.volume() * RHO['alu'] / 1000.0
            g = [box(x0, sy * (R + 1), z1 + 0.2, x1, sy * yb, z1 + 0.2 + RK)]
            if s.detail:
                xx = min(x0, x1) + 2
                while xx < max(x0, x1) - 2:
                    g.append(box(xx, sy * (R - 1), z1 + 0.2, xx + 1.4, sy * (R + 1), z1 + 0.2 + RK)); xx += math.pi
            else:
                g.append(box(x0, sy * (R - 1), z1 + 0.2, x1, sy * (R + 1), z1 + 0.2 + RK))
            s.add('rack_' + side, U(g), 'g_plate', dx, m=mr)
            # carrier: CL x (zc0 .. zear), TC thick in y; its holes are along x (drilled: secondary op)
            ca = LP('carrier', '6061', s.TC, 'xz', min(sy * ya, sy * ycb), [('r', sg * s.XB, zc0 + 2.5, sg * (s.XB + s.CL), zear), ('r', sg * s.XB, zc0, sg * (s.XB + s.CL - 4.0), zc0 + 2.6)],
                    notes=['secondary op: drill 2x Ø%.1f (%s clearance) through at z %.2f / %.2f, countersunk 90 deg at the outer end, and drill + tap 2x %s x 6 deep from the inner (blade) end at z %g / %g; along the %g length, on the centre plane'
                           % (CLR[FR], FR, zs - dr, zs + dr, FL, zl[0], zl[1], s.CL)])
            mc = s.add_lp('carrier_' + side, ca, 'g_plate', dx)
            mc_d = mc
            for z in (zs - dr, zs + dr):
                mc_d = mc_d - mcyl((min(sg * s.XB, sg * (s.XB + s.CL)) - 1, sy * yc, z), CLR[FR] / 2, s.CL + 2, 'x', seg=16)
            for z in zl:
                mc_d = mc_d - mcyl((sg * s.XB if sg > 0 else -s.XB - 6.0, sy * yc, z), TAP[FL] / 2, 6.0, 'x', seg=16)
            s.mf['carrier_' + side] = mc_d
            m_c += al(mc_d)
            # blade: flat in y-z, the ear stands up through the plate slot to the rack end
            pts = [(-h, zt), (ye0, zt), (ye0, zear), (yb, zear), (yb, zc0), (h, zc0 - 1.0), (h, s.zk), (h - 4, s.ZF0), (-h + 4, s.ZF0), (-h, s.zk)]
            pts = [(sy * y, z) for y, z in pts]
            ce = CLR[FR] if s.size == 'gryp' else {'M2.5': 2.7, 'M2': 2.2}[FR]   # mini: close-fit clearance (ISO fine) in the narrow ear
            bc = [('c', sy * yc, zs - dr, ce / 2, 'clr ' + FR), ('c', sy * yc, zs + dr, ce / 2, 'clr ' + FR),
                  ('r', sy * yc - ce / 2, zs + dr if s.size == 'gryp' else zs - dr, sy * yc + ce / 2, zear + 1.0, 'open slot to the ear top (clamped)')]
            bc += [('c', sy * yc, z, CLR[FL] / 2, 'clr ' + FL) for z in zl] + [('c', 0.0, z, TAP[FJ] / 2, 'tap ' + FJ) for z in zj]
            bl = LP('blade', '6061', s.TB, 'yz', min(sg * TT, sg * s.XB), [('p', pts)], bc)
            m_f += al(s.add_lp('finger_' + side, bl, 'g_plate', dx))
        s.mass += [('2x m1 rack %gx%gx%g, 6061 hard anodized, ends drilled + tapped' % (RK, RK, s.RL), m_r, 'geometry'),
                   ('2x finger blade, flat, %.3f 6061, black anodized' % s.TB, m_f, 'geometry'),
                   ('2x rack carrier, %.2f 6061, %g long' % (s.TC, s.CL), m_c, 'geometry')]
        if s.size == 'gryp':
            s.mass.append(('palm camera, UVC 12x12 module + flex (numbers.py)', 15.0, 'est'))
        # ---- fasteners (counted; lengths from the stack, modelled)
        Tt = T
        AL = '7075-T6 anodized (Al screw, mass)' if s.size == 'mini' else 'A2-70'   # mini: aluminium screws where the load is low, to hold the 10% line
        s.AL = AL
        L_foot = 3 * Tt + (z2 - z1)
        if s.BENT:
            s.screw('spine foot -> bottom plate -> bar -> motor plate (tapped)', FB, 2, s._stock(L_foot, FB, tip=0.1), mat=AL)
        else:
            s.screw('spine -> POM bar (tapped along y), countersunk flush in the spine outer face', 'M3', 4, s._stock(T + 5.0, 'M3', exact_max=T + 5.0), head='flat', mat=AL)
        if len(sd_cs) == 4:
            s.screw('EduLite front (4 of 8x M3 on Ø41.5) through motor plate + standoff, flush under the plate', 'M3', 4, s._stock(T + 7 + Z_SD, 'M3', exact_max=T + 7 + Z_SD), head='flat', mat=AL)
        else:
            s.screw('EduLite front, at 14.5 / 194.5 deg: through motor plate + standoff, flush under the plate', 'M3', 2, s._stock(T + 7 + Z_SD, 'M3', exact_max=T + 7 + Z_SD), head='flat', mat=AL)
            s.screw('EduLite front, at 59.5 / 239.5 deg: from under the bottom plate through the bar', 'M3', 2,
                    s._stock(3 * T + (z2 - z1) + 7 + Z_SD, 'M3', exact_max=3 * T + (z2 - z1) + 7 + Z_SD), mat=AL)
        s.item('EduLite front standoffs', 'Ø7 / Ø3.2 x 7 round spacer, 6061 (bought; or turned)', 4, 0.0, 'mass in the standoff line')
        s.screw('top disc -> EduLite back face (3 of its 4x M3 depth 8 on Ø38.5, at 0/90/270; motor rotated +37 deg so holes land on 0/90/180/270)', 'M3', 3, s._stock(T + SHIM + 6.5, 'M3', exact_max=T + SHIM + 7.5), head='button', mat=AL)
        s.item('top disc shims', 'shim ring Ø3.2/Ø7, 1.0 + 0.1 / 0.2 (DIN 988), to make %.2f at assembly' % s.shim, 4, 0.3, 'est')
        s.screw('chuk tool plate -> top disc (tapped), countersunk in the tool plate top. x10, NOT the x8 of the spines' + ('. CUT TO 9.0 over all, or it presses on the motor' if s.size == 'mini' else ''), 'M3', 4, 10, head='flat', note='the tool half counts it (numbers.py: pad strip PCB + 4x M3)')
        s.fast[-1]['g'] = 0.0
        nh = 6 if s.size == 'gryp' else 3      # mini: 3 of the 6 (3.8 N.m cap; the pins carry the torque)
        s.nhub = nh
        s.screw('hub -> EduLite output (%d of 6x M4 depth 3)' % nh, 'M4', nh, 6, head='low', mat='12.9 black oxide')
        s.item('pinion -> shaft', 'spring pin ISO 8752 Ø%g x %g + Loctite 648' % ((2, 16) if R == 10 else (1.5, 12)), 1, 0.3, 'est')
        Lr = s._stock(s.CL + s.TB + 5.8, FR, exact_max=s.CL + s.TB + 6.0)
        s.le_rack = Lr - s.CL - s.TB                         # thread engaged in the rack end (countersunk head flush)
        s.screw('rack end: carrier + blade ear -> rack (tapped axially), countersunk flush in the carrier end', FR, 4, Lr, head='flat', mat='10.9 black oxide')
        s.screw('blade ear -> carrier (carrier drilled + tapped along x), heads on the blade inner face', s.FL, 4, s._stock(s.TB + 5.5, s.FL, exact_max=s.TB + 5.5), mat=AL)
        s.screw('jaw -> blade (tapped), heads under the pad', FJ, 4, 5, head='low', mat=AL)
        s.item('pads -> jaws', 'Loctite 406 + 770 primer (TPU to PA12)', 1, 0.2, 'est')
        if s.size == 'gryp':
            s.item('688ZZ seat', 'Loctite 641', 1, 0.0, '')

    def _stock(s, need, spec, tip=0.0, exact_max=None):
        """longest stock length that doesn't pass `exact_max` (or need + tip)."""
        stock = [3, 4, 5, 6, 8, 10, 12, 14, 16, 18, 20, 22, 25, 28, 30, 35, 40]
        lim = exact_max if exact_max is not None else need + tip
        return max(L for L in stock if L <= lim + 1e-6)

    def _body(s, d):
        rb = s.RB - d
        bar = lambda hx, z0, z1: [msph((sx * (hx - s.RB), sy * (s.HY - s.RB), z), rb) for sx in (-1, 1) for sy in (-1, 1) for z in (z0 + s.RB, z1 - s.RB)]
        zlo, zhi = s.zb0, max(s.zb1, s.zb0 + 2 * s.RB + 0.5)
        ztop = s.zs() - d
        flare = hull([mcyl((0, 0, zhi + 20.0), s.RCOL - d, 1.0, seg=96)] + bar(s.HX * 0.80, zlo, zhi))
        if s.SLEEVE:    # the shell stops at the flare top; the aluminium sleeve is the column
            return hull(bar(s.HX, zlo, zhi)) + flare
        col = mcyl((0, 0, zhi + 20.0), s.RCOL - d, ztop - zhi - 20.0, seg=96)
        return hull(bar(s.HX, zlo, zhi)) + col + flare

    def zfloor(s, x, y):
        """z of the shell's outer underside at (x, y) (modelled)."""
        rod = mbox(x - 0.05, y - 0.05, s.zb0 - 5, x + 0.05, y + 0.05, s.zb0 + 10) ^ s._body(0.0)
        return rod.bounding_box()[2]

    def _skin(s):
        T, W, FB = s.T, s.W, s.FB
        outer = s._body(0.0)
        shell = outer - s._body(W)
        if s.SLEEVE:
            shell -= mcyl((0, 0, s.zcol() - 0.5), s.RCOL - W, 5, seg=96)                          # open into the sleeve
            ri = s.RCOL - TUBE_T - 0.15
            lip = ring_m(ri - 1.2, ri, s.zcol() - 0.5, 3.5)                                      # spigot inside the sleeve
            for sy in (-1, 1):
                lip -= mbox(-s.SPW / 2 - 0.5, sy * (GY - 0.5), s.zcol() - 1, s.SPW / 2 + 0.5, sy * 40, s.zcol() + 4)
            lip -= mbox(-40, 3.5, s.zcol() - 1, -20, 12.5, s.zcol() + 4)                         # cable
            shell += lip
        else:
            shell -= mcyl((0, 0, s.ZT - W - 1), 25.0, W + 2, seg=96)                              # lid opening; the top disc sits on the lid
            for sy in (-1, 1):                                                                   # notches: the spine tabs key the halves (under the disc)
                shell -= mbox(-s.tab - 0.2, sy * 24.8, s.ZT - W - 1, s.tab + 0.2, sy * (GY + s.T + 0.3), s.ZT + 1)
            for sy in (-1, 1):                                                                   # flats: the spines show, flush
                shell -= mbox(-s.SPW / 2 - 0.2, sy * (GY - 0.2), s.zflat, s.SPW / 2 + 0.2, sy * 60, s.ZT - W - 0.2)
        # shell bolts: bosses from the floor to the bottom plate, counterbored from below
        hd, hh = HEAD[FB]
        s.cb = {}
        for x, y in s.pos['shell']:
            zf = s.zfloor(x, y)
            zcb = zf + hh + 0.4
            rb = CLR[FB] / 2 + 1.6
            shell += mcyl((x, y, zf - 1), rb, -zf + 1, seg=32) ^ outer
            shell -= mcyl((x, y, zf - 2), CLR[FB] / 2, 20, seg=24)
            shell -= mcyl((x, y, zf - 2), hd / 2 + 0.3, zcb - zf + 2, seg=32)
            s.cb[(x, y)] = zcb
        L = s._stock(s.z3 - max(s.cb.values()), FB, exact_max=s.z3 - max(s.cb.values()))
        s.screw('shell half -> bottom plate -> bar -> motor plate (tapped), from below, counterbored', FB, 4, L, mat=s.AL)
        s.L_shell = L
        # crossbar ends: a Ø3 dowel across the split, in a boss on each half
        xd, zd = s.HX - W - 3.0, (s.zb0 + max(s.zb1, s.zb0 + 2 * s.RB + 0.5)) / 2
        for sx in (-1, 1):
            shell += (mcyl((sx * xd, -5, zd), 3.5, 10, 'y', seg=32) ^ outer)
            shell -= mcyl((sx * xd, -4, zd), 1.5, 8, 'y', seg=24)
        s.item('shell halves: crossbar-end dowels', 'dowel pin Ø3 m6 x 8, ISO 8734 (press in shell_a, slip in shell_b)', 2, 0.44, 'est')
        s.pos['dowel'] = [(sx * xd, zd) for sx in (-1, 1)]
        xs = s.TRAVEL + s.XB + 1.5
        shell -= mbox(-xs, -s.FW / 2 - 1.0, s.zb0 - 1, xs, s.FW / 2 + 1.0, s.zb0 + W + 1)        # jaw slot
        if s.size == 'gryp':
            shell -= mcyl((0, -21.5, s.zb0 - 1), 3.5, W + 2)          # 8 mm camera module: clear of the blades when closed
            s.add('cam_lens', cyl(0, -21.5, s.zb0 + 0.3, 3.2, 1.5), 'g_lens', m=None)
        big = 500.0
        for nm, half in (('shell_a', mbox(-big, -big, -big, big, -0.2, big)), ('shell_b', mbox(-big, 0.2, -big, big, big, big))):
            hm = shell ^ half
            s.add(nm, hm, 'g_shell')
            s.mass.append(('%s, PA12 MJF, %.1f mm wall, bosses' % (nm, W), vol(hm) * RHO['pa12'], 'mesh volume'))
        FJ = s.FJ
        hdj, _ = HEAD[FJ]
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
            for z in s.zj:       # jaw screws: counterbore from the pad seat, through to the tapped blade, tip relief beyond it
                a, b = X(xi + 0.6), X(xi + 0.6 + 2.3)
                jaw -= mbox(min(a, b), -(hdj / 2 + 0.2), z - (hdj / 2 + 0.2), max(a, b), hdj / 2 + 0.2, z + hdj / 2 + 0.2) ^ \
                    mcyl((min(a, b) - 1, 0, z), hdj / 2 + 0.2, abs(b - a) + 2, 'x', seg=32)
                c0 = min(X(xi), X(s.XB + 1.2))
                jaw -= mcyl((c0, 0, z), CLR[FJ] / 2, abs(X(s.XB + 1.2) - X(xi)), 'x', seg=24)
            s.add('jaw_' + side, jaw, 'g_shell', dx); s.add('pad_' + side, pad, 'g_warm', dx)
            s.mass.append(('jaw_%s, PA12 MJF' % side, vol(jaw) * RHO['pa12'], 'mesh volume'))
            s.mass.append(('pad_%s, TPU 95A' % side, vol(pad) * RHO['tpu'], 'mesh volume'))
        # fasteners, counted: one line per joint group
        for fz in s.fast:
            if fz['qty'] and fz['g']:
                s.mass.append(('fasteners: %s (%dx %s)' % (fz['joint'], fz['qty'], fz['spec']), fz['qty'] * fz['g'], 'est (BOM count)'))

    def heads(s):
        """screw heads / tips as solids (not in the loon), for the interference check: (name, manifold, dx)."""
        out = []
        FB, FR = s.FB, s.FR
        hd, hh = HEAD[FB]
        for x, y in s.pos['foot']:
            out.append(('head foot bolt', mcyl((x, y, -s.T - hh), hd / 2, hh, seg=24), 0.0))
            out.append(('tip foot bolt', mcyl((x, y, s.z3), CLR[FB] / 2 - 0.2, max(s._stock(3 * s.T + s.z2 - s.z1, FB, tip=0.1) - (3 * s.T + s.z2 - s.z1), 0) + 0.01, seg=24), 0.0))
        for x, y in s.pos['sd_hd']:
            out.append(('head standoff screw (low)', mcyl((x, y, s.z2 - 2.0), 2.75, 2.0, seg=24), 0.0))
        for x, y in s.pos['sd_thru']:
            out.append(('head standoff thru-bolt', mcyl((x, y, -3.0), 2.75, 3.0, seg=24), 0.0))
        for x, y in s.pos.get('shell', []):
            out.append(('head shell bolt', mcyl((x, y, s.cb[(x, y)] - hh), hd / 2, hh, seg=24), 0.0))
        hdr, hhr = HEAD[FR]
        hdl, hhl = HEAD[s.FL]
        for sg, sy, side in ((-1, 1, 'l'), (1, -1, 'r')):
            xo = sg * (s.XB + s.CL)
            for z in s.zl:
                xi = sg * TT
                out.append(('head carrier screw ' + side, mcyl((min(xi, xi - sg * hhl), sy * s.yc, z), hdl / 2, hhl, 'x', seg=24), sg * s.q))
        return out

    def posed(s, name):
        """manifold twin of an item, posed at the current opening (None if the item has none)."""
        for nm, kind, payload, mat, dx, rot in s.items:
            if nm == name:
                m = s.mf.get(nm)
                return None if m is None else (m.translate([dx, 0, 0]) if dx else m)


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('--size', default='gryp', choices=list(SIZES)); ap.add_argument('--open', type=float, default=None)
    ap.add_argument('--out', default='.'); ap.add_argument('--flip', action='store_true'); ap.add_argument('--bare', action='store_true')
    A = ap.parse_args()
    if A.size == 'mini':
        raise SystemExit("gryp4.py stopped: the mini's spine now comes from arm/tool/fab4/mini/ref/spine_formed.loon. This generator would build it without its bend relief and overwrite the do-not-cut notes.")
    g = Gryp4(A.size, A.open)
    os.makedirs(A.out, exist_ok=True)
    src = MATS + g.loon(A.out, prefix='h', tag=A.size + '4', skip=('shell_a', 'shell_b') if A.bare else (), **(FLIP if A.flip else {}))
    fn = os.path.join(A.out, A.size + '4.loon')
    open(fn, 'w').write(src)
    print(fn)
    for line, grams, how in g.mass:
        print('  %-70s %6.1f g  (%s)' % (line[:70], grams, how))
    print('  %-70s %6.1f g   (%.0f with the tool half)' % ('TOTAL without the chuk tool half', g.total(), g.total() + 38))
