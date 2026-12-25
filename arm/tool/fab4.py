"""Fab package for gryp D (gryp4.py), the first prototype order. Nothing here orders, uploads or quotes anything.

Writes arm/tool/fab4/<size>/ (size = gryp, mini):
  laser/<part>_<t>mm_<material>.dxf / .svg   one per unique laser part (R12, mm, layer CUT; spine also BEND), true circles
                                             for interior holes, polylines for outlines; the spine is its flat pattern (est)
  print/<part>.stl                           PA12 MJF shell halves and jaws, TPU 95A pads, in the gripper's frame (mm)
  ref/spine_formed.stl                       the bent spine as modelled (sharp corner), for a 3D upload if the shop wants one
  BOM.md          laser parts (+ services), printed parts, bought parts, secondary ops, every fastener by length
  ASSEMBLY.md     order of assembly
  DFM.md          SendCutSend laser rules (sourced / unconfirmed labelled), MJF rules, every violation found
  INTERFERENCE.txt  manifold intersections between all solids (and screw heads) at open 0 and full open

    uv run -q --with numpy --with manifold3d python -P arm/tool/fab4.py      (from a scratch dir; -P: numbers.py shadows the stdlib)
"""
import collections
import itertools
import math
import os

import numpy as np   # noqa: before the path insert
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'rig'))
import gryp4 as G4
import gryp3 as G3
import elbow_rig as ER      # R12 DXF / SVG writers
from manifold3d import CrossSection, JoinType

OUT = os.path.join(HERE, 'fab4')

# ---------------------------------------------------------------- shop rules
# SendCutSend, fetched 2026-12-17 (sendcutsend.com/materials/6061-aluminum and its education pages via search):
SCS_6061 = {   # thickness (mm): (anodize, countersink, hardware, tapping)  -- from the 6061 material page
    1.02: (0, 0, 1, 0), 1.60: (1, 0, 1, 1), 2.03: (1, 0, 1, 1), 2.54: (1, 0, 1, 1), 3.18: (1, 1, 1, 1),
    4.75: (1, 1, 1, 1), 6.35: (1, 1, 1, 1), 8.0: (1, 1, 1, 1), 9.5: (1, 1, 1, 1), 12.7: (1, 1, 1, 1)}
SCS_5052 = {   # NOT fetched (unconfirmed): thicknesses and services assumed like 6061; bending assumed offered on 5052
    1.02: (1, 0, 1, 0), 1.60: (1, 0, 1, 1), 2.03: (1, 0, 1, 1), 2.29: (1, 0, 1, 1), 3.18: (1, 1, 1, 1), 4.75: (1, 1, 1, 1), 6.35: (1, 1, 1, 1)}
RULES = [
    ('min hole and min bridge = 50% of thickness', 'SendCutSend education (designing parts to pass DFM), via search: "Minimum hole size = 50% of material thickness. Minimum bridge width = 50%"', 'sourced'),
    ('holes no smaller than the thickness; holes 1.5-2x thickness from edges', '6061 material page (guidance, not a hard limit)', 'sourced'),
    ('min part .25" x .375" (6.35 x 9.53) for instant pricing', '6061 material page / search', 'sourced'),
    ('6061 stock .040 .063 .080 .100 .125 .187 .250 ... ; countersink only from .125; tapping from .063; anodize from .063', '6061 material page', 'sourced'),
    ('per-thickness min hole / min bridge table for 6061', 'not on the page as fetched', 'UNCONFIRMED: the 50% rule is used'),
    ('5052 stock, bending service, min flange length, inside bend radius, K-factor', 'not fetched', 'UNCONFIRMED: flat pattern uses ri = T, K = 0.45 (est); check the bending guide / upload a 3D model'),
    ('tap hole sizes SendCutSend expects (M2.5 / M3) and max tapped length vs thickness', 'not fetched', 'UNCONFIRMED: holes drawn at ISO tap-drill size'),
    ('hardware (PEM) in 6061-T6', 'page lists hardware for most thicknesses', 'not used in this design'),
]
MJF = [('min wall 1.0 mm (PA12 MJF)', 'est: common MJF service guidance, not fetched'),
       ('min hole Ø1.0, holes < Ø2 under-size ~0.1-0.2', 'est'),
       ('screw boss wall >= 1.5 mm around a clearance hole', 'est (no heat-set inserts: every screw lands in tapped aluminium, except the gryp spine ties, tapped into POM, est, no check row)'),
       ('TPU 95A pads: min wall 1.0 mm', 'est')]
