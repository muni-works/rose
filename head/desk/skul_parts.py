#!/usr/bin/env python3
"""skul v2 internals as real-shaped meshes in the head frame (x fwd, y left, z up):
- nogn: KiCad VRML export -> wrl2stl.py, placed vertical in the mid-plane (x=-52+u, z=96-v, module side +y)
- smart pack (hart rev C, bay b 72x66x26): 3x P50B 21700 along x stacked in z, nickel ends, pack PCB over the cells
- display: Waveshare 3.4in round 800x800 (SKU 27478): round glass + round module + driver board, HDMI out the side
usage: skul_parts.py <nogn.wrl> <outdir>"""
import sys, os, glob, subprocess, numpy as np, trimesh

HERE = os.path.dirname(os.path.abspath(__file__))
src, od = sys.argv[1], sys.argv[2]; os.makedirs(od, exist_ok=True)

# nogn: VRML (centred, mm, z = top normal) -> head frame
tmp = os.path.join(od, "_nogn"); subprocess.run([sys.executable, f"{HERE}/wrl2stl.py", src, tmp], check=True, capture_output=True)
for f in glob.glob(f"{tmp}/*.stl"):
    m = trimesh.load(f); v = m.vertices
    m.vertices = np.c_[v[:, 0] - 9.5, v[:, 2] - 1.6, v[:, 1] + 68.0]       # u0 -> x -52 ; board top face -> y 0 ; v28 -> z 68
    m.export(f"{od}/nogn-{os.path.basename(f)}")

def cyl(r, h, axis, c):
    m = trimesh.creation.cylinder(r, h, sections=64)
    if axis == "x": m.apply_transform(trimesh.transformations.rotation_matrix(np.pi / 2, [0, 1, 0]))
    m.apply_translation(c); return m
def box(a, b):
    a, b = np.array(a, float), np.array(b, float); m = trimesh.creation.box(b - a); m.apply_translation((a + b) / 2); return m
cat = trimesh.util.concatenate

# pack: cells x -44..26 (70), y centre -36.5, z centres 57, 79, 101 (21 pitch inside 46..112)
cells = [cyl(10.5, 70.0, "x", [-9.0, -36.5, z]) for z in (57.0, 79.0, 101.0)]
cat(cells).export(f"{od}/pack-cells.stl")
cat([box([x, -44.5, 48.0], [x + 0.3, -28.5, 110.0]) for x in (-44.6, 26.3)]).export(f"{od}/pack-nickel.stl")
cat([box([-12.0, -25.6, 47.0], [8.0, -24.0, 113.0]),                       # pack PCB 66x20 over the cells (charger, gauge, BQ)
     box([-25.0, -25.4, 46.0], [-12.5, -21.0, 52.0])]).export(f"{od}/pack-pcb.stl")   # XT30PW lead exit at -z
# display: glass front at x 56, centre y 0, z 81.5
zc = 81.5
cyl(46.0, 1.6, "x", [55.2, 0.0, zc]).export(f"{od}/disp-glass.stl")
cat([cyl(47.5, 6.0, "x", [51.4, 0.0, zc]),                                    # LCD cell + metal back
     box([39.5, -30.0, zc - 30.0], [48.4, 30.0, zc + 30.0])]).export(f"{od}/disp-body.stl")   # driver board + HDMI stack
box([39.5, 30.0, zc - 8.0], [47.0, 45.0, zc + 8.0]).export(f"{od}/disp-hdmi.stl")
print("ok", sorted(os.listdir(od)))
