"""frog v2: a 12-DoF quadruped line (mini / pro / max) from rose's parts, laid out like a Unitree Go2.

Legs: frog/legu.py. Both pitch motors are on the hip axis, the knee is driven by a pushrod inside the thigh box,
and the ab/ad motors sit in the body corners. All knees point back.
Body: two 3.2 mm walls take the ab/ad backs, two decks, a battery tray and one nerv board (merged robot computer, PROVISIONAL envelope) hung module-up under the top deck.
Skin: a closed printed shell:
  - end faces with a port for each ab/ad hub
  - a top saddle with two accessory rails, side vents, the municipal-orange accent line
  - the rose e-stop at the rear, a carry handle
  - motor caps on every hip and knee motor, thigh side covers
The cortex head docks on a neck over the front legs.

  uv run -q --with 'manifold3d<3' --with numpy --with trimesh --with scipy --with shapely --with ezdxf \
     --with networkx --with mapbox_earcut python frog/frog.py [mini|pro|max ...]
      -> frog/out/<v>/{stl/, frog-<v>.loon, mass.json, geometry.json}
  sh frog/render.sh
"""
import json
import os
import sys

import numpy as np
import trimesh

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'body'))
import leg as L          # noqa: E402
import quad as Q         # noqa: E402
import legu as U         # noqa: E402
from manifold3d import Mesh, CrossSection, FillRule, Manifold   # noqa: E402

T = L.T
# xw: half the inner body length between the walls. pack: a hart brick (rose battery/fab @ 2e00cae, cases with gasket lips + screw bosses).
VARIANTS = {
    'mini': dict(mot='rs02', ab='rs02', LT=150.0, xw=120.0, pack='hart-pro'),
    'pro':  dict(mot='rs06', ab='rs03', LT=200.0, xw=160.0, pack='hart-pro', link=(32.0, 45.0, -40.0, -1)),   # 1.4:1 knee, 30-118 deg
    'max':  dict(mot='rs04', ab='rs04', LT=300.0, xw=250.0, pack='hart-max')   # or 2x hart-pro: Cam undecided,
}
# hart bricks (x along the slide-in direction, y, z), mm: sealed, slide in along x, blind-mate at +x, latch on top
# nerv: spinal-cord board (safety MCU, power, limb ports; the Orin moved to the nogn head board).
# PROVISIONAL envelope from the nerv session (no schematic yet), 2026-12-17: 85 x 56 x 1.6, r4 corners.
# Hung parts-down under the top deck: M3 x 5 standoff + board 1.6 + tallest part (XT / RJ45) 13.5 = 20.
# Port-wall plugs mate horizontally out the fore edge; 2 mm margin below for the cable bend.
NERV_W, NERV_L, NERV_STACK, NERV_DROP = 56.0, 85.0, 20.0, 22.0
# M3 holes, board coords (u along 85, v along 56, port wall at v = 56) -> frog (x = v - 28, port wall fore; y = u - 42.5)
# thermal gap pad, deck -> back of the PoE boost: 30 x 15 x 3 at board (u 21, v 24)
NERV_PAD = (24.0 - 28.0, 21.0 - 42.5, 15.0, 30.0, 3.0)
NERV_HOLES = [(v - 28.0, u - 42.5) for u, v in ((3.5, 3.5), (81.5, 3.5), (3.5, 52.5), (81.5, 52.5))]
PACKS = {'hart-pro': (178.0, 88.0, 73.0),     # 12S1P P50B 216 Wh, ~1.24 kg
         'hart-max': (139.0, 81.0, 168.0)}    # 12S2P 432 Wh upright, ~2.23 kg

