#!/usr/bin/env python3
"""skul v2 egg (Cam picked form 1, 2026-12-18). Ellipsoid 66 x 63 x 82 (x, y, z radii) centred (2, 0, 74), the flat
oval face cut at x 48, the foot cut at z 0: 126 W x 112 D x 156 H. Wall 2.5. The v2 eyes (recessed camera lenses)
sit on the face at y +-25, z 88. Split for print / mould: a face plate (x >= SPLIT) and a crown (the rest), seam on
a vertical plane so both halves draft straight off it.
Fit (checked against the interior, see SKUL-V2.md): nogn vertical at x -52..33 z 46..102, pack (b) x -42..30
y -45..-19 z 42..108, AR0234 eye boards 20 deep behind each eye.
usage: egg.py outdir -> egg-crown.stl egg-face.stl egg-lids.stl egg-bezels.stl egg-lenses.stl egg-solid.stl"""
import sys, numpy as np, trimesh, manifold3d as mf
od = sys.argv[1]
CX, A, B, C, ZC, XF, W, SPLIT, EY, EZ = 1.0, 67.0, 63.0, 82.0, 74.0, 48.0, 2.5, 18.0, 25.0, 88.0
S = mf.Manifold.sphere
def box(x0, y0, z0, x1, y1, z1): return mf.Manifold.cube([x1 - x0, y1 - y0, z1 - z0]).translate([x0, y0, z0])
def xcyl(h, r0, r1, x0, y, z): return mf.Manifold.cylinder(h, r0, r1, 64).transform(np.array([[0, 0, 1, x0], [0, 1, 0, y], [-1, 0, 0, z]], float))
def T(m): g = m.to_mesh(); return trimesh.Trimesh(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts))
outer = S(1.0, 160).scale([A, B, C]).translate([CX, 0, ZC]) ^ box(-100, -100, 0, XF, 100, 200)
inner = S(1.0, 160).scale([A - W, B - W, C - W]).translate([CX, 0, ZC]) ^ box(-100, -100, W, XF - W, 100, 200)
shell = outer - inner
for s in (1, -1):
    shell = shell - xcyl(2.5, 6.5, 8.5, XF - 2.5, s * EY, EZ) - xcyl(10.0, 4.0, 4.0, XF - 10.0, s * EY, EZ)
    shell = shell + (xcyl(8.0, 9.5, 9.5, XF - W - 8.0, s * EY, EZ) - xcyl(10.0, 4.0, 4.0, XF - 12.0, s * EY, EZ) - xcyl(2.6, 6.5, 8.5, XF - 2.5, s * EY, EZ))  # socket boss
chuk = mf.Manifold.cylinder(3.5, 30.0, 30.0, 96).translate([4.0, 0, -1.0])     # chuk tool-plate recess in the foot
shell = shell - chuk
def zcyl(h, r, x, y, z, n=32): return mf.Manifold.cylinder(h, r, r, n).translate([x, y, z])
def ycyl(h, r, x, y, z, n=24): return mf.Manifold.cylinder(h, r, r, n).transform(np.array([[1, 0, 0, x], [0, 0, 1, y], [0, -1, 0, z]], float))
U = mf.OpType.Add
# DETAIL (v0 test print) ------------------------------------------------------------------------------------------
# seam: the face cap carries a 1.2 x 4 tongue that runs into the crown's inner wall (a 0.2 clearance groove), and
# the outside gets a 1.0 x 0.8 reveal so the parting line reads as a deliberate edge around the face
band = (S(1.0, 160).scale([A - W + 0.05, B - W + 0.05, C - W + 0.05]).translate([CX, 0, ZC])
        - S(1.0, 160).scale([A - W - 1.2, B - W - 1.2, C - W - 1.2]).translate([CX, 0, ZC]))
tongue = band ^ box(SPLIT - 4.0, -100, W + 4, SPLIT + 0.5, 100, 200)
groove = (S(1.0, 160).scale([A - W + 0.25, B - W + 0.25, C - W + 0.25]).translate([CX, 0, ZC])
          - S(1.0, 160).scale([A - W - 1.4, B - W - 1.4, C - W - 1.4]).translate([CX, 0, ZC])) ^ box(SPLIT - 4.2, -100, W + 4, SPLIT, 100, 200)
