"""frog interference: every leg part against every body part, and front against rear legs on each side, at stance,
across a +/-30 deg thigh stride, and with every leg rolled +/-15 deg about its ab/ad axis (both directions per
leg; at 20 deg the inner thigh plate touches the skin on one side of two legs, so ab/ad is +/-15 deg). Not swept:
knee fold (fixed at stance) and combined poses. Volumes of intersection, mm^3 (0 = clear).
  uv run ... python frog/clash.py"""
import itertools
import os
import sys
import numpy as np
import trimesh
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import frog as F            # noqa: E402
import quad as Q            # noqa: E402
from manifold3d import Manifold, Mesh   # noqa: E402


def man(m):
    return Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))


def run(dth, dab=0.0):
    th_t, rel = Q.stance(F.HH, F.LT, F.LS)
    parts = Q.inline_parts(th_t + dth, rel, LT=F.LT, LS=F.LS, mot=F.MOT, ab_mot=F.AB)
    g = F.layout()
    b, _ = F.body(g)
    legs = F.legs(g, parts)
    if dab:
        for n, (m, mat) in list(legs.items()):
            sgn = 1 if n.endswith('l') else -1             # tags fl, fr, rl, rr: last letter is the side
            R = trimesh.transformations.rotation_matrix(np.radians(-sgn * dab), [1, 0, 0], [0, sgn * g['ya'], F.HH])
            legs[n] = (m.copy().apply_transform(R), mat)
    body = {n: man(m.copy().apply_translation([0, 0, F.HH])) for n, (m, _) in b.items() if n not in ('battery', 'brake') and not n.startswith('nerv')}
    worst = []
    for ln, (lm, _) in legs.items():
        if ln.split('.')[0].endswith('-abad') or ln.startswith('yoke'):
            continue                                   # ab/ad output bolts to the wall: contact by design
        L_ = man(lm)
        for bn, B in body.items():
            v = (L_ ^ B).volume()
            if v > 1.0:
                worst.append((ln, bn, round(v)))
    for side in ('l', 'r'):
        fr = [man(m) for n, (m, _) in legs.items() if n.endswith('.f' + side)]
        rr = [man(m) for n, (m, _) in legs.items() if n.endswith('.r' + side)]
        for a, c in itertools.product(fr, rr):
            v = (a ^ c).volume()
            if v > 1.0:
                worst.append((f'front-{side}', f'rear-{side}', round(v)))
    return worst


if __name__ == '__main__':
    bad = 0
    for d, ab in ((-30.0, 0.0), (0.0, 0.0), (30.0, 0.0), (0.0, 15.0), (0.0, -15.0), (30.0, 15.0), (30.0, -15.0), (-30.0, 15.0), (-30.0, -15.0)):
        w = run(d, ab)
        bad += len(w)
        print(f'thigh {d:+.0f} deg, ab/ad {ab:+.0f} deg about stance:', 'clear' if not w else w[:8])
    sys.exit(1 if bad else 0)