MAT = {'6061': '6061-T6 aluminium, black anodize (type II)', '5052': '5052-H32 aluminium, bent, black anodize (type II)'}
# 5052 hole-to-bend: hole edge >= 2 T beyond the inside bend radius (rule of thumb, est, UNCONFIRMED for SendCutSend)


def stock_ok(mat, t):
    tab = SCS_6061 if mat == '6061' else SCS_5052
    k = min(tab, key=lambda v: abs(v - t))
    return (k, tab[k]) if abs(k - t) < 0.06 else (None, None)


# ---------------------------------------------------------------- 2D -> DXF items
def is_interior(lp, c):
    """a cut circle drawn as a true CIRCLE: fully inside the part and touching no other cut."""
    circ = CrossSection.circle(c[3], 96).translate([c[1], c[2]])
    body = G4._cs(lp.add)
    if (circ - body).area() > 1e-6:
        return False
    others = [p for p in lp.cut if p is not c]
    return not others or (circ ^ G4._cs(others)).area() < 1e-6


def lp_items(lp, extra_cs=None):
    """CUT-layer items (lines + circles) for one flat part, in its (u, v) plane."""
    circles = [c for c in lp.cut if c[0] == 'c' and is_interior(lp, c)]
    rest = [p for p in lp.cut if p not in circles]
    cs = G4._cs(lp.add)
    if extra_cs is not None:
        cs = cs + extra_cs
    if rest:
        cs = cs - G4._cs(rest)
    items = []
    for poly in cs.to_polygons():
        P = [tuple(map(float, p)) for p in poly]
        for a, b in zip(P, P[1:] + P[:1]):
            items.append(('line', a, b))
    for c in circles:
        items.append(('circle', (c[1], c[2]), c[3]))
    return items, circles, cs


def write_part(dirn, base, items, title, bend=None):
    x0, y0, x1, y1 = ER.bounds(items)
    ents = ER.dxf_entities(items, -x0, -y0)
    if bend:
        ents += ER.dxf_entities(bend, -x0, -y0, layer='BEND')
    ER.write_dxf(os.path.join(dirn, base + '.dxf'), ents)
    ER.write_svg(os.path.join(dirn, base + '.svg'), [(items + (bend or []), -x0, -y0)], x1 - x0, y1 - y0, title)
    return x1 - x0, y1 - y0


def spine_flat(g):
    """flat pattern of the bent spine (est: ri = T, K = 0.45), u = x, v = along the part."""
    T, ri, K = g.T, g.T, 0.45
    BA = math.pi / 2 * (ri + K * T)
    web = g.lps['spine_b'][0]
    FX = 5.0
    Lf = (G4.GY - ri) - g.yf                     # foot flat beyond the bend
    vz = lambda z: z - ri                        # web: v = z - ri
    add = [('r', -g.SPW / 2, T, g.SPW / 2, vz(g.ztop)), ('r', -FX, -BA, FX, T + 0.01),
           ('r', -g.tab, vz(g.ztop - 1), g.tab, vz(g.ZD)), ('r', -FX, -BA - Lf, FX, -BA + 0.01)]
    ybf = g.pos['foot'][1][1]
    cut = [('r', p[1], vz(p[2]), p[3], vz(p[4]), p[5]) for p in web.cut]
    # the foot bolt hole is NOT cut: it sits 0.9 T from the bend tangent (shops want >= 2 T + ri). Match-drill it after bending,
    # through the bottom plate's hole as the guide (ASSEMBLY.md).
    lp = G4.LP('spine', '5052', T, 'xy', 0.0, add, cut)
    bend = [('line', (-FX, -BA / 2), (FX, -BA / 2))]
    return lp, bend, dict(BA=BA, Lf=Lf, web_flat=vz(g.ztop), flange_outer=G4.GY + T - g.yf)


# ---------------------------------------------------------------- DFM
def opening_loss(cs, w):
    o = cs.offset(-w / 2, JoinType.Round, 2.0, 32).offset(w / 2, JoinType.Round, 2.0, 32)
    loss = cs - o
    bad = []
    for piece in loss.decompose():
        if piece.area() > 0.3 * w * w:
            b = piece.bounds()
            bad.append(((b[0] + b[2]) / 2, (b[1] + b[3]) / 2, piece.area()))
    return bad