MATS = {   # body/vcad_export.py MATS + its cortex palette
    'aluminium': (0.75, 0.76, 0.78, 0.9, 0.3), 'motor_dark': (0.08, 0.085, 0.09, 0.6, 0.4),
    'satin_black': (0.09, 0.094, 0.106, 0.1, 0.55), 'gunmetal': (0.30, 0.32, 0.34, 0.8, 0.35),
    'municipal_orange': (1.0, 0.353, 0.039, 0.0, 0.45), 'sole_rubber': (0.17, 0.176, 0.19, 0.0, 0.9),
    'cell_pack': (0.13, 0.22, 0.42, 0.1, 0.5), 'pcb_green': (0.05, 0.32, 0.18, 0.1, 0.45),
    'heatsink': (0.55, 0.57, 0.6, 0.7, 0.4), 'estop_red': (0.78, 0.04, 0.03, 0.0, 0.35),
    'estop_yellow': (0.98, 0.78, 0.05, 0.0, 0.45), 'visor_glass': (0.02, 0.02, 0.025, 0.2, 0.05),
    'steel': (0.6, 0.6, 0.62, 0.9, 0.35), 'gold': (1.0, 0.78, 0.34, 1.0, 0.25), 'cable_orange': (1.0, 0.42, 0.05, 0.0, 0.45),
}
CX = [('cortex-tub', 'satin_black'), ('cortex-floor', 'aluminium'), ('cortex-ear-grilles', 'satin_black'),
      ('cortex-exhaust-grille', 'satin_black'), ('cortex-glass', 'visor_glass'), ('cortex-glass-face', 'visor_glass'),
      ('dock-face', 'gunmetal'), ('dock-cones', 'steel'), ('dock-pawl', 'steel'), ('dock-release', 'satin_black')]
YOKE = ('yoke-f1', 'yoke-f2', 'yoke-base')


def layout(v):
    p = VARIANTS[v]
    ln = p.get('link')
    k = p['LT'] / 200
    lg = U.Leg(p['mot'], p['ab'], p['LT'], p['LT'], **(dict(CR=ln[0] * k, CR2=ln[1] * k, lobe=ln[2], pick=ln[3]) if ln else {}))
    a = lg.a
    hip_x = p['xw'] + T + a['L'] + 1 + 2 * T + abs(lg.base_x)          # wall -> ab/ad back ... base plate -> hip axis
    th, kq = lg.stance()
    PACK = PACKS[p['pack']]
    zh = max(a['D'] / 2 + 10.0, (PACK[2] + 1.0 + NERV_DROP + 1.0 - 6.0) / 2)   # pack + nerv stack (incl. port plugs) fit between the decks
    return dict(p=p, leg=lg, hip_x=hip_x, xw=p['xw'], wide=min(lg.TI[0] - 6.0, lg.y_ab + a['D'] / 2 + 4.0), zlo=-zh, zhi=zh + 6.0,
                narrow=PACK[1] / 2 + 3.0, pack=PACK, zc=-(a['D'] / 2 + 3.0),       # belly between the thighs; wide only above zc
                th=th, kq=kq, skin_x=hip_x + lg.base_x - 2 * T - 3.0)


def xy_plate(x0, x1, y0, y1, z, t, r=12.0):
    return CrossSection(L.rings(L.rounded(x0, y0, x1, y1, r)), FillRule.EvenOdd).extrude(t).translate((0, 0, z))


