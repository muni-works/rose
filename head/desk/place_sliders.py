"""Writes the shutter sliders placed in their tracks (open / closed) as STLs for desk_render.sh. Render-only."""
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import node_print as n
from node_skull import FACE
out = sys.argv[1]
s = n.shutter_slider()
L = n.SH_L - 2 * n.SH_CL
for state, centre in (('closed', n.STEREO_Y), ('open', n.SH_IN + L / 2)):
    for sy in (1, -1):
        y0 = sy * centre - L / 2
        # slider frame: x' depth from the face (0 = face), y' across the dovetail, z' along its length
        m = s.transform(np.array([[-1, 0, 0, FACE], [0, 0, 1, y0], [0, 1, 0, n.STEREO_Z]], float))
        n.OUT = out
        n.export('slider-%s-%s' % (state, 'l' if sy > 0 else 'r'), m)