def hole_web(lp, c, cs_all):
    """smallest web around a cut circle (to the outline or another cut), by bisection, mm."""
    solid_plus = cs_all + CrossSection.circle(c[3], 96).translate([c[1], c[2]])
    lo, hi = 0.0, 4.0 * lp.t
    for _ in range(18):
        mid = (lo + hi) / 2
        ring = CrossSection.circle(c[3] + mid, 96).translate([c[1], c[2]])
        if (ring - solid_plus).area() > 1e-4:
            hi = mid
        else:
            lo = mid
    return lo


def dfm_laser(name, lp, cs, size_wh, flat_notes=()):
    T = lp.t
    out, viol = [], []
    k, svc = stock_ok(lp.mat, T)
    if k is None:
        viol.append('%s: %.3f mm is not a %s stock thickness at SendCutSend' % (name, T, lp.mat))
    else:
        an, cs_ok, hw, tap = svc
        taps = [c for c in lp.cut if len(c) > 4 and str(c[-1]).startswith('tap')]
        css = [c for c in lp.cut if len(c) > 4 and str(c[-1]).startswith('cs')]
        if taps and not tap:
            viol.append('%s: tapping not offered at %.2f mm' % (name, T))
        if css and not cs_ok:
            viol.append('%s: countersinking not offered at %.2f mm' % (name, T))
        if not an:
            viol.append('%s: anodizing not offered at %.2f mm' % (name, T))
        out.append('stock %.2f mm %s: anodize %s, countersink %s, tapping %s (%s)' % (
            k, lp.mat, 'yes' if an else 'no', 'yes' if cs_ok else 'no', 'yes' if tap else 'no', 'sourced' if lp.mat == '6061' else 'UNCONFIRMED for 5052'))
    w, h = size_wh
    if min(w, h) < 6.35 or max(w, h) < 9.53:
        viol.append('%s: %.1f x %.1f is under the .25" x .375" instant-quote minimum' % (name, w, h))
    for c in lp.cut:
        if c[0] != 'c':
            continue
        d = 2 * c[3]
        tag = c[4] if len(c) > 4 else ''
        if d < 0.5 * T - 1e-6:
            viol.append('%s: hole Ø%.2f < 50%% T (%.2f) [%s]' % (name, d, 0.5 * T, tag))
        elif d < T - 1e-6:
            out.append('hole Ø%.2f at (%.1f, %.1f) [%s] is under T = %.2f: below the 6061 page guidance, above the 50%% rule' % (d, c[1], c[2], tag, T))
        if not is_interior(lp, c):
            out.append('hole Ø%.2f at (%.1f, %.1f) [%s] breaks an edge or joins another cut: per-hole web check skipped, covered by the whole-part 50%% T web check below' % (d, c[1], c[2], tag))
            continue
        web = hole_web(lp, c, cs)
        if web < 0.5 * T - 0.02:
            viol.append('%s: web %.2f mm next to the Ø%.2f hole at (%.1f, %.1f) [%s] < 50%% T (%.2f)' % (name, web, d, c[1], c[2], tag, 0.5 * T))
        elif web < 1.5 * T - 0.02:
            out.append('web %.2f next to Ø%.2f at (%.1f, %.1f) [%s] is under the recommended 1.5 T = %.2f (ok by the 50%% rule)' % (web, d, c[1], c[2], tag, 1.5 * T))
    for x, y, a in opening_loss(cs, 0.5 * T):
        viol.append('%s: web narrower than 50%% T (%.2f) near (%.1f, %.1f), %.1f mm2' % (name, 0.5 * T, x, y, a))
    out += list(flat_notes)
    return out, viol


# ---------------------------------------------------------------- interference
WHITELIST = {frozenset(('pinion', 'rack_l')): 'gear mesh (the pinion twin is its tip cylinder)',
             frozenset(('pinion', 'rack_r')): 'gear mesh (the pinion twin is its tip cylinder)',
             frozenset(('el05', 'el05_conn')): 'connector block is part of the EduLite',
             frozenset(('bearing_688', 'pinion')): 'Ø8 shaft in the 688ZZ bore (fit; facet noise)'}


