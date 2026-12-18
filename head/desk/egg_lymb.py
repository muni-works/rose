#!/usr/bin/env python3
"""skul egg in lymb language (shop 2026-12-18): solid egg, quiet recessed eyes, no visible seam on the face (split
moves to a hidden lap underneath), one muni-orange ring at the neck (lymb J7 equivalent), optional mouth slot.
usage: egg_lymb.py outdir -> el-body.stl el-mouth.stl el-ring.stl el-collar.stl"""
import sys, numpy as np, trimesh, manifold3d as mf
od = sys.argv[1]
CX, A, B, C, ZC, XF, EY, EZ = 1.0, 67.0, 63.0, 82.0, 74.0, 48.0, 25.0, 88.0
S = mf.Manifold.sphere
def box(x0, y0, z0, x1, y1, z1): return mf.Manifold.cube([x1 - x0, y1 - y0, z1 - z0]).translate([x0, y0, z0])
def xcyl(h, r0, r1, x0, y, z): return mf.Manifold.cylinder(h, r0, r1, 64).transform(np.array([[0, 0, 1, x0], [0, 1, 0, y], [-1, 0, 0, z]], float))
def T(m, n): g = m.to_mesh(); trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts)).export(f'{od}/{n}.stl')
body = S(1.0, 160).scale([A, B, C]).translate([CX, 0, ZC]) ^ box(-100, -100, 6.0, XF, 100, 200)
# 0.5 x 45 hairline where the face flat meets the crown: chamfer the flat's edge
body = body - ((S(1.0, 160).scale([A, B, C]).translate([CX, 0, ZC]) - S(1.0, 160).scale([A - 0.5, B - 0.5, C - 0.5]).translate([CX, 0, ZC])) ^ box(XF - 0.5, -100, 0, XF + 1, 100, 200))
for s in (1, -1):
    body = body - xcyl(2.5, 6.5, 8.5, XF - 2.5, s * EY, EZ) - xcyl(10.0, 4.0, 4.0, XF - 10.0, s * EY, EZ)
mouth = box(XF - 1.2, -11.0, 55.0, XF + 1.0, 11.0, 57.2)                    # a 22 x 2.2 slot: speaker port + talk light
T(body, 'el-body'); T(body - mouth, 'el-body-mouth'); T(mouth ^ box(XF - 1.2, -11, 55, XF - 0.9, 11, 57.2), 'el-mouth')
T(mf.Manifold.cylinder(3.0, 31.0, 31.0, 128).translate([4.0, 0, 3.0]) - mf.Manifold.cylinder(3.0, 28.0, 28.0, 128).translate([4.0, 0, 3.0]), 'el-ring')
T(mf.Manifold.cylinder(3.0, 28.0, 28.0, 128).translate([4.0, 0, 3.0]) + mf.Manifold.cylinder(3.0, 31.0, 31.0, 128).translate([4.0, 0, 0.0]), 'el-collar')
bez = mf.Manifold.batch_boolean([xcyl(1.2, 6.5, 6.5, XF - 3.7, s * EY, EZ) - xcyl(3.0, 4.6, 4.6, XF - 5.0, s * EY, EZ) for s in (1, -1)], mf.OpType.Add)
lens = mf.Manifold.batch_boolean([S(9.0, 64).translate([XF - 10.5, s * EY, EZ]) ^ box(XF - 4.0, s * EY - 6, EZ - 6, XF - 1.0, s * EY + 6, EZ + 6) for s in (1, -1)], mf.OpType.Add)
T(bez, 'el-bez'); T(lens, 'el-lens')
