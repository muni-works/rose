"""frog: a 12-DoF quadruped built from rose's parts. Geometry only; sizing.py does the numbers.

Every leg is rose's limb module, unchanged (body/quad.py inline_parts): ab/ad motor reversed on the yoke base
(its output bolts to the body wall), hip-pitch and knee motors carried in a pocketed 3.2 mm thigh box, knee
direct, shin on the knee output, TPU ball paw. frog's module runs RS06 in the thigh (hip + knee), RS02 at
ab/ad -- rose mini's leg motors (body/fab/BOM.csv). Segment lengths 180 / 180 (rose's 1:1 rule).

The body is the inline quad's box (quad.inline): two YZ walls carry the four ab/ad outputs, two decks close
it, the battery and the two nerv boards sit inside, a printed satin-black skin covers the top, sides and
belly and leaves the aluminium walls and the ab/ad hubs showing at the ends. The cortex head docks on a
two-plate neck over the front hips; the dock is rose's (head/cortex.loon CX_NECK parts).

  uv run -q --with 'manifold3d<3' --with numpy --with trimesh --with scipy --with shapely --with ezdxf \
     --with networkx --with mapbox_earcut python frog/frog.py       -> frog/out/{stl/,frog.loon,mass.json}
  sh frog/render.sh                                                   -> frog/renders/*.png (render)
"""
import json
import math
import os
import sys

import numpy as np
import trimesh

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'body'))
import leg as L          # noqa: E402
import quad as Q         # noqa: E402
from manifold3d import CrossSection, FillRule, Manifold   # noqa: E402

LT = LS = 180.0          # thigh, shin (mm)
HH = 290.0               # standing hip height (mm), sizing.py's stance
MOT, AB = 'rs06', 'rs02'
STRIDE = 30.0            # same-side thighs clear through +/- this about stance (quad.dog's rule)
AL, PETG, TPU = 2.68e-3, 1.27e-3, 1.21e-3   # g / mm^3

OUT = os.path.join(HERE, 'out')
STL = os.path.join(OUT, 'stl')


def mesh(m):
    return L.tri(m) if isinstance(m, Manifold) else m


def module():
    th_t, rel = Q.stance(HH, LT, LS)
    parts = Q.inline_parts(th_t, rel, LT=LT, LS=LS, mot=MOT, ab_mot=AB)
    return parts, th_t, rel


def layout():
    d = Q.module_dims(MOT, AB)
    W = d['m']['D'] + 7.0                                  # thigh box width
    th_t, _ = Q.stance(HH, LT, LS)
    hip_x = math.ceil(LT * math.sin(math.radians(th_t + STRIDE)) + W / 2 + 3)
    plane = d['a']['D'] / 2 + 3.0 - d['ABAD']              # ab/ad pair 6 mm apart at the centre line
    ya = plane + d['ABAD']
    x_end = hip_x - d['IPOUT']                             # wall outer face = ab/ad output face
    wide = plane + Q.IL_SHIN[0] - 4.0                      # 4 mm inside the shin layer
    z_half = d['a']['D'] / 2 + 8.0                         # decks clear the ab/ad cans
    return dict(d=d, W=W, th_t=th_t, hip_x=hip_x, plane=plane, ya=ya, x_end=x_end, wide=wide, z_half=z_half)


def plate_xy(x0, x1, y0, y1, z, t, r=12.0):
    return CrossSection(L.rings(L.rounded(x0, y0, x1, y1, r)), FillRule.EvenOdd).extrude(t).translate((0, 0, z))


