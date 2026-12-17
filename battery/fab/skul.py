"""skul head pack (3S1P Molicel P50B) fab files: nickel DXF + a printed glue/weld jig.
    python3 battery/fab/skul.py   -> fab/skul/strips.dxf, fab/skul/jig.stl
Cells lie flat side by side, touching (21.0 pitch), along x; alternating polarity; no holder (no room).
"""
import os, numpy as np, trimesh, ezdxf
from manifold3d import Manifold
HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'skul')
D, L, NI_W = 21.0, 70.0, 8.0
doc = ezdxf.new(); m = doc.modelspace()
for lay in ('END_A', 'END_B', 'NOTE'):
    doc.layers.add(lay)
def rect(x0, y0, x1, y1, lay):
    m.add_lwpolyline([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], close=True, dxfattribs={'layer': lay})
# end A (+x end): link c1+ -> c2-, and the B+ tab on c3+ ; y = cell centres 0, 21, 42 ; z flat view uses y only
rect(-NI_W / 2, -NI_W / 2, NI_W / 2, 21 + NI_W / 2, 'END_A'); rect(NI_W / 2, 21 / 2 - 2, NI_W / 2 + 8, 21 / 2 + 2, 'END_A')        # N1 link + sense tab
rect(-NI_W / 2, 42 - NI_W / 2, NI_W / 2, 42 + NI_W / 2 + 10, 'END_A')                                                         # B+ tab (lead + fuse side)
# end B (-x end), drawn offset 40 mm: link c2+ -> c3-, and B- tab on c1-
o = 40.0
rect(o - NI_W / 2, 21 - NI_W / 2, o + NI_W / 2, 42 + NI_W / 2, 'END_B'); rect(o + NI_W / 2, 31.5 - 2, o + NI_W / 2 + 8, 31.5 + 2, 'END_B')
rect(o - NI_W / 2, -NI_W / 2 - 10, o + NI_W / 2, NI_W / 2, 'END_B')
for t, x, y in (('A: N1 c1+/c2-, B+ c3', 0, -12), ('B: N2 c2+/c3-, B- c1', o, -24)):
    m.add_text(t, dxfattribs={'layer': 'NOTE', 'height': 2.5}).set_placement((x - 10, y))
doc.saveas(os.path.join(HERE, 'strips.dxf'))
# jig: a 3 mm floor + 3 walls holding 3 cells at 21.0 pitch (63.4 inner) while the glue sets and during welding
inner_w, inner_l, wall = 63.4, 70.4, 4.0
outer = Manifold.cube([inner_l + 2 * wall, inner_w + 2 * wall, 14.0])
pocket = Manifold.cube([inner_l, inner_w, 14.0]).translate([wall, wall, 3.0])
ends = Manifold.cube([inner_l + 2 * wall + 2, inner_w - 12, 14.0]).translate([-1, wall + 6, 3.0])    # open ends for the welder
jig = outer - pocket - ends
mm = jig.to_mesh(); trimesh.Trimesh(np.asarray(mm.vert_properties)[:, :3], np.asarray(mm.tri_verts)).export(os.path.join(HERE, 'jig.stl'))
print('ok', jig.volume() / 1000)
