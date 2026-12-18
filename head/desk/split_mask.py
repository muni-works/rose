#!/usr/bin/env python3
"""Split the v1.21 shell into the wrapped smoked mask (front region, brow + cheek returns) and the rest.
usage: split_mask.py outdir [x0 z0 z1] -> outdir/shell-rest.stl, outdir/shell-mask.stl"""
import sys, numpy as np, trimesh
from manifold3d import Manifold, Mesh
od = sys.argv[1]; x0, z0, z1 = (float(a) for a in (sys.argv[2:5] or (46, 12, 141)))
def M(t): return Manifold(Mesh(vert_properties=np.asarray(t.vertices, np.float32), tri_verts=np.asarray(t.faces, np.uint32)))
def T(m): g = m.to_mesh(); return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts))
sh = M(trimesh.load('fab/node/node-rear.stl')) + M(trimesh.load('fab/node/node-face.stl'))
box = Manifold.cube([80.0, 140.0, z1 - z0]).translate([x0, -70.0, z0])
T(sh - box).export(f'{od}/shell-rest.stl'); T(sh ^ box).export(f'{od}/shell-mask.stl'); print('ok', sh.volume())
