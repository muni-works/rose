"""frog fab package, per variant: laser-cut plates (DXF per part + cutlist), printed parts (STL + list), turned and
bought mechanical parts (list), all from the model. Regenerate, don't edit by hand.
    uv run -q --with 'manifold3d<3' --with numpy --with trimesh --with scipy --with shapely --with ezdxf \\
       --with networkx --with mapbox_earcut python frog/fab/make.py [pro|mini|max]   -> frog/fab/<v>/
Plates are cut by an online laser service (SendCutSend class), so no sheet nesting: one DXF per distinct part,
true size, mm, layer CUT. Multi-layer parts (crank, shin, yoke base) are N identical 3.2 mm layers, bonded+bolted.
Mirror parts (left/right, front/rear) are the same through-cut part turned over."""
import csv
import math
import os
import sys
import numpy as np
import trimesh
import ezdxf
from shapely.geometry import Polygon
from shapely import affinity
from shapely.ops import unary_union

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import frog as F            # noqa: E402
import legu as U            # noqa: E402
from manifold3d import Manifold, Mesh   # noqa: E402

T = 3.2
LEG_PLATES = {'thigh-outer': 'TO', 'thigh-inner': 'TI', 'knee-crank': 'CRK', 'shin': 'SH', 'yoke-f1': 'F1', 'yoke-f2': 'F2'}
SKIP_PRINT_SPLIT = 250.0                                 # P1S bed: anything longer is split (see README)
BODY_PLATES = ('wall-front', 'wall-rear', 'deck-top', 'deck-belly', 'neck-l', 'neck-r')
PRINTED = {'nerv-btn-power': 'PETG', 'nerv-btn-mode': 'PETG', 'nerv-btn-pair': 'PETG', 'nerv-stop': 'PETG red', 'skin': 'PETG', 'accent': 'PETG', 'saddle': 'PETG', 'handle': 'PETG', 'neck-collar': 'PETG',
           'cap-hip': 'PETG', 'cap-hip-ring': 'PETG', 'cap-knee': 'PETG', 'thigh-cover': 'PETG', 'paw': 'TPU 95A'}


def toM(m):
    return Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))


def section(m, ax, at):
    perm = np.eye(3)[[i for i in range(3) if i != ax] + [ax]]
    sec = toM(m).transform(np.hstack([perm, np.zeros((3, 1))])).slice(at)
    out = Polygon()
    for p in sec.to_polygons():                              # even-odd: the axis permutation may mirror the winding
        if len(p) >= 3:
            out = out.symmetric_difference(Polygon(np.asarray(p)).buffer(0))
    return out.simplify(0.02)


def flat(p):
    r = p.minimum_rotated_rectangle
    c = np.asarray(r.exterior.coords)[:4]
    e = c[1] - c[0] if np.linalg.norm(c[1] - c[0]) >= np.linalg.norm(c[2] - c[1]) else c[2] - c[1]
    p = affinity.rotate(p, -np.degrees(np.arctan2(e[1], e[0])), origin='centroid')
    return affinity.translate(p, -p.bounds[0], -p.bounds[1])


def dxf(path, p):
    doc = ezdxf.new('R2000', setup=True)
    doc.units = ezdxf.units.MM
    doc.layers.add('CUT', color=1)
    msp = doc.modelspace()
    for g in (p.geoms if p.geom_type == 'MultiPolygon' else [p]):
        for r in [g.exterior] + list(g.interiors):
            msp.add_lwpolyline(list(r.coords), close=True, dxfattribs={'layer': 'CUT'})
    doc.saveas(path)


def holes(p):
    out = []
    for g in (p.geoms if p.geom_type == 'MultiPolygon' else [p]):
        for r in g.interiors:
            q = Polygon(r)
            d = 2 * math.sqrt(q.area / math.pi)
            if abs(q.length - math.pi * d) < 0.05 * q.length and d < 12:
                out.append(round(d, 1))
    return out