def body(g):
    """walls, decks, internals, skin, neck, e-stop. Returns {name: (mesh, material)}."""
    T = L.T
    xe, wd, zh, ya, a = g['x_end'], g['wide'], g['z_half'], g['ya'], g['d']['a']
    out = {}
    # walls: 2 layers, YZ, inner face at |x| = xe - 2T, ab/ad output pattern + a cable hole at each ab/ad axis
    prof = L.rounded(-wd, -zh, wd, zh, 10)
    for y in (ya, -ya):
        prof = prof.difference(L.holes_on(a['out'][0], a['out'][1], a['hole'], at=(y, 0))).difference(L.circle(y, 0, 14))
    w = L.to_world(CrossSection(L.rings(prof), FillRule.EvenOdd).extrude(2 * T), 'yz')
    out['wall-front'] = (L.tri(w.translate((xe - 2 * T, 0, 0))), 'aluminium')
    out['wall-rear'] = (L.tri(w.translate((-xe, 0, 0))), 'aluminium')
    # decks: pocketed top, plain belly (it takes the battery tray)
    top = L.rounded(-xe, -wd, xe, wd, 12)
    top = Q.pocket(top, [(0, 0, 20)], rim=10.0, struts=Q.warren((-xe + 20, 0), (xe - 20, 0), wd - 14, 6))
    out['deck-top'] = (L.tri(CrossSection(L.rings(top), FillRule.EvenOdd).extrude(T).translate((0, 0, zh))), 'aluminium')
    out['deck-belly'] = (L.tri(plate_xy(-xe, xe, -wd, wd, -zh - T, T)), 'aluminium')
    # internals between the ab/ad cans (which reach 1 + L in from each wall)
    free = xe - 2 * T - a['L'] - 4
    out['battery'] = (trimesh.creation.box((150, 96, 48), trimesh.transformations.translation_matrix((0, 0, -zh + 24 + 1))), 'cell_pack')
    for nm, x in (('nerv-front', free - 45), ('nerv-rear', -free + 45)):
        out[nm] = (trimesh.creation.box((80, 64, 14), trimesh.transformations.translation_matrix((x, 0, zh - 12))), 'pcb_green')
    out['brake'] = (trimesh.creation.box((50, 28, 20), trimesh.transformations.translation_matrix((0, 0, zh - 14))), 'heatsink')
    # skin: rounded shell over top, sides and belly, open at the wall ends; 2.4 mm PETG
    sx, sy, sz = xe - 2 * T - 0.5, wd + 1.5, zh + T + 6.0     # sides 2.5 mm inside the shin layer (clash.py)
    outer = Q.softbox(-sx, sx, -sy, sy, -sz, sz, r_plan=20, r_side=22)
    inner = Q.softbox(-sx - 2, sx + 2, -sy + 2.4, sy - 2.4, -sz + 2.4, sz - 2.4, r_plan=18, r_side=20)
    out['skin'] = (L.tri(outer - inner), 'satin_black')
    # municipal-orange accent band along each flank (rose's accent colour), proud of the skin by 0.6
    band = Q.softbox(-sx + 30, sx - 30, -sy - 0.6, sy + 0.6, -6, 6, r_plan=6, r_side=5) - Q.softbox(-sx, sx, -sy + 3, sy - 3, -8, 8, r_plan=6, r_side=5)
    out['accent'] = (L.tri(band), 'municipal_orange')
    # neck: two 3.2 mm plates from the top deck up to the dock, over the front ab/ad pair
    nx, nz = xe - 30.0, sz + 62.0
    neck = L.rounded(nx - 34, sz - 4, nx + 34, nz, 14)
    neck = neck.difference(L.rounded(nx - 16, sz + 12, nx + 16, nz - 18, 8))
    for y in (22.0, -22.0 - T):
        out[f'neck-{"l" if y > 0 else "r"}'] = (L.tri(L.to_world(CrossSection(L.rings(neck), FillRule.EvenOdd).extrude(T).translate((0, 0, y)), 'xz')), 'aluminium')
    collar = Manifold.cylinder(30, 34, 30, 96).translate((nx, 0, nz - 10))   # height, r bottom, r top
    out['neck-collar'] = (L.tri(collar), 'gunmetal')
    # e-stop on the rear deck (rose's estop colours)
    ex = -xe + 50
    out['estop-body'] = (trimesh.creation.cylinder(radius=17, segment=[[ex, 0, sz - 2], [ex, 0, sz + 10]], sections=48), 'motor_dark')
    out['estop-collar'] = (trimesh.creation.cylinder(radius=20, segment=[[ex, 0, sz - 1], [ex, 0, sz + 3]], sections=48), 'estop_yellow')
    out['estop-head'] = (trimesh.creation.cylinder(radius=14, segment=[[ex, 0, sz + 10], [ex, 0, sz + 18]], sections=48), 'estop_red')
    return out, (nx, 0.0, nz + 20.0)


LEG_MAT = {'thigh-inner': 'aluminium', 'thigh-outer': 'aluminium', 'shin': 'aluminium', 'yoke': 'aluminium',
           'paw': 'sole_rubber', f'{MOT}-hip': 'motor_dark', f'{MOT}-knee': 'motor_dark', f'{AB}-abad': 'motor_dark'}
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


def legs(g, parts):
    """the four legs in the body frame, by quad.build's rule: front legs mirror their yoke + ab/ad fore-aft
    (ab/ad behind the hip, into the body), rear legs mirror everything else (knee forward). Knees point in."""
    placed = {}
    for tag, x, s in (('fl', g['hip_x'], 1), ('fr', g['hip_x'], -1), ('rl', -g['hip_x'], 1), ('rr', -g['hip_x'], -1)):
        place = trimesh.transformations.translation_matrix([x, s * g['plane'], HH]) @ np.diag([1, s, 1, 1.0])
        for n, m in parts.items():
            side = n in Q.YOKE_SIDE or n == f'{AB}-abad'
            mir = side if x > 0 else not side
            T_ = place @ np.diag([-1, 1, 1, 1.0]) if mir else place
            mm = m.copy().apply_transform(T_)
            if np.linalg.det(T_[:3, :3]) < 0:
                mm.invert()
            placed[f'{n}.{tag}'] = (mm, LEG_MAT.get(n, 'aluminium'))
    return placed


