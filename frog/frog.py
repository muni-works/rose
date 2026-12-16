"""frog v2: a 12-DoF quadruped line (mini / pro / max) from rose's parts, laid out like a Unitree Go2.

Legs: frog/legu.py. Both pitch motors are on the hip axis, the knee is driven by a pushrod inside the thigh box,
and the ab/ad motors sit in the body corners. All knees point back.
Body: two 3.2 mm walls take the ab/ad backs, two decks, a battery tray and two nerv boards (one per leg pair).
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
from manifold3d import CrossSection, FillRule, Manifold   # noqa: E402

T = L.T
# xw: half the inner body length between the walls. pack: a hart brick (rose battery/DESIGN.md rev B).
VARIANTS = {
    'mini': dict(mot='rs02', ab='rs02', LT=150.0, xw=120.0, pack='hart-pro'),
    'pro':  dict(mot='rs06', ab='rs03', LT=200.0, xw=160.0, pack='hart-pro', link=(32.0, 45.0, -40.0, -1)),   # 1.4:1 knee, 30-118 deg
    'max':  dict(mot='rs04', ab='rs04', LT=300.0, xw=250.0, pack='hart-max')   # or 2x hart-pro: Cam undecided,
}
# hart bricks (x along the slide-in direction, y, z), mm: sealed, slide in along x, blind-mate at +x, latch on top
PACKS = {'hart-pro': (160.0, 78.0, 66.0),     # 12S1P P50B 216 Wh, ~1.24 kg
         'hart-max': (124.0, 74.0, 153.0)}    # 12S2P 432 Wh upright, ~2.23 kg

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
    zh = max(a['D'] / 2 + 10.0, (PACK[2] + 1.0 + 17.0 - 6.0) / 2 + 1.0)   # pack + nerv boards fit between the decks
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
    # walls: ab/ad back patterns at (+-y_ab, 0)
    nw, zc = g['narrow'], g['zc']
    prof = L.unary_union([L.rounded(-wd, zc, wd, zu, 10), L.rounded(-nw, zl, nw, zc + 20, 10)])
    for y in (lg.y_ab, -lg.y_ab):
        prof = prof.difference(L.holes_on(a['back'][0], a['back'][1], a['hole'], phase=45, at=(y, 0))).difference(L.circle(y, 0, 16))
    w = L.to_world(CrossSection(L.rings(prof), FillRule.EvenOdd).extrude(T), 'yz')
    out['wall-front'] = (L.tri(w.translate((xw, 0, 0))), 'aluminium')
    out['wall-rear'] = (L.tri(w.translate((-xw - T, 0, 0))), 'aluminium')
    xe = g['hip_x'] + lg.base_x - 2 * T - 1.0 - 4.0                       # decks run out over the ab/ad cans
    top = Q.pocket(L.rounded(-xe, -wd, xe, wd, 12), [(0, 0, 20)], rim=10.0, struts=Q.warren((-xe + 20, 0), (xe - 20, 0), wd - 14, 8))
    out['deck-top'] = (L.tri(CrossSection(L.rings(top), FillRule.EvenOdd).extrude(T).translate((0, 0, zu))), 'aluminium')
    out['deck-belly'] = (L.tri(xy_plate(-xe, xe, -nw, nw, zl - T, T)), 'aluminium')
    PACK = g['pack']
    out['battery-0'] = (trimesh.creation.box(PACK, trimesh.transformations.translation_matrix((0, 0, zl + PACK[2] / 2 + 1))), 'cell_pack')
    for nm, x in (('nerv-front', xw - 50), ('nerv-rear', -xw + 50)):
        out[nm] = (trimesh.creation.box((80, 64, 14), trimesh.transformations.translation_matrix((x, 0, zu - 10))), 'pcb_green')
    # skin: closed shell; ends just inside the yoke bases, with a port each ab/ad hub runs through
    sy, s0, s1 = wd + 2.0, zl - T - 7.0, zu + T + 10.0           # sides 4 mm inside the thigh's inner face
    r_side = min(30.0, (s1 - s0) / 2 - 2)
    ny, sc = nw + 6.0, zc - 6.0                                          # narrow belly below sc
    ru = min(30.0, (s1 - sc) / 2 - 2)
    outer = Q.softbox(-sx, sx, -sy, sy, sc, s1, r_plan=26, r_side=ru) + Q.softbox(-sx, sx, -ny, ny, s0, sc + 30, r_plan=26, r_side=14)
    inner = Q.softbox(-sx + 2.4, sx - 2.4, -sy + 2.4, sy - 2.4, sc + 2.4, s1 - 2.4, r_plan=24, r_side=ru - 2) \
        + Q.softbox(-sx + 2.4, sx - 2.4, -ny + 2.4, ny - 2.4, s0 + 2.4, sc + 32, r_plan=24, r_side=12)
    # cross-section that hugs the ab/ad cans (4 mm off) below the hip axes, so a thigh rolling inward clears it
    def sect(off):
        yz = L.unary_union([L.rounded(-sy + off, -2.0, sy - off, s1 + 5, 6), L.rounded(-ny + off, s0 - 5, ny - off, 0.0, 6)]
                           + [L.circle(ys * lg.y_ab, 0.0, 2 * (a['D'] / 2 + 4.0 - off)) for ys in (1, -1)])
        return L.to_world(CrossSection(L.rings(yz), FillRule.EvenOdd).extrude(2 * sx + 4).translate((0, 0, -sx - 2)), 'yz')
    outer, inner = outer ^ sect(0.0), inner ^ sect(2.4)
    shell = outer - inner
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
    neck = L.rounded(nx - 30, s1 - 6, nx + 30, nz, 12).difference(L.rounded(nx - 14, s1 + 8, nx + 14, nz - 16, 6))
    for y in (20.0, -20.0 - T):
        out[f'neck-{"l" if y > 0 else "r"}'] = (L.tri(L.to_world(CrossSection(L.rings(neck), FillRule.EvenOdd).extrude(T).translate((0, 0, y)), 'xz')), 'aluminium')
    out['neck-collar'] = (L.tri(Manifold.cylinder(26, 34, 30, 96).translate((nx, 0, nz - 6))), 'satin_black')
    ex = -sx + 40                                                         # e-stop at the rear of the saddle
    out['estop-body'] = (trimesh.creation.cylinder(radius=17, segment=[[ex, 0, s1 - 2], [ex, 0, s1 + 10]], sections=48), 'motor_dark')
    out['estop-collar'] = (trimesh.creation.cylinder(radius=20, segment=[[ex, 0, s1 - 1], [ex, 0, s1 + 3]], sections=48), 'estop_yellow')
    out['estop-head'] = (trimesh.creation.cylinder(radius=14, segment=[[ex, 0, s1 + 10], [ex, 0, s1 + 18]], sections=48), 'estop_red')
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
