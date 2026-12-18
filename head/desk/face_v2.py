#!/usr/bin/env python3
"""skul v2 face mock (Cam 2026-12-18: NEO / K1 direction): no screen, no glass; two small camera lenses set slightly
recessed in the face like human eyes; the chin camera windows are plugged (the cameras moved to the eyes).
Post-processes the v1.21 face module mesh. usage: face_v2.py outdir [EY EZ] -> face-v2.stl, eye-bezels.stl, eye-lenses.stl"""
import sys, numpy as np, trimesh, manifold3d as mf
od = sys.argv[1]; EY, EZ = (float(a) for a in (sys.argv[2:4] or (25.0, 90.0)))
FACE, PANEL_Z, STEREO_Y, STEREO_Z = 56.0, 84.0, 30.0, 28.5
def M(t): return mf.Manifold(mf.Mesh(vert_properties=np.asarray(t.vertices, np.float32), tri_verts=np.asarray(t.faces, np.uint32)))
def T(m): g = m.to_mesh(); return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts))
X = np.array([[0, 0, 1, 0], [0, 1, 0, 0], [-1, 0, 0, 0]], float)          # cylinder z-axis -> -x ... set per use
def xcyl(h, r0, r1, x0, y, z):   # cylinder along +x from x0
    return mf.Manifold.cylinder(h, r0, r1, 64).transform(np.array([[0, 0, 1, x0], [0, 1, 0, y], [-1, 0, 0, z]], float))
face = M(trimesh.load('fab/node/node-face.stl'))
plug = mf.Manifold.cube([6.0, 84.4, 84.4]).translate([FACE - 6.0, -42.2, PANEL_Z - 42.2])            # screen pocket + window filled
chin = [xcyl(8.0, 5.6, 5.6, FACE - 8.0, s * STEREO_Y, STEREO_Z) for s in (1, -1)]                     # chin camera windows filled
hull = face.hull()
face = face + ((plug + chin[0] + chin[1]) ^ hull)   # trimmed to the face's own surface
# eye sockets: Ø17 at the face, 45 deg to Ø13 at 2.5 deep, Ø8 lens bore through
for s in (1, -1):
    face = face - xcyl(2.5, 6.5, 8.5, FACE - 2.5, s * EY, EZ) - xcyl(10.0, 4.0, 4.0, FACE - 10.0, s * EY, EZ)
T(face).export(f'{od}/face-v2.stl')
bez = [xcyl(1.2, 6.5, 6.5, FACE - 2.5 - 1.2, s * EY, EZ) - xcyl(3.0, 4.6, 4.6, FACE - 5.0, s * EY, EZ) for s in (1, -1)]
T(bez[0] + bez[1]).export(f'{od}/eye-bezels.stl')
lens = [mf.Manifold.sphere(9.0, 64).translate([FACE - 2.5 - 9.0 + 1.0, s * EY, EZ]) ^ mf.Manifold.cube([3.0, 12.0, 12.0]).translate([FACE - 4.0, s * EY - 6.0, EZ - 6.0]) for s in (1, -1)]
T(lens[0] + lens[1]).export(f'{od}/eye-lenses.stl')
print('ok')