reveal = (outer - S(1.0, 160).scale([A - 0.5, B - 0.5, C - 0.5]).translate([CX, 0, ZC])) ^ box(SPLIT - 0.25, -100, 0, SPLIT + 0.25, 100, 200)
# fastening: two hooks at the brow snap into crown windows; one M2.5 screw from the foot into a chin boss
hooks = mf.Manifold.batch_boolean([box(SPLIT - 7.0, s * 18 - 5, 141.0, SPLIT + 0.5, s * 18 + 5, 143.0) + box(SPLIT - 7.0, s * 18 - 5, 143.0, SPLIT - 5.0, s * 18 + 5, 145.0) for s in (1, -1)], U) ^ (inner + band)
hook_win = mf.Manifold.batch_boolean([box(SPLIT - 7.4, s * 18 - 5.4, 142.6, SPLIT - 4.6, s * 18 + 5.4, 148.0) for s in (1, -1)], U)
chin_boss = (zcyl(14.0, 4.5, 30.0, 0, W) - zcyl(14.0, 1.8, 30.0, 0, W)) ^ inner.hull()     # M2.5 heat-set (Ø3.6) in cap
chin_hole = zcyl(10.0, 1.4, 30.0, 0, -1.0) + zcyl(1.6, 2.6, 30.0, 0, -0.01)                  # clearance + head counterbore
# nogn: 4 standoff posts off the floor, M2.5 inserts, board at y -15 (module +y), corners per nogn 85 x 56
posts = mf.Manifold.batch_boolean([zcyl(58.0 - W + 0.5, 3.0, x, -12.0, W - 0.5) - zcyl(8.0, 1.8, x, -12.0, 58.0 - 8.0) for x in (-48.0, 33.0)], U) ^ inner
# speakers: a Ø36 dot field on each side of the crown (two 28 mm drivers), Ø1.4 holes on a 3.2 pitch
spk = []
for s in (1, -1):
    for i in range(-6, 7):
        for j in range(-6, 7):
            yz = np.array([i * 3.2 + (j % 2) * 1.6, j * 2.77])
            if np.hypot(*yz) <= 18.0:
                spk.append(ycyl(14.0, 0.7, -10.0 + yz[0], s * (B - 6.0) - (7.0 if s < 0 else 0), 82.0 + yz[1]).transform(np.eye(4)[:3]) if False else
                           mf.Manifold.cylinder(14.0, 0.7, 0.7, 12).transform(np.array([[1, 0, 0, -10.0 + yz[0]], [0, 0, s, s * (B - 8.0)], [0, 1, 0, 82.0 + yz[1]]], float)))
# mics: 4 x Ø1.0 on the crown top, a 40 mm square around the crown's apex (nogn J20 array)
mics = [zcyl(10.0, 0.5, CX + dx, dy, ZC + C - 8.0, 12) for dx in (-20, 20) for dy in (-20, 20)]
# privacy: each eye gets a 14 x 30 slot behind it for a printed eyelid slider (closed = covers the lens), driven by
# one lever out the crown's back through a 3 x 24 slot; the lid itself is a separate part (egg-lids.stl)
lid_track = mf.Manifold.batch_boolean([box(XF - W - 10.6, s * EY - 7.5, EZ - 22.0, XF - W - 8.4, s * EY + 7.5, EZ + 22.0) for s in (1, -1)], U)
track_body = mf.Manifold.batch_boolean([box(XF - W - 12.6, s * EY - 9.5, EZ - 24.0, XF - W - 6.4, s * EY + 9.5, EZ + 24.0) for s in (1, -1)], U) ^ inner
lids = mf.Manifold.batch_boolean([box(XF - W - 10.4, s * EY - 7.0, EZ + 2.0, XF - W - 8.6, s * EY + 7.0, EZ + 18.0) for s in (1, -1)], U)
shell = (shell - xcyl(20.0, 4.0, 4.0, XF - 22.0, EY, EZ) - xcyl(20.0, 4.0, 4.0, XF - 22.0, -EY, EZ))
edge = (outer - S(1.0, 160).scale([A - 0.5, B - 0.5, C - 0.5]).translate([CX, 0, ZC])) ^ box(XF - 0.5, -100, 0, XF + 1, 100, 200)
mouth = mf.Manifold.batch_boolean([xcyl(8.0, 0.7, 0.7, XF - 7.0, y, z) for z, ys in ((57.4, np.arange(-9.0, 9.1, 3.0)), (54.8, np.arange(-7.5, 7.6, 3.0)))
                                   for y in ys], mf.OpType.Add)   # mouth: 13 x Ø1.4 holes in two staggered rows, 18 wide
