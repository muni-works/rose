#!/usr/bin/env python3
"""skul v2 form studies (Cam 2026-12-18): three head silhouettes, all with the v2 eyes (recessed camera lenses),
no screen, sized for the v2 internals (~125 W x 130 D x 150 H), foot at z 0, face toward +x.
  f1 egg  (NEO): one ellipsoid, a flat oval face cut on it, foot cut flat
  f2 pod  (K1): a rounded box with a recessed face pad
  f3 skull: cranium + narrower face + jaw, hulled; face flat, occiput swelling back
Each is a solid exterior (renders only). The split line for a two-shell print / mould is noted in SKUL-V2.md.
usage: form_studies.py outdir -> f{1,2,3}-{head,bezels,lenses}.stl"""
import sys, numpy as np, trimesh, manifold3d as mf
od = sys.argv[1]
S = mf.Manifold.sphere
def ell(a, b, c, x, y, z, n=96): return S(1.0, n).scale([a, b, c]).translate([x, y, z])
def box(x0, y0, z0, x1, y1, z1): return mf.Manifold.cube([x1 - x0, y1 - y0, z1 - z0]).translate([x0, y0, z0])
def xcyl(h, r0, r1, x0, y, z): return mf.Manifold.cylinder(h, r0, r1, 64).transform(np.array([[0, 0, 1, x0], [0, 1, 0, y], [-1, 0, 0, z]], float))
def T(m): g = m.to_mesh(); return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts))
def hull(*ms): return mf.Manifold.batch_hull(list(ms))

def eyes(head, xf, ez, ey=25.0):
    """v2 eyes on a face plane at x = xf: socket Ø17 -> Ø13 x 2.5 deep, bezel ring, domed lens 1.5 below the face."""
    for s in (1, -1):
        head = head - xcyl(2.5, 6.5, 8.5, xf - 2.5, s * ey, ez) - xcyl(10.0, 4.0, 4.0, xf - 10.0, s * ey, ez)
    bez = mf.Manifold.batch_boolean([xcyl(1.2, 6.5, 6.5, xf - 3.7, s * ey, ez) - xcyl(3.0, 4.6, 4.6, xf - 5.0, s * ey, ez) for s in (1, -1)], mf.OpType.Add)
    lens = mf.Manifold.batch_boolean([S(9.0, 64).translate([xf - 10.5, s * ey, ez]) ^ box(xf - 4.0, s * ey - 6, ez - 6, xf - 1.0, s * ey + 6, ez + 6) for s in (1, -1)], mf.OpType.Add)
    return head, bez, lens

forms = {}
# f1 egg: 124 W x 128 D x 156 H ellipsoid, oval face flat at x 52, foot flat at z 0
h = ell(64, 62, 82, -2, 0, 74) ^ box(-100, -100, 0, 52, 100, 200)
forms['f1'] = eyes(h, 52.0, 88.0)
# f2 pod: rounded box 124 W x 126 D x 140 H (r 26), face pad recessed 1.5 on the front
c = [S(26.0, 64).translate([x, y, z]) for x in (-37, 37) for y in (-36, 36) for z in (26, 114)]
h = hull(*c)
padr = hull(*[S(10.0, 48).translate([63 - 1.5 + 10, y, z]) for y in (-36, 36) for z in (44, 118)])   # rounded pad outline
h = h - padr
forms['f2'] = eyes(h, 61.5, 86.0)
# f3 skull: cranium (back, high) + face (narrower, front) + jaw (low, front), hulled; face flat at x 54, foot z 0
cr = ell(66, 62, 64, -14, 0, 92)
fa = ell(36, 50, 60, 26, 0, 80)
jw = ell(34, 40, 26, 22, 0, 30)
h = hull(cr, fa, jw) ^ box(-100, -100, 0, 54, 100, 200)
forms['f3'] = eyes(h, 54.0, 92.0)
for k, (hd, bz, ln) in forms.items():
    T(hd).export(f'{od}/{k}-head.stl'); T(bz).export(f'{od}/{k}-bezels.stl'); T(ln).export(f'{od}/{k}-lenses.stl')
    print(k, np.round(T(hd).bounds, 1).tolist())
