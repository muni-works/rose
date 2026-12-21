"""rose (full) with two Lymb Pros: standing overlaps of every arm part with every body part, both sides, at the zero,
rest and carry poses. Run from body/:  python lymb_overlap.py
A shell that is not a closed solid is taken as its convex hull. Overlaps over 0.05 cc are listed."""
import os
import sys
import numpy as np
import trimesh
from manifold3d import Manifold, Mesh
import k1_structure as KS

VARIANT = sys.argv[1] if len(sys.argv) > 1 else 'full'
KS.use(VARIANT)
import k1_design as KD
import lymb_arms as LA

toM = lambda m: Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))
J, M = KS.world()
D = KD.design()
body = [(n, toM(m)) for n, m in D + KD.structure(D) if not n.startswith('lymb-')]
body = [(n, s) for n, s in body if s.volume() > 0]
bad = 0
for pose in ('zero', 'rest', 'carry'):
    arms = []
    for n, m in LA.parts(J, pose):
        s = toM(m)
        arms.append((n, s if s.volume() > 0 else toM(trimesh.convex.convex_hull(m.vertices))))
    hits = []
    for n, a in arms:
        ab = a.bounding_box()
        for m, b in body + [(k, v) for k, v in arms if k[-2] != n[-2]]:
            bb = b.bounding_box()
            if any(ab[3 + k] < bb[k] or bb[3 + k] < ab[k] for k in range(3)):
                continue
            v = (a ^ b).volume() / 1e3
            if v > 0.05 and not (m.startswith('lymb-') and m < n):
                hits.append('  %-22s x %-22s %6.1f cc' % (n, m, v))
    print('%s: %d arm parts, %d overlaps' % (pose, len(arms), len(hits)))
    print('\n'.join(hits)) if hits else None
    bad += len(hits)