mouth_box = box(XF - W - 8.0, -14.0, 50.0, XF - W, 14.0, 62.2) ^ inner   # light/acoustic chamber boss behind it
shell = shell + (mouth_box - box(XF - W - 6.0, -12.0, 52.0, XF - W + 0.1, 12.0, 60.2))
# PAN IN THE HEAD (Cam 2026-12-18): a yaw RS00 (Ø57 x 51) stands on the foot at x 4; its output flange drops through
# a Ø60 floor opening to the chuk below, so the whole egg turns on it. nogn + pack ride 12 mm higher (z 58 / 54).
yaw_seat = (zcyl(6.0, 33.0, 4.0, 0, W - 0.5, 96) - zcyl(6.0, 29.0, 4.0, 0, W - 1.0, 96)) ^ inner
# USB-C under the occiput: receptacle slot 9.2 x 3.4 (r 1.6) through the back wall at z 34, normal to the shell there
usb = mf.Manifold.hull(mf.Manifold.batch_boolean([mf.Manifold.cylinder(14.0, 1.7, 1.7, 24).transform(np.array([[0, 0, -1, -50.0], [0, 1, 0, y], [1, 0, 0, 34.0]], float)) for y in (-2.9, 2.9)], U))
usb_boss = box(-60.0, -9.0, 28.0, -50.0, 9.0, 40.0) ^ inner
shell = shell + yaw_seat + usb_boss
shell = (shell + posts + chin_boss) - edge - mouth - groove - usb - zcyl(10.0, 29.6, 4.0, 0, -2.0, 96) - reveal - hook_win - chin_hole \
        - mf.Manifold.batch_boolean(spk + mics, U)
cap = (shell ^ box(SPLIT, -100, -10, 100, 100, 200)) + tongue + (chin_boss ^ box(SPLIT, -100, -10, 100, 100, 200)) + hooks
crown = shell - box(SPLIT, -100, -10, 100, 100, 200) - groove - hook_win
for n, m in (('egg-face', cap), ('egg-crown', crown)):
    t = T(m); t.export(f'{od}/{n}.stl'); print(n, 'watertight', t.is_watertight, 'vol cm3', round(m.volume() / 1000, 1), 'parts', len(m.decompose()))
T(outer).export(f'{od}/egg-solid.stl')
bez = mf.Manifold.batch_boolean([xcyl(1.2, 6.5, 6.5, XF - 3.7, s * EY, EZ) - xcyl(3.0, 4.6, 4.6, XF - 5.0, s * EY, EZ) for s in (1, -1)], mf.OpType.Add)
lens = mf.Manifold.batch_boolean([S(9.0, 64).translate([XF - 10.5, s * EY, EZ]) ^ box(XF - 4.0, s * EY - 6, EZ - 6, XF - 1.0, s * EY + 6, EZ + 6) for s in (1, -1)], mf.OpType.Add)
T(bez).export(f'{od}/egg-bezels.stl'); T(lens).export(f'{od}/egg-lenses.stl')
cams = mf.Manifold.batch_boolean([box(XF - W - 20.0, s * EY - 15, EZ - 15, XF - W - 8.0, s * EY + 15, EZ + 15) for s in (1, -1)], mf.OpType.Add)
T(cams).export(f'{od}/egg-cams.stl')
print('ok', np.round(T(outer).bounds, 1).tolist())
