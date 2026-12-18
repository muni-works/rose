#!/usr/bin/env python3
"""skul tilt module in lymb language (2026-12-18): a soft turned drum (the pitch RS00, axis y) on a short round neck
over the bottom chuk; a saddle yoke over the drum carries the top chuk. The drum is fixed to the base; the yoke hangs
on the drum's output caps (y +-31) and pitches about PZ. No visible fasteners, metal only where it works (caps,
chuk plates), one orange ring at the top chuk.
usage: tilt_module.py outdir -> tm-base.stl tm-caps.stl tm-yoke.stl tm-chuk-top.stl tm-chuk-bot.stl tm-foot.stl"""
import sys, numpy as np, trimesh, manifold3d as mf
od = sys.argv[1]; DR = float(sys.argv[2]) if len(sys.argv) > 2 else 24.0   # drum radius: 24 = EduLite 05 (46 x 46 x 44, 242 g), 29.5 = RS00
PZ = 16.0 + DR + 1.5                                      # drum sits 1.5 above the bottom chuk plate
def T(m, n): g = m.to_mesh(); trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts)).export(f'{od}/{n}.stl')
def zc(h, r0, z, r1=None, n=128): return mf.Manifold.cylinder(h, r0, r0 if r1 is None else r1, n).translate([0, 0, z])
def yc(h, r, y0, r1=None, n=128):   # cylinder along +y from y0 at the pitch axis
    return mf.Manifold.cylinder(h, r, r if r1 is None else r1, n).transform(np.array([[1, 0, 0, 0], [0, 0, 1, y0], [0, -1, 0, PZ]], float))
# drum: Ø50 x 56 with 2 mm soft edges (hull of a Ø50 x 52 and a Ø46 x 56), 0.8 recessed faces for the caps
drum = mf.Manifold.hull(yc(52.0, DR, -26.0) + yc(56.0, DR - 2.0, -28.0)) - yc(1.0, DR - 7.5, 27.2) - yc(1.0, DR - 7.5, -28.2)
caps = yc(0.8, DR - 7.7, 27.2) + yc(0.8, DR - 7.7, -28.0)
# neck: chuk plate Ø62 x 6 at z 10, soft flare up into a Ø34 round post that meets the drum's underside
chuk_bot = zc(6.0, 31.0, 10.0)
neck = mf.Manifold.hull(zc(2.0, 29.0, 16.0) + zc(4.0, min(20.0, DR - 4.0), 21.0))
base = drum + neck
# yoke: a saddle hulled from the two cap bosses (outside the drum ends) and the top plate, minus the drum's swept
# clearance (Ø53 full length) so it can pitch; ears are Ø30 x 4 discs on the caps
ears = yc(4.0, 17.0, 28.6) + yc(4.0, 17.0, -32.6)
top = zc(3.5, 26.0, PZ + DR) + mf.Manifold.batch_boolean([zc(3.5, 8.0, PZ + DR).translate([0, sy * 28.6, 0]) for sy in (1, -1)], mf.OpType.Add)
yoke = (mf.Manifold.hull(ears + top) - yc(57.2, DR + 1.0, -28.6)) ^ mf.Manifold.cube([200, 200, 200]).translate([-100, -100, PZ - 2])
yoke = yoke + ears
chuk_top = zc(4.0, 28.0, PZ + DR + 3.5)   # skul sits at PZ + DR + 7.5
foot = zc(10.0, 52.0, 0.0) - zc(1.0, 31.5, 9.01)
for n, m in (('tm-base', base), ('tm-caps', caps), ('tm-yoke', yoke), ('tm-chuk-top', chuk_top), ('tm-chuk-bot', chuk_bot), ('tm-foot', foot)):
    T(m, n); print(n, round(m.volume() / 1000, 1), len(m.decompose()))
print('PZ', PZ, 'skul_z', PZ + DR + 7.5)