def body(g):
    """frame, internals, skin, neck, e-stop, handle: {name: (mesh, material)}, body frame (hip axes at z = 0)."""
    lg, a = g['leg'], g['leg'].a
    xw, wd, zl, zu, sx = g['xw'], g['wide'], g['zlo'], g['zhi'], g['skin_x']
    out = {}
    nw, zc = g['narrow'], g['zc']
    PK = g['pack']
    zbt = zl + 1 + PK[2]                                                 # pack top
    s1_ = zu + T + 10.0

    zc_n = (zl + zu) / 2                                                 # nerv on a wall: board centre height

    def nerv_boxes(mode):
        return [(-NERV_W / 2 - 1, NERV_W / 2 + 1, -NERV_L / 2 - 1, NERV_L / 2 + 1, zu - NERV_DROP, zu)]                  # one board, centred, port wall fore

    def free(x, y, mode):
        blk = (x - 16, x + 16, y - 16, y + 16, s1_ - 42, s1_ - 3)
        boxes = nerv_boxes(mode) + [(-PK[0] / 2 - 1, PK[0] / 2 + 1, -PK[1] / 2 - 1, PK[1] / 2 + 1, zl, zbt)]
        if abs(x) > xw - 20:
            return False                                                  # stay between the walls
        sep = lambda b: blk[1] < b[0] or blk[0] > b[1] or blk[3] < b[2] or blk[2] > b[3] or blk[5] < b[4] or blk[4] > b[5]
        sy_ = wd + 2.8
        tops = [(-sx * 0.16 - 70, -sx * 0.16 + 70, -7, 7)] + [(-sx * 0.585, sx * 0.265, ys * sy_ * 0.45 - 5, ys * sy_ * 0.45 + 5) for ys in (1, -1)]
        on_top = any(not (x + 21 < b[0] or x - 21 > b[1] or y + 21 < b[2] or y - 21 > b[3]) for b in tops)   # collar off handle + rails
        return all(sep(b) for b in boxes) and not on_top and abs(y) + 20 < sy_ * 0.62
    for mode in ('deck',):                                               # nerv centred under the top deck
        ok = [(x, y) for y in (0.0, 32.0, 52.0) for x in sorted(np.arange(-xw + 20.0, xw - 19.0, 5.0), key=lambda x: abs(x + 50.0)) if free(x, y, mode)]
        if ok:
            break
    assert ok, f'no room for the e-stop: xw {xw}, sx {sx}'
    g['estop_x'], g['estop_y'] = ok[0]
    g['nerv'] = mode
    # skin dims first: the frame is cut to fit 0.6 mm inside the skin's inner face
    sy, s0, s1 = wd + 2.8, zl - T - 7.0, zu + T + 10.0           # skin outer 3.2 mm inside the thigh's inner face
    ny, sc = nw + 6.0, zc - 6.0                                          # narrow belly below sc
    ru = min(30.0, (s1 - sc) / 2 - 2)
    HUG = 8.0                                                            # skin off the ab/ad cans below the hip axes

    def sect2d(off):
        return L.unary_union([L.rounded(-sy + off, -2.0, sy - off, s1 + 5, 6), L.rounded(-ny + off, s0 - 5, ny - off, 0.0, 6)]
                             + [L.circle(ys * lg.y_ab, 0.0, 2 * (a['D'] / 2 + HUG - off)) for ys in (1, -1)])
    skin_in = L.unary_union([L.rounded(-sy + 2.4, sc + 2.4, sy - 2.4, s1 - 2.4, ru - 2), L.rounded(-ny + 2.4, s0 + 2.4, ny - 2.4, sc + 32, 12)]) \
        .intersection(sect2d(2.4)).buffer(-0.6, join_style=1)
    # walls: ab/ad back patterns at (+-y_ab, 0)
    prof = L.unary_union([L.rounded(-wd, zc, wd, zu, 10), L.rounded(-nw, zl, nw, zc + 20, 10)]).intersection(skin_in)
    for y in (lg.y_ab, -lg.y_ab):
        prof = prof.difference(L.holes_on(a['back'][0], a['back'][1], a['hole'], phase=a['ph'], at=(y, 0))).difference(L.circle(y, 0, 16))
    BR = 15.0
    yt, yb = wd - 22.0, nw - 12.0                                         # bracket y: top deck, belly deck
    prof = prof.difference(L.unary_union([L.circle(ys * yt, zu - 9.0, 4.5) for ys in (1, -1)] + [L.circle(ys * yb, zl + 9.0, 4.5) for ys in (1, -1)]))
    w = L.to_world(CrossSection(L.rings(prof), FillRule.EvenOdd).extrude(T), 'yz')
    out['wall-front'] = (L.tri(w.translate((xw, 0, 0))), 'aluminium')
    out['wall-rear'] = (L.tri(w.translate((-xw - T, 0, 0))), 'aluminium')
    xe = sx - 14.0                                                        # decks run out over the ab/ad cans, inside the skin
    wt = wd - 12.0                                                        # top deck half-width: clears the skin's top corner radius
    hx_ = [(xs * (xw - 9.0), ys * yt, 4.5) for xs in (1, -1) for ys in (1, -1)]                    # wall brackets, M4
    nv = [(x, y, 3.4) for x, y in NERV_HOLES]                                                         # nerv standoffs, M3 (provisional)
    sk = [(xs * (xe - 22.0), ys * (wt - 14.0), 3.4) for xs in (1, -1) for ys in (1, -1)]             # skin: M3 into heat-set inserts
    nxb = g['skin_x'] - 55.0
    nk = [(nxb + dx, ys * (20.0 - 9.0), 4.5) for dx in (-18, 18) for ys in (1, -1)]                   # neck brackets (inboard), M4
    es = [(g['estop_x'], g['estop_y'], 32.0)]                                                                 # e-stop contact block through the deck
    dh = hx_ + nv + sk + nk + es
    top = Q.pocket(L.rounded(-xe, -wt, xe, wt, 24), [(0, 0, 20), (NERV_PAD[0], NERV_PAD[1], 18.0)] + [(x, y, 7.0) for x, y, _ in dh], rim=10.0,
                   struts=Q.warren((-xe + 20, 0), (xe - 20, 0), wt - 14, 8))
    top = top.difference(L.unary_union([L.circle(x, y, d) for x, y, d in dh]))
    out['deck-top'] = (L.tri(CrossSection(L.rings(top), FillRule.EvenOdd).extrude(T).translate((0, 0, zu))), 'aluminium')
    belly = L.rounded(-xe, -nw, xe, nw, 24).difference(L.unary_union([L.circle(xs * (xw - 9.0), ys * yb, 4.5) for xs in (1, -1) for ys in (1, -1)]))
    out['deck-belly'] = (L.tri(CrossSection(L.rings(belly), FillRule.EvenOdd).extrude(T).translate((0, 0, zl - T))), 'aluminium')
    brs = []
    for xs in (1, -1):
        for ys, zz, sz in ((1, zu, -1), (-1, zu, -1), (1, zl, 1), (-1, zl, 1)):
            y_ = ys * (yt if sz < 0 else yb)
            xin = xs * xw - xs * BR / 2
            brs += [trimesh.creation.box((BR, BR, 3.0), trimesh.transformations.translation_matrix((xin, y_, zz + sz * 1.5))),
                    trimesh.creation.box((3.0, BR, BR), trimesh.transformations.translation_matrix((xs * xw - xs * 1.5, y_, zz + sz * BR / 2)))]
    out['body-brackets'] = (trimesh.util.concatenate(brs), 'aluminium')
    PACK = g['pack']
    out['battery-0'] = (trimesh.creation.box(PACK, trimesh.transformations.translation_matrix((0, 0, zl + PACK[2] / 2 + 1))), 'cell_pack')
    out['nerv'] = (trimesh.creation.box((NERV_W, NERV_L, NERV_STACK), trimesh.transformations.translation_matrix((0, 0, zu - NERV_STACK / 2))), 'pcb_green')   # PROVISIONAL envelope
    px, py, pw, pl, pt = NERV_PAD
    out['nerv-pad'] = (trimesh.creation.box((pw, pl, pt), trimesh.transformations.translation_matrix((px, py, zu - pt / 2))), 'pcb_green')   # gap pad, deck kept solid above it
    # skin: closed shell; ends just inside the yoke bases, with a port each ab/ad hub runs through
    outer = Q.softbox(-sx, sx, -sy, sy, sc, s1, r_plan=26, r_side=ru) + Q.softbox(-sx, sx, -ny, ny, s0, sc + 30, r_plan=26, r_side=14)
    inner = Q.softbox(-sx + 2.4, sx - 2.4, -sy + 2.4, sy - 2.4, sc + 2.4, s1 - 2.4, r_plan=24, r_side=ru - 2) \
        + Q.softbox(-sx + 2.4, sx - 2.4, -ny + 2.4, ny - 2.4, s0 + 2.4, sc + 32, r_plan=24, r_side=12)
    # cross-section that hugs the ab/ad cans (4 mm off) below the hip axes, so a thigh rolling inward clears it
    def sect(off):
        yz = sect2d(off)
        return L.to_world(CrossSection(L.rings(yz), FillRule.EvenOdd).extrude(2 * sx + 4).translate((0, 0, -sx - 2)), 'yz')
    outer, inner = outer ^ sect(0.0), inner ^ sect(2.4)
    shell = outer - inner
    shell = shell - Manifold.cube((64.0, 2 * (20.0 + T + 1.0), 40.0)).translate((sx - 55.0 - 32.0, -(20.0 + T + 1.0), s1 - 20.0))   # neck slot
    rp = a['out'][0] / 2 + 10
    for xs in (1, -1):
        for ys in (1, -1):
            shell = shell - Manifold.cylinder(30, rp, rp, 64).rotate((0, 90, 0)).translate((xs * sx - 15, ys * lg.y_ab, 0))
    for ys in (1, -1):                                                    # side vents, aft of centre
        for i in range(5):
            shell = shell - Manifold.cube((8, 10, (s1 - sc) * 0.30)).translate((-sx * 0.55 + i * 16, ys * sy - 5, sc + (s1 - sc) * 0.15))
    out['skin'] = (L.tri(shell), 'satin_black')
    zb = s1 - (s1 - sc) * 0.45
    band = Q.softbox(-sx + 4, sx - 4, -sy - 0.6, sy + 0.6, zb - 4, zb + 4, r_plan=24, r_side=3) \
        - Q.softbox(-sx, sx, -sy + 2, sy - 2, sc, s1, r_plan=24, r_side=3)
    out['accent'] = (L.tri(band), 'municipal_orange')
    out['saddle'] = (L.tri(Q.softbox(-sx * 0.62, sx * 0.30, -sy * 0.62, sy * 0.62, s1 - 1, s1 + 4, r_plan=14, r_side=2)), 'gunmetal')
    for ys in (1, -1):
        out[f'rail-{"l" if ys > 0 else "r"}'] = (trimesh.creation.box((sx * 0.85, 10, 8), trimesh.transformations.translation_matrix((-sx * 0.16, ys * sy * 0.45, s1 + 8))), 'aluminium')
    hx = -sx * 0.16
    hb = L.rounded(hx - 70, s1 + 4, hx + 70, s1 + 40, 14).difference(L.rounded(hx - 56, s1 + 4, hx + 56, s1 + 28, 8))
    out['handle'] = (L.tri(L.to_world(CrossSection(L.rings(hb), FillRule.EvenOdd).extrude(14).translate((0, 0, -7)), 'xz')), 'satin_black')
    nx, nz = sx - 55.0, s1 + 46.0                                         # neck + dock, over the front legs
    nb = zu + T                                                           # neck plates stand on the top deck
    neck = L.rounded(nx - 30, nb, nx + 30, nz, 12).difference(L.rounded(nx - 14, s1 + 8, nx + 14, nz - 16, 6)) \
        .difference(L.unary_union([L.circle(nx + dx, nb + 6.0, 4.5) for dx in (-18, 18)]))   # 10 mm-tall leg: 15 x 10 x 3 angle
    nbr = []
    for dx in (-18, 18):
        for ys in (1, -1):
            yo = ys * 20.0                                                # inner face of each neck plate
            nbr += [trimesh.creation.box((BR, 13.0, 3.0), trimesh.transformations.translation_matrix((nx + dx, yo - ys * 6.5, nb + 1.5))),
                    trimesh.creation.box((BR, 3.0, 10.0), trimesh.transformations.translation_matrix((nx + dx, yo - ys * 1.5, nb + 5.0)))]
    out['neck-brackets'] = (trimesh.util.concatenate(nbr), 'aluminium')
    for y in (20.0, -20.0 - T):
        out[f'neck-{"l" if y > 0 else "r"}'] = (L.tri(L.to_world(CrossSection(L.rings(neck), FillRule.EvenOdd).extrude(T).translate((0, 0, y)), 'xz')), 'aluminium')
    out['neck-collar'] = (L.tri(Manifold.cylinder(26, 34, 30, 96).translate((nx, 0, nz - 6))), 'satin_black')
    ex, ey = g['estop_x'], g['estop_y']                                            # e-stop: on the saddle, block clear of the nerv boards and pack
    out['estop-collar'] = (trimesh.creation.cylinder(radius=20, segment=[[ex, ey, s1 + 4], [ex, ey, s1 + 7]], sections=48), 'estop_yellow')
    out['estop-body'] = (trimesh.creation.cylinder(radius=17, segment=[[ex, ey, s1 + 7], [ex, ey, s1 + 16]], sections=48), 'motor_dark')
    out['estop-head'] = (trimesh.creation.cylinder(radius=14, segment=[[ex, ey, s1 + 16], [ex, ey, s1 + 24]], sections=48), 'estop_red')
    out['estop-block'] = (trimesh.creation.cylinder(radius=15, segment=[[ex, ey, s1 - 42], [ex, ey, s1 - 3]], sections=48), 'motor_dark')   # NC contact block, below the panel
    # printed parts don't overlap: the accent band and saddle sit in the skin (inlays), the e-stop is a 22 mm
    # panel-mount through skin + saddle, the collar is slotted over the neck plates
    M = lambda m: Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))
    hole = Manifold.cylinder(40, 11.25, 11.25, 48).translate((ex, ey, s1 - 30))
    out['skin'] = (L.tri(M(out['skin'][0]) - M(out['accent'][0]) - M(out['saddle'][0]) - hole), 'satin_black')
    out['saddle'] = (L.tri(M(out['saddle'][0]) - hole), 'gunmetal')
    out['neck-collar'] = (L.tri(M(out['neck-collar'][0]) - M(out['neck-l'][0]) - M(out['neck-r'][0])), 'satin_black')
    return out, (nx, 0.0, nz + 20.0), s1