def interference(size):
    L = []
    for lab, op in (('open 0 (closed)', 0.0), ('full open', None)):
        g = G4.Gryp4(size, op, detail=False)
        names = [n for n, *_ in g.items if g.mf.get(n) is not None]
        P = {n: g.posed(n) for n in names}
        n_pairs = n_hit = 0
        for a, b in itertools.combinations(names, 2):
            n_pairs += 1
            v = (P[a] ^ P[b]).volume()
            if v > 0.05:
                why = WHITELIST.get(frozenset((a, b)))
                L.append('%-16s %-16s %-16s %8.2f mm3  %s' % (lab, a, b, v, 'intended: ' + why if why else 'INTERFERENCE'))
                n_hit += 0 if why else 1
        for hn, hm, dx in g.heads():
            hm = hm.translate([dx, 0, 0])
            for n in names:
                n_pairs += 1
                v = (hm ^ P[n]).volume()
                if v > 0.05:
                    L.append('%-16s %-28s %-16s %8.2f mm3  INTERFERENCE' % (lab, hn, n, v)); n_hit += 1
        if op == 0.0:
            gap = min((P['pad_l'] ^ P['pad_r']).volume(), 1e9)
            L.append('%s: jaws closed to 0: pad_l ^ pad_r %.3f mm3, jaw_l ^ jaw_r %.3f mm3, finger_l ^ finger_r %.3f mm3'
                     % (lab, gap, (P['jaw_l'] ^ P['jaw_r']).volume(), (P['finger_l'] ^ P['finger_r']).volume()))
        L.append('%s: %d pairs checked (incl. %d screw heads), %d unintended overlaps > 0.05 mm3' % (lab, n_pairs, len(g.heads()), n_hit))
    return L


# ---------------------------------------------------------------- package
def ops_list(g):
    FR, R = g.FR, g.R
    o = [('racks', 2, 'cut the bought m1 rack to %g; drill + tap 2x %s x 8 deep axially in the inner end at %g mm from the back face, %g mm either side of mid-height; hard anodize (type III), black'
          % (g.RL, FR, g.yb - g.yc, g.dr)),
         ('carriers', 2, 'laser part, then: drill 2x Ø%.1f through along the %g length at z %+.2f / %+.2f (rack centre +-%g), countersink 90 deg Ø%.1f at the outer end; drill + tap 2x %s x 6 from the inner end at z %g / %g; all on the %.2f mid-plane; anodize after'
          % (G4.CLR[FR], g.CL, g.zrs - g.dr, g.zrs + g.dr, g.dr, {'M2': 3.8, 'M2.5': 4.7}[FR] + 0.2, g.FL, g.zl[0], g.zl[1], g.TC)),
         ('pinion', 1, 'steel m1 %dT, bore Ø8 H7: cross-drill Ø%g through pinion + shaft at assembly for the spring pin' % (round(2 * R), 2 if R == 10 else 1.5)),
         ('shaft', 1, 'Ø8 h6 ground steel, cut to %.1f, chamfer both ends' % (g.zm - 1.5 - g.zbr)),
         ('hub', 1, 'turned 6061: Ø32 x 6, flat top (the EduLite output is level, no spigot), Ø8 press bore from below (H7 -0.015 interference, est), %dx Ø4.5 on Ø24 with Ø7.5 x 2.4 counterbores from below, 3x Ø4 E8 (+0.02 / +0.038) reamed holes 3.3 deep from the top on Ø17.7 +-0.02 at 30/150/270 deg, true to the Ø8 bore: the EduLite brings its own pins and only they centre the hub (measure them first); mask the pin holes and the bore; black anodize' % g.nhub),
         ('POM bars', 2, 'machine from POM-C sheet: %.0f x %.2f x %.2f (+0/-0.02 on the %.2f height: it sets the rack running clearance), drill the stack-bolt holes (Ø%.1f) at %s%s' % (2 * g.PL, g.bar_t, g.z2 - g.z1, g.z2 - g.z1, G4.CLR[g.FB], ', '.join('(%.1f, %.1f)' % p for p in g.pos['foot'] + g.pos['shell'] + g.pos['sd_thru'] if p[1] > 0), '' if g.BENT else '; tap 2x M3 x 5.5 into the outer face at x +-6, mid-height (spine ties)')),
         ('688ZZ seat', 1, 'bottom plate Ø16.0 laser bore: check the fit; Loctite 641 retains the bearing (axial load ~0: the two racks cancel the separating force)')]
    if g.size == 'mini':
        o.append(('motor plate', 1, 'countersink the two holes at 14.5 / 194.5 deg 90 deg, Ø6.3 on the UNDERSIDE (rack side), so the M3 flat heads sit flush: the racks run right under them (the laser shop does not countersink 2 mm sheet)'))
    if g.SLEEVE:
        o.append(('sleeve', 1, 'cut the 2.5" x 0.049" 6061-T6 tube to %.1f (square, deburr), black anodize' % (g.ZT - G4.DECK_T - g.zcol() - 1.0)))
    o.append(('chuk tool plate', 1, 'chuk v3 tool plate Ø48 x 7, 7075 (drawing and file: ../../gryp-chuk-plate.loon / .stl, sizes to hold: ../../gryp-chuk-plate.md): 4x Ø3.4 countersunk 90 deg at r %.1f, %s deg, heads 0.9 under the top in a Ø6.2 counterbore; 3x Ø6.5 x 2.5 pockets in the underside at r %.2f, 0/90/270 deg (the disc button heads); 0.8 deep pocket r 17-23 for the pad PCB ring, which covers the screw heads (the pogo pins wipe r 17.6-22.4); cable slot under the ring at 180 deg (r 19-22, y +4..+12)'
              % (G4.R_TP, '/'.join('%g' % a for a in G4.A_TP), G4.R_BK)))
    return o