def mass(parts, b):
    """plate and skin masses from volumes (g -> kg)."""
    plates = ('thigh-inner', 'thigh-outer', 'shin', 'yoke')
    leg = 4 * sum(abs(parts[n].volume) for n in plates) * AL / 1000
    paws = 4 * abs(parts['paw'].volume) * TPU / 1000 * 0.4          # 40 % infill
    bp = sum(abs(m.volume) for n, (m, mat) in b.items() if mat == 'aluminium') * AL / 1000
    skin = sum(abs(b[n][0].volume) for n in ('skin', 'accent', 'neck-collar')) * PETG / 1000
    leg, paws, bp, skin = map(float, (leg, paws, bp, skin))
    return {'leg plates x4': round(leg, 3), 'body plates + neck': round(bp, 3), 'body skins (printed PETG)': round(skin, 3),
            'paws (TPU) x4': round(paws, 3)}


def main():
    os.makedirs(STL, exist_ok=True)
    parts, th_t, rel = module()
    g = layout()
    b, dock = body(g)
    allp = legs(g, parts)
    for n, (m, mat) in b.items():                          # the body is drawn about the hip axes: lift it to HH
        allp[f'{n}.body'] = (m.copy().apply_translation([0, 0, HH]), mat)
    dock = (dock[0], dock[1], dock[2] + HH)
    ms = mass(parts, b)
    json.dump(ms, open(os.path.join(OUT, 'mass.json'), 'w'), indent=1)
    # the whole robot stands on z = 0 (paws touch)
    z0 = -min(m.bounds[0][2] for m, _ in allp.values())
    recs = []
    for n, (m, mat) in allp.items():
        m = m.copy()
        m.apply_translation([0, 0, z0])
        fn = n.replace('.', '_') + '.stl'
        m.export(os.path.join(STL, fn))
        recs.append((n, fn, mat))
    bb = np.array([m.bounds for m, _ in allp.values()])
    lo, hi = bb[:, 0].min(axis=0), bb[:, 1].max(axis=0)
    dx, dy, dz = dock
    lines = [';; frog -- generated by frog/frog.py from rose body/quad.py inline_parts + frog body; do not hand-edit.',
             ';; frame: x fore, y left, z up, mm; paws on z = 0. The cortex head is head/cortex.loon, docked on the neck.']
    lines += [f'[material "{k}" {v[0]} {v[1]} {v[2]} {v[3]} {v[4]}]' for k, v in MATS.items()]
    lines.append('[use cortex [' + ' '.join(n for n, _ in CX) + ']]')
    for n, fn, mat in recs:
        lines.append(f'[root [import-mesh-scaled 0.001 0.001 0.001 "stl/{fn}"] "{mat}"]')
    for n, mat in CX:
        lines.append(f'[root [translate {dx:.3f} {dy:.3f} {dz + z0:.3f} {n}] "{mat}"]')
    open(os.path.join(OUT, 'frog.loon'), 'w').write('\n'.join(lines) + '\n')
    link = os.path.join(OUT, 'cortex.loon')
    if os.path.lexists(link):
        os.remove(link)
    os.symlink(os.path.relpath(os.path.join(HERE, '..', 'head', 'cortex.loon'), OUT), link)
    geo = dict(hip_x=g['hip_x'], plane=round(g['plane'], 1), body_len=round(2 * g['x_end'], 1), body_w=round(2 * g['wide'], 1),
               thigh_deg=round(th_t, 1), knee_rel_deg=round(rel, 1), hip_h=round(HH, 1),
               length=round(float(hi[0] - lo[0]), 1), width=round(float(hi[1] - lo[1]), 1), height_no_head=round(float(hi[2] - lo[2]), 1),
               dock_z=round(float(dz + z0), 1), deck_top_z=round(float(g['z_half'] + L.T + HH + z0), 1), hip_z=round(float(HH + z0), 1))
    json.dump(geo, open(os.path.join(OUT, 'geometry.json'), 'w'), indent=1)
    print('geometry', geo)
    print('mass', ms, 'kg')
    print(f'{len(recs)} meshes -> {STL}; frog.loon written')


if __name__ == '__main__':
    main()