def legs(g, dth=0.0, dab=0.0, dkq=0.0):
    """four legs in the body frame. Front legs as drawn (yoke base behind the hip); rear legs mirror the yoke and
    ab/ad fore-aft (base ahead of the hip, into the body) and keep the leg itself: every knee points back."""
    lg = g['leg']
    parts = lg.parts(g['th'] + dth, g['kq'] + dkq)
    roll = trimesh.transformations.rotation_matrix(np.radians(dab), [1, 0, 0], [0, lg.y_ab, 0])   # + = foot out
    placed = {}
    for tag, x, s in (('fl', g['hip_x'], 1), ('fr', g['hip_x'], -1), ('rl', -g['hip_x'], 1), ('rr', -g['hip_x'], -1)):
        place = trimesh.transformations.translation_matrix([x, 0, 0]) @ np.diag([1, s, 1, 1.0])
        for n, (m, mat) in parts.items():
            yoke_side = n in YOKE or n.endswith('-abad')
            M = place @ (np.diag([-1, 1, 1, 1.0]) if (x < 0 and yoke_side) else np.eye(4)) @ (np.eye(4) if n.endswith('-abad') else roll)
            mm = m.copy().apply_transform(M)
            if np.linalg.det(M[:3, :3]) < 0:
                mm.invert()
            placed[f'{n}.{tag}'] = (mm, mat)
    return placed