def bought(g):
    R, RK = g.R, g.RK
    b = [('EduLite 05 (RobStride EL05) actuator', 1, 'RobStride / distributor', 'clock it so the connector faces 217 deg: the back holes then sit at 0/90/180/270, the front ones at 14.5 + 45k'),
         ('m1 rack, 6061 aluminium, %gx%g, pitch line %g from the back (verify), >= %.0f long' % (RK, RK, RK - 1, g.RL), 2, 'gear stock house (KHK / MISUMI / RS type)', 'cut + secondary op, see Secondary ops'),
         ('m1 spur pinion %dT, steel, 20 deg, bore Ø8 H7, face >= %g, hubless (or hub turned off)' % (round(2 * R), RK), 1, 'gear stock house', ''),
         ('ground shaft Ø8 h6, steel', 1, 'MISUMI / McMaster type', 'cut to length'),
         ('688ZZ ball bearing 8 x 16 x 5', 1, 'bearing distributor', ''),
         ('round spacer Ø7 / Ø3.2 x 7, aluminium', 4, 'McMaster / standoff supplier', 'EduLite front standoffs (or turn from Ø7 rod)'),
         ('POM-C sheet %g mm (for the bars)' % (12 if RK == 10 else 10), 1, 'plastics stockist', 'machined to the bar height'),
         ('thermal gap pad 3 W/mK, 2.5 mm, ~45 x 41 strips x2 (EduLite can to spines)', 1, 'electronics distributor (Bergquist / t-Global type)', 'est'),
         ('Loctite 641 / 648 / 243 / 222, Loctite 406 + 770 primer', 1, 'MRO', '')]
    if g.SLEEVE:
        b += [('6061-T6 round tube 2.5" OD x 0.049" wall', 1, 'metals stockist (McMaster / OnlineMetals type)', 'cut to length, anodized'),
              ('thermal gap pad 1 mm, strips spines to sleeve', 1, 'electronics distributor', 'est')]
    if g.size == 'gryp':
        b.append(('UVC camera module 12 x 12 with 8 mm lens', 1, 'Arducam type', 'palm camera; its mount is still open'))
    return b