def split(name, m, bed=SKIP_PRINT_SPLIT):
    """cut a printed part in halves on its longest axis until every piece fits the bed (any orientation of the
    piece's bounding box): name-a, name-b, name-a-a ... Halves bond with CA + a printed dowel, or heat-set M3 at a lap."""
    ext = m.extents
    if sorted(ext)[1] <= bed and sorted(ext)[2] <= bed * 1.41:     # fits on the diagonal with the short side up
        if max(ext) <= bed or sorted(ext)[0] <= bed:
            if max(ext) <= bed:
                return [(name, m)]
    ax = int(np.argmax(ext))
    c = m.bounds.mean(0)[ax]
    nrm = np.eye(3)[ax]
    M_ = toM(m)
    out = []
    for tag, n_, o in (('a', nrm, c), ('b', -nrm, -c)):
        piece = M_.trim_by_plane(tuple(n_), float(o))
        g = piece.to_mesh()
        t = trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts), process=False)
        if len(t.faces):
            out += split(f'{name}-{tag}', t, bed)
    return out


def main(v):
    out = os.path.join(HERE, v)
    import shutil
    shutil.rmtree(out, ignore_errors=True)
    for sub in ('plates', 'print'):
        os.makedirs(os.path.join(out, sub), exist_ok=True)
    g = F.layout(v)
    lg = g['leg']
    th, kq = lg.stance()
    lp = lg.parts(th, kq)
    body, _, _ = F.body(g)
    plates = []                                              # name, profile, layers, qty per robot, material
    for n, band in LEG_PLATES.items():
        y0, y1 = getattr(lg, band)
        lay = max(1, round((y1 - y0) / T))
        plates.append((n, section(lp[n][0], 1, (y0 + y1) / 2), lay, 4, '5052-H32 3.2 mm'))
    x0 = lg.base_x - 2 * T
    plates.append(('yoke-base', section(lp['yoke-base'][0], 0, x0 + T), 2, 4, '5052-H32 3.2 mm'))
    for n in BODY_PLATES:
        m = body[n][0]
        ax = int(np.argmin(m.extents))
        plates.append((n, section(m, ax, m.bounds.mean(0)[ax]), 1, 1, '5052-H32 3.2 mm'))
    m = body['nerv-plate'][0]                                  # nerv adapter plate (provisional)
    plates.append(('nerv-plate', section(m, 0, m.bounds.mean(0)[0]), 1, 1, '6061-T6 2.0 mm'))
    rows = []
    for n, p, lay, q, mat in plates:
        p = flat(p)
        dxf(os.path.join(out, 'plates', f'{n}.dxf'), p)
        hs = holes(p)
        rows.append([n, lay * q, f'{p.bounds[2]:.1f} x {p.bounds[3]:.1f}', mat, f'{lay} layer(s) x {q}' if lay > 1 else f'x {q}',
                     ' '.join(f'{c}x Ø{d}' for d, c in sorted({d: hs.count(d) for d in hs}.items())), round(p.area / 100, 1)])
    with open(os.path.join(out, 'plates', 'cutlist.csv'), 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['part', 'pieces per robot', 'size mm', 'material', 'make-up', 'round holes (cut; ream the pin holes H7)', 'area cm2 each'])
        w.writerows(rows)
    # printed parts: one leg's (x4) and the body's, in their model pose (re-orient in the slicer)
    prow = []
    for src, parts, q in (('leg', lp, 4), ('body', body, 1)):
        for n, (m, mat) in parts.items():
            if n in PRINTED:
                for pn, pm in split(n, m):
                    pm.export(os.path.join(out, 'print', f'{pn}.stl'))
                    e = np.sort(pm.extents)
                    prow.append([pn, q, PRINTED[n], f'{e[2]:.0f} x {e[1]:.0f} x {e[0]:.0f} mm'])
    with open(os.path.join(out, 'print', 'printlist.csv'), 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['part', 'qty per robot', 'material', 'size'])
        w.writerows(prow)
    # turned + bought mechanical (per robot)
    rd, k = lg.rod, lg.k
    lg.rod_len_c = lg.rod_len()
    Lr = lg.rod_len_c
    sp_len = lg.TO[0] - lg.TI[1]
    hub_d = lg.m['out'][0] + 12
    br = '10 x 10 x 2' if lg.m['D'] < 80 else '15 x 15 x 3'
    bolt = 'M4' if lg.m['D'] < 80 else 'M5'
    mech = [
        ('pushrod', 4, f"{rd['tube'][2]}, OD {rd['tube'][0]:g}, cut {Lr - 2 * rd['eye'] * 0.9:.1f} mm; set {Lr:.1f} mm pin to pin "
                       f"with the rod ends (RH one end, LH the other: turnbuckle trim)", 'turned'),
        ('rod ends', 8, f"{rd['rod_end']}", 'bought'),
        ('linkage pins', 8, f"ISO 7379 shoulder bolt Ø{rd['pin']:g} (12.9), shoulder through the rod-end ball into the "
                            f"{rd['lay']}-layer plate stack, nyloc behind; Loctite 243", 'bought'),
        ('knee axles', 4, f"ISO 7379 shoulder bolt Ø{rd['axle']:g}, grip {lg.TO[1] - lg.TI[0]:.1f} mm (thigh-inner to thigh-outer), nyloc", 'bought'),
        ('knee bushings', 8, f"PTFE-lined flanged bushing {rd['axle']:g} ID x {rd['axle'] + 2:g} OD x 3 (iglidur / GGB class), "
                             f"one each side of the shin stack", 'bought'),
        ('knee-crank hub', 4, f"Ø{hub_d - 4:.0f} x {lg.CRK[0] - lg.KM[1]:.1f} mm 6061 spacer between the knee motor output and the crank: "
                              f"{lg.m['out'][1]}x Ø{lg.m['hole_out']} on Ø{lg.m['out'][0]:g}, + the motor's 3 dowels (spec book)", 'turned'),
        ('thigh spacers', 8, f"Ø{12 * k:.0f} x {sp_len:.1f} mm 6061, tapped M4 both ends (2 per leg, placed off the pushrod's sweep)", 'turned'),
        ('yoke angle brackets', 16, f"{br} 6061 angle, {('10' if lg.m['D'] < 80 else '15')} mm long, one {bolt} hole per leg (4 per yoke)", 'cut from bar'),
        ('body angle brackets', 8, '15 x 15 x 3 6061 angle, 15 mm long, one M4 hole per leg (wall to top deck x4, wall to belly x4)', 'cut from bar'),
        ('neck angle brackets', 4, '15 x 10 x 3 6061 angle, 15 mm long, one M4 hole per leg (inboard of the neck plates)', 'cut from bar'),
        ('accessory rails', 2, '8 x 10 mm 6061 bar, to the saddle length, M5 slots', 'bought bar'),
        ('hard stops', 8, f"TPU 95A bumpers on the thigh box at knee {lg.stop_lo:.0f} and {lg.stop_hi:.0f} deg interior "
                          f"(frog/linkage.py: inside the four-bar's usable stroke); firmware soft limits 3 deg inside", 'print'),
        ('knee torque cap', 1, 'FIRMWARE, not a part: near the stops the knee torque limit falls with the pushrod lever '
                               '(frog/out/linkage.json) so the rod force stays under its design value', 'firmware'),
        ('skin inserts', 4, 'M3 heat-set inserts melted into the skin over the top deck\'s 4 skin holes (no bosses modelled: add a 2 mm pad of PETG)', 'bought'),
        ('nerv light pipe', 1, 'clear PC bar, 13 x 5 x ~7.5 mm, over the LED strip (provisional; or a printed clear-resin bar)', 'bought'),
        ('nerv standoffs', 4, 'PEM SO-M3 x 10 in a 2 mm 6061 adapter plate (95x62, 4x M3 to the aft wall); + 7 mm 6061 spacer block, 2x M3, with 30x15x3 gap pad (provisional)', 'bought'),
        ('fasteners', 1, 'M3 / M4 / M5 SHCS + nyloc kit sized from the cutlist holes; Loctite 243 on motor bolts', 'bought'),
    ]
    with open(os.path.join(out, 'mechanical.csv'), 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['part', 'qty per robot', 'spec', 'make'])
        w.writerows(mech)
    print(f'{v}: {len(rows)} distinct plates, {sum(r[1] for r in rows)} pieces; {len(prow)} printed parts; {len(mech)} mechanical lines -> frog/fab/{v}/')
    for r in rows:
        print('  ', r[:6])


if __name__ == '__main__':
    for v in (sys.argv[1:] or ['pro']):
        main(v)