def build(v):
    out_dir = os.path.join(HERE, 'out', v)
    stl = os.path.join(out_dir, 'stl')
    os.makedirs(stl, exist_ok=True)
    for f in os.listdir(stl):
        os.remove(os.path.join(stl, f))
    g = layout(v)
    b, dock, s1 = body(g)
    allp = legs(g)
    for n, (m, mat) in b.items():
        allp[f'{n}.body'] = (m, mat)
    z0 = -min(m.bounds[0][2] for m, _ in allp.values())                  # paws on z = 0
    recs = []
    for n, (m, mat) in allp.items():
        fn = n.replace('.', '_') + '.stl'
        m.copy().apply_translation([0, 0, z0]).export(os.path.join(stl, fn))
        recs.append((fn, mat))
    bb = np.array([m.bounds for m, _ in allp.values()])
    lo, hi = bb[:, 0].min(axis=0), bb[:, 1].max(axis=0)
    dx, dy, dz = dock
    lines = [f';; frog {v} -- generated by frog/frog.py (legs frog/legu.py); do not hand-edit. Paws on z = 0, x fore, mm.']
    lines += [f'[material "{k}" {c[0]} {c[1]} {c[2]} {c[3]} {c[4]}]' for k, c in MATS.items()]
    lines.append('[use cortex [' + ' '.join(n for n, _ in CX) + ']]')
    lines += [f'[root [import-mesh-scaled 0.001 0.001 0.001 "stl/{fn}"] "{mat}"]' for fn, mat in recs]
    lines += [f'[root [translate {dx:.3f} {dy:.3f} {dz + z0:.3f} {n}] "{mat}"]' for n, mat in CX]
    open(os.path.join(out_dir, f'frog-{v}.loon'), 'w').write('\n'.join(lines) + '\n')
    link = os.path.join(out_dir, 'cortex.loon')
    if os.path.lexists(link):
        os.remove(link)
    os.symlink(os.path.relpath(os.path.join(HERE, '..', 'head', 'cortex.loon'), out_dir), link)
    lp = g['leg'].mass(g['th'], g['kq'])
    al = sum(abs(m.volume) for n, (m, mat) in b.items() if mat == 'aluminium') * 2.68e-6
    skin = sum(abs(m.volume) for n, (m, mat) in b.items() if mat in ('satin_black', 'gunmetal', 'municipal_orange')) * 1.27e-6 * 0.6
    lp = {k: float(v_) for k, v_ in lp.items()}
    al, skin = float(al), float(skin)
    mass = {'leg plates, rods, pins x4': round(4 * lp['plates'], 3), 'leg covers + caps x4 (2 mm shells)': round(4 * lp['covers'], 3),
            'paws x4': round(4 * lp['paw'], 3), 'body plates + neck': round(al, 3), 'skin, saddle, handle (60 % infill)': round(skin, 3)}
    json.dump(mass, open(os.path.join(out_dir, 'mass.json'), 'w'), indent=1)
    lg = g['leg']
    geo = dict(variant=v, mot=lg.mot, ab=lg.ab, LT=lg.LT, LS=lg.LS, CR=round(lg.CR, 1), CR2=round(lg.CR2, 1), lobe=lg.lobe, pick=lg.pick,
               hip_x=round(g['hip_x'], 1), y_ab=round(lg.y_ab, 1), leg_plane=round(lg.c, 1), abad_lever=round(lg.lever, 1),
               thigh_deg=round(g['th'], 1), knee_deg=round(g['kq'], 1), knee_ratio_stance=round(lg.ratio(g['th'], g['kq']), 2),
               hip_z=round(float(z0), 1), length=round(float(hi[0] - lo[0]), 1), width=round(float(hi[1] - lo[1]), 1),
               back_z=round(float(s1 + 4 + z0), 1), dock_z=round(float(dz + z0), 1), head_top_z=round(float(dz + z0 + 120.6), 1))
    json.dump(geo, open(os.path.join(out_dir, 'geometry.json'), 'w'), indent=1)
    print(v, geo)
    print(v, 'mass', mass)
    return g


