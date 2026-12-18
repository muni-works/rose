"""A plain standing man for size comparison in renders. ROSE_SCALE_MAN=1 with vcad_export.py puts him beside the robot.

Not anthropometric data, a mannequin: 1750 mm tall (about the average adult male), shoulders 460 wide, built from
tapered capsules. Frame as the body: x fore, y left, z up, mm, soles on z = 0.
"""
import numpy as np
import trimesh
from manifold3d import Manifold, Mesh

H = 1750.0


def _ball(c, r, k=(1.0, 1.0, 1.0)):
    m = trimesh.creation.icosphere(subdivisions=3, radius=1.0)
    return m.vertices * (r * np.asarray(k)) + np.asarray(c, float)


def _hull(*balls):
    h = trimesh.convex.convex_hull(np.vstack(balls))
    return Manifold(Mesh(vert_properties=np.asarray(h.vertices, np.float32), tri_verts=np.asarray(h.faces, np.uint32)))


def man(at=(0.0, 0.0), height=H):
    """the figure as a trimesh, standing at (x, y), scaled to height."""
    P = [_hull(_ball((10, 0, 1638), 1.0, (98, 78, 112))),                                   # head
         _hull(_ball((0, 0, 1500), 56), _ball((5, 0, 1560), 54)),                           # neck
         _hull(_ball((0, 150, 1400), 62, (1.3, 1, 1)), _ball((0, -150, 1400), 62, (1.3, 1, 1)),   # chest
               _ball((5, 95, 1120), 62, (1.5, 1, 1)), _ball((5, -95, 1120), 62, (1.5, 1, 1))),
         _hull(_ball((5, 95, 1120), 62, (1.5, 1, 1)), _ball((5, -95, 1120), 62, (1.5, 1, 1)),     # waist and hips
               _ball((0, 95, 930), 88, (1.2, 1, 1)), _ball((0, -95, 930), 88, (1.2, 1, 1)))]
    for s in (1.0, -1.0):
        P += [_hull(_ball((0, s * 95, 900), 90), _ball((5, s * 90, 500), 60)),              # thigh
              _hull(_ball((5, s * 90, 500), 60), _ball((-10, s * 88, 330), 58), _ball((-5, s * 85, 95), 40)),   # shin
              _hull(_ball((-30, s * 88, 40), 40), _ball((150, s * 92, 26), 26, (1.4, 1.5, 1.0))),   # foot
              _hull(_ball((0, s * 195, 1410), 62), _ball((0, s * 222, 1120), 44)),          # upper arm
              _hull(_ball((0, s * 222, 1120), 44), _ball((25, s * 232, 870), 30)),          # forearm
              _hull(_ball((40, s * 234, 790), 1.0, (40, 22, 80)))]                          # hand
    M = P[0]
    for p in P[1:]:
        M += p
    o = M.to_mesh()
    V = np.asarray(o.vert_properties)[:, :3].astype(float)
    V[:, 2] -= V[:, 2].min()
    V *= height / V[:, 2].max()
    V[:, :2] += np.asarray(at, float)
    return trimesh.Trimesh(V, np.asarray(o.tri_verts), process=False)


def loon(outdir, at, height=H):
    """write the STL into outdir; (material line, fragment) for the .loon."""
    import os
    man(at, height).export(os.path.join(outdir, 'scale-man.stl'))
    return ('[material "scale_man" 0.62 0.63 0.64 0.0 0.8]',
            '\n[let scale_man [import-mesh-scaled 0.001 0.001 0.001 "scale-man.stl"]]\n[root scale_man "scale_man"]\n')