def assembly(g):
    FB, FR = g.FB, g.FR
    sd = ('4x M3 flat heads from the motor plate UNDERSIDE through the plate and the standoffs into the EduLite front (59.5 + 90k deg)'
          if g.size == 'gryp' else '2x M3 flat heads from the motor plate UNDERSIDE at 14.5 / 194.5 deg (the 59.5 / 239.5 deg pair comes in step 8, through the bar)')
    S = [
        'Secondary ops first (BOM: Secondary ops): racks cut, end-tapped and hard anodized; carriers drilled / tapped / countersunk; POM bars machined; hub turned; shaft cut.',
        'Hub: press the Ø8 shaft into the hub from below (its end 1.5 below the hub top). Slide the pinion on to its height (bottom face %.2f above the bottom plate underside, i.e. 0.2 over the bottom plate), Loctite 648, cross-drill and drive the spring pin.' % (g.z1 + 0.2),
        'Hub to the EduLite output: on to its own three Ø4 pins, then %dx M4 x 6 low heads (Loctite 243) up into the output, 2.1 - 2.7 into its 3.0 deep holes. Clock the EduLite so its connector faces 217 deg.' % g.nhub,
        'Motor plate: put the 4 standoffs on the EduLite front, the motor plate under them, %s. Loctite 243.' % sd,
        'Spines: stick the gap pads on the EduLite can, slide each spine on: the motor plate tab drops into the spine slot.' + ('' if g.BENT else ' (gryp: the 4 spine-to-bar M3 flat heads go in at step 8, once the bars are in.)'),
        'Bottom plate: Loctite 641 the 688ZZ into its bore, top face 0.1 proud of the plate top.',
        'Fingers: on each rack, lay the blade ear on the rack\'s inner end and the carrier behind it; 2x %s flat heads (10.9, Loctite 222) through carrier + ear into the rack end; 2x %s from the blade side into the carrier.' % (FR, g.FL),
        'Rack stack: POM bars on the bottom plate, racks between pinion side and bar (blades down through the plate slots), both jaws at the closed mark with the pinion at its zero; close with the motor plate / EduLite sub-assembly (shaft into the 688ZZ). %s%s. Check: racks slide with 0.2 z / 0.3 y running clearance, no binding over the stroke.' % ('Foot bolts: clamp each bent spine in place, match-drill its foot Ø%.1f through the bottom plate hole (the hole is left out of the flat pattern: it is too close to the bend to cut), deburr; then %s up through foot + bottom plate + bar into the tapped motor plate' % (G4.CLR[FB], FB) if g.BENT else 'Spine ties (4x M3 x 8 flat heads through the spines into the tapped POM bars)', '; mini: 2x M3 through-bolts from under the bottom plate through the bar and motor plate into the standoffs at 56 / 236 deg' if g.size == 'mini' else ''),
        'Jaws: slide each PA12 jaw on its blade, 2x %s x 5 low heads from the pad seat into the tapped blade; bond the TPU pads (770 primer, then 406).' % g.FJ,
        'Shell: XT30(2+2) plug into the EduLite: wires soldered to leave upwards, not straight out (2 mm between the cups and the column); lead up and round to the notch at 160 deg. Press the Ø3 dowels into shell_a\'s crossbar-end bosses; close shell_a and shell_b round the frame; 4x %s x %g from below through the bosses into the tapped motor plate.' % (FB, g.L_shell),
    ]
    if g.SLEEVE:
        S.append('Column: slide the sleeve down over the spines (gap pads on the spines\' outer faces) onto the flare, over the shell\'s spigot lip; drop the deck ring on the spine shoulders (tabs in its notches, cable notch at 180 deg).')
    S += ['Top disc: 3 shim stacks (%.2f nominal; shim so the disc lands on the %s without rocking) on the EduLite back face, the disc on top (spine tabs in its rim notches, cable through the notch), 3x M3 button heads at 0 / 90 / 270 deg into the back face.' % (g.shim, 'deck ring' if g.SLEEVE else 'shell lid'),
         ('Chuk tool plate: wire the EduLite lead to the pad strip through the tool-plate hole, then 4x M3 x 10 flat heads **cut to 9.0 over all** down into the tapped disc. Never the full 10: it comes out of the 2 mm disc and presses 0.7 into the motor\'s back, and the plate isn\'t tight. Cut, it ends 0.3 before the motor. No washer instead, the heads are sunk. M3 x 8 would hold on less than 2 mm of thread. Measure each one before fitting.' if g.size == 'mini' else
          'Chuk tool plate: wire the EduLite lead to the pad strip through the tool-plate hole, then 4x M3 x 10 flat heads down into the tapped disc. The plate is 7 thick: M3 x 8 (the spines\' screws, or an older list) would hold on less than 2 mm of thread. Measure one before fitting: 10 long over all.'),
          'Bench check before firmware: turn by hand 0 to full open, no rub; then the firmware caps (gryp mini peak 3.8 N.m, jaw speed cap, metal <= 60 C).']
    return S