def lineup(gap=120.0):
    """out/frog-lineup.loon: mini, pro, max side by side (y), each from its own out/<v>/ files."""
    lines, y = [], 0.0
    for v in VARIANTS:
        src = open(os.path.join(HERE, 'out', v, f'frog-{v}.loon')).read().splitlines()
        geo = json.load(open(os.path.join(HERE, 'out', v, 'geometry.json')))
        y += geo['width'] / 2
        for ln in src:
            if ln.startswith('[material') and ln not in lines:
                lines.append(ln)
            elif ln.startswith('[use'):
                if ln not in lines:
                    lines.append(ln)
            elif ln.startswith('[root'):
                body_ = ln[len('[root '):ln.rindex(' "')]
                mat = ln[ln.rindex(' "') + 1:-1]
                body_ = body_.replace('"stl/', f'"{v}/stl/')
                lines.append(f'[root [translate 0 {-y:.1f} 0 {body_}] {mat}]')
        y += geo['width'] / 2 + gap
    open(os.path.join(HERE, 'out', 'frog-lineup.loon'), 'w').write(';; frog mini / pro / max lineup -- generated by frog/frog.py\n' + '\n'.join(lines) + '\n')
    link = os.path.join(HERE, 'out', 'cortex.loon')
    if os.path.lexists(link):
        os.remove(link)
    os.symlink(os.path.relpath(os.path.join(HERE, '..', 'head', 'cortex.loon'), os.path.join(HERE, 'out')), link)


if __name__ == '__main__':
    for v in (sys.argv[1:] or list(VARIANTS)):
        build(v)
    if all(os.path.exists(os.path.join(HERE, 'out', v, 'geometry.json')) for v in VARIANTS):
        lineup()