def write_size(size):
    if size == 'mini':
        raise SystemExit("fab4.py stopped: the mini's spine now comes from arm/tool/fab4/mini/ref/spine_formed.loon. This generator would build it without its bend relief and overwrite the do-not-cut notes.")
    g = G4.Gryp4(size, 0.0, detail=False)
    d = os.path.join(OUT, size)
    for sub in ('laser', 'print', 'ref'):
        os.makedirs(os.path.join(d, sub), exist_ok=True)
    # ---- laser parts (unique)
    uniq = collections.OrderedDict()
    for name, lps in g.lps.items():
        lp = lps[0]
        key = lp.part
        if key not in uniq:
            uniq[key] = [name, lps, 0]
        uniq[key][2] += 1
    laser_rows, dfm_rows, viol = [], [], []
    for key, (name, lps, qty) in uniq.items():
        lp = lps[0]
        bend, flat_notes = None, []
        if key == 'spine' and g.BENT:
            lp, bend, fd = spine_flat(g)
            flat_notes = ['flat pattern (est, UNCONFIRMED shop bend data): inside radius %.2f, K 0.45, bend allowance %.2f; foot flange %.2f outside, %.2f flat beyond the bend; web flat %.1f'
                          % (g.T, fd['BA'], fd['flange_outer'], fd['Lf'], fd['web_flat']),
                          'RESOLVED: the foot bolt hole (edge %.2f mm = %.1f T from the bend tangent, under the usual 2 T + ri) is left out of the flat pattern and match-drilled after bending through the bottom plate hole (ASSEMBLY.md, rack stack step).' % (g.foot_bend_gap, g.foot_bend_gap / g.T)]
            m = g.mf[name]
            me = m.to_mesh()
            G3.write_stl(os.path.join(d, 'ref', 'spine_formed.stl'), np.asarray(me.vert_properties)[:, :3], np.asarray(me.tri_verts))
        items, circles, cs = lp_items(lp)
        base = '%s_%.3fmm_%s' % (key, lp.t, lp.mat)
        wh = write_part(os.path.join(d, 'laser'), base, items, '%s %.3f mm %s x%d' % (key, lp.t, lp.mat, qty), bend)
        taps = collections.Counter(c[4] for c in lp.cut if len(c) > 4 and str(c[4]).startswith('tap'))
        css = collections.Counter(c[4] for c in lp.cut if len(c) > 4 and str(c[4]).startswith('cs'))
        svc = ', '.join(['tap %dx %s' % (n, t[4:]) for t, n in taps.items()] + ['countersink %dx %s (%s)' % (n, t[3:], '; '.join(lp.notes) or 'top') for t, n in css.items()] +
                        (['bend 90 deg (1)'] if key == 'spine' and g.BENT else []) + ['black anodize'])
        laser_rows.append((key, base, MAT[lp.mat], lp.t, qty, wh, svc, '; '.join(n for n in lp.notes if 'secondary' in n)))
        out, v = dfm_laser(key, lp, cs, wh, flat_notes)
        dfm_rows.append((key, base, out)); viol += v
    # ---- printed parts
    prn = []
    for nm in ('shell_a', 'shell_b', 'jaw_l', 'jaw_r', 'pad_l', 'pad_r'):
        m = g.mf[nm]
        me = m.to_mesh()
        G3.write_stl(os.path.join(d, 'print', nm + '.stl'), np.asarray(me.vert_properties)[:, :3], np.asarray(me.tri_verts))
        b = m.bounding_box()
        prn.append((nm, 'PA12 MJF, dyed black' if not nm.startswith('pad') else 'TPU 95A (MJF or FDM), amber', m.volume() / 1000.0, (b[3] - b[0], b[4] - b[1], b[5] - b[2])))
    # MJF checks (modelled numbers)
    hdj = G4.HEAD[g.FJ]
    mjf = [('shell wall', g.W, 1.0), ('shell boss wall round the %s clearance' % g.FB, 1.6, 1.5),
           ('gryp spigot lip' if g.SLEEVE else 'lid ring between the spine-tab notches', 1.2 if g.SLEEVE else g.W, 1.0),
           ('crossbar-end dowel boss wall', 3.5 - 1.5, 1.0),
           ('jaw: under the screw counterbore (pad seat side)', (G4.TT - 0.15) - (1.5 + 0.6 + 2.3), 1.0),
           ('jaw: back wall behind the blade pocket', 2.2 - 0.15, 1.0),
           ('jaw: back wall left by the screw-tip relief', 2.2 - 1.2, 1.0),
           ('TPU pad thickness', 2.1, 1.0)]
    for nm_, v_, lim in mjf:
        if v_ < lim - 1e-6:
            viol.append('MJF: %s %.2f < %.1f' % (nm_, v_, lim))
    # ---- BOM
    L = []; w = L.append
    w('# gryp D %s - prototype fab package, bill of materials (one gripper)' % ('gryp' if size == 'gryp' else 'gryp mini'))
    w('')
    w('Generated by `fab4.py` from `gryp4.py` (closed pose). Nothing is ordered or quoted. modelled = from the geometry, est = assumption, TBC = measure on the part.')
    w('')
    w('## Laser parts (SendCutSend)')
    w('')
    w('| part | file (laser/) | material | t mm | qty | flat size mm | services | after |')
    w('|---|---|---|---:|---:|---|---|---|')
    for key, base, mat, t, qty, wh, svc, sec in laser_rows:
        w('| %s | %s.dxf | %s | %.3f | %d | %.1f x %.1f | %s | %s |' % (key, base, mat, t, qty, wh[0], wh[1], svc, sec or ''))
    w('')
    w('Tapped holes are drawn at ISO tap-drill size (M2.5 Ø2.05, M3 Ø2.5): redraw at SendCutSend\'s listed size when ordering (UNCONFIRMED).')
    w('The spine DXF is a flat pattern from an assumed bend (inside radius = T, K 0.45): SendCutSend may want the 3D model (`ref/spine_formed.stl`, sharp corner) or its own bend data.')
    w('')
    w('## Printed parts')
    w('')
    w('| part | file (print/) | process / material | volume cm3 | bbox mm | qty |')
    w('|---|---|---|---:|---|---:|')
    for nm, mat, v, bb in prn:
        w('| %s | %s.stl | %s | %.1f | %.0f x %.0f x %.0f | 1 |' % (nm, nm, mat, v, bb[0], bb[1], bb[2]))
    w('')
    w('## Bought parts')
    w('')
    w('| part (generic spec) | qty | supplier type | note |')
    w('|---|---:|---|---|')
    for spec, q, sup, note in bought(g):
        w('| %s | %d | %s | %s |' % (spec, q, sup, note))
    w('')
    w('## Fasteners (every joint, lengths from the stack; masses est)')
    w('')
    w('| joint | spec | qty | g each (est) |')
    w('|---|---|---:|---:|')
    for fz in g.fast:
        w('| %s | %s | %d | %.2f |' % (fz['joint'], fz['spec'], fz['qty'], fz['g']))
    tot = collections.Counter()
    for fz in g.fast:
        tot[fz['spec']] += fz['qty']
    w('')
    w('Totals by spec: ' + '; '.join('%dx %s' % (n, s) for s, n in tot.items()))
    w('')
    w('Fasteners seen from outside: the 4 shell bolts\' heads, counterbored flush in the crossbar\'s underside (unavoidable: the halves need a pull toward the frame). The top disc\'s rim shows the spine tab ends in their notches. Everything else is inside the shell, under the pads or under the chuk tool plate.')
    w('')
    w('## Secondary ops (own shop or a machine shop)')
    w('')
    for what, q, how in ops_list(g):
        w('- **%s** (x%d): %s' % (what, q, how))
    w('')
    w('## Mass (gryp4.py, without the 38 g chuk tool half)')
    w('')
    for line, grams, how in g.mass:
        w('- %s: %.1f g (%s)' % (line, grams, how))
    w('- **total %.1f g, %.1f g with the tool half**' % (g.total(), g.total() + 38))
    open(os.path.join(d, 'BOM.md'), 'w').write('\n'.join(L) + '\n')
    # ---- ASSEMBLY
    A = ['# gryp D %s - assembly order' % ('gryp' if size == 'gryp' else 'gryp mini'), '',
         'Running clearances (modelled): racks 0.2 to each plate in z, 0.3 to the POM bar in y; blade pocket in the jaw 0.15; spine tab in the disc notch 0.1.', '']
    for i, s_ in enumerate(assembly(g), 1):
        A.append('%d. %s' % (i, s_))
    open(os.path.join(d, 'ASSEMBLY.md'), 'w').write('\n'.join(A) + '\n')
    # ---- DFM
    D = ['# gryp D %s - DFM report' % ('gryp' if size == 'gryp' else 'gryp mini'), '', '## Rules used', '']
    for r, src, st in RULES:
        D.append('- %s. Source: %s. %s' % (r, src, st))
    for r, st in MJF:
        D.append('- %s. %s' % (r, st))
    D += ['', '## Violations (%d)' % len(viol), '']
    D += ['- ' + v for v in viol] or ['- none against the hard rules above']
    D += ['', '## Laser parts, per part', '']
    for key, base, out in dfm_rows:
        D.append('### %s (`%s.dxf`)' % (key, base))
        D += ['- ' + o for o in out] or ['- clean']
        D.append('')
    D += ['## MJF / TPU (modelled)', '']
    for nm_, v_, lim in mjf:
        D.append('- %s: %.2f mm (min %.1f) %s' % (nm_, v_, lim, 'ok' if v_ >= lim - 1e-6 else 'VIOLATION'))
    open(os.path.join(d, 'DFM.md'), 'w').write('\n'.join(D) + '\n')
    # ---- interference
    I = interference(size)
    open(os.path.join(d, 'INTERFERENCE.txt'), 'w').write('\n'.join(I) + '\n')
    return viol, I


if __name__ == '__main__':
    for size in ('gryp', 'mini'):
        v, I = write_size(size)
        print('%s: %d DFM violations; %s' % (size, len(v), ' | '.join(l for l in I if 'pairs checked' in l)))
        for x in v:
            print('   ', x)
