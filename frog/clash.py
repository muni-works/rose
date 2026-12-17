"""frog v2 interference, per variant: every leg part against every body part, front vs rear legs on each side,
and left vs right legs (the knee motors meet near the centre line). Swept: thigh +/-35 deg about stance, knee
between its hard stops, ab/ad +/-15 deg (+ = foot out), combined at the corners (ab/ad +/-10 at full back-swing: at +/-15 there the inner thigh plate touches the wall or skin). Intersection volume mm^3 (0 = clear).
  uv run ... python frog/clash.py [mini|pro|max]"""
import itertools
import os
import sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import frog as F            # noqa: E402
from manifold3d import Manifold, Mesh   # noqa: E402

SKIP_BODY = ('battery', 'nerv')            # inside the frame


def man(m):
    return Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))


def run(g, body, dth=0.0, dkq=0.0, dab=0.0):
    legs = F.legs(g, dth, dab, dkq)
    bad = []
    for ln, (lm, _) in legs.items():
        n = ln.split('.')[0]
        if n.endswith('-abad') or n == 'yoke-base':
            continue                                  # bolted to the body / ab/ad output by design
        Lm = man(lm)
        for bn, B in body.items():
            v = (Lm ^ B).volume()
            if v > 1.0:
                bad.append((ln, bn, round(v)))
    tags = {t: [man(m) for n, (m, _) in legs.items() if n.endswith('.' + t)] for t in ('fl', 'fr', 'rl', 'rr')}
    for a, b in (('fl', 'rl'), ('fr', 'rr'), ('fl', 'fr'), ('rl', 'rr')):
        for x, y in itertools.product(tags[a], tags[b]):
            v = (x ^ y).volume()
            if v > 1.0:
                bad.append((a, b, round(v)))
                break
    return bad


def main(v):
    g = F.layout(v)
    b, _, _ = F.body(g)
    body = {n: man(m) for n, (m, _) in b.items() if not n.startswith(SKIP_BODY)}
    th, kq = g['th'], g['kq']
    cb = 5 if v == 'max' else 10                                      # ab/ad limit at full back-swing (controller)
    lo, hi = g['leg'].stop_lo, g['leg'].stop_hi
    poses = [(0, 0, 0), (35, 0, 0), (-35, 0, 0), (0, lo - kq, 0), (0, hi - kq, 0), (0, 0, 15), (0, 0, -15),
             (35, 0, 15), (35, 0, -15), (-35, 0, cb), (-35, 0, -cb), (0, lo - kq, -15), (0, lo - kq, 15)]
    nbad = 0
    for p in poses:
        w = run(g, body, *p)
        nbad += len(w)
        print(f'{v}: thigh {p[0]:+.0f}, knee {kq + p[1]:.0f}, ab/ad {p[2]:+.0f}:', 'clear' if not w else w[:6])
    return nbad


if __name__ == '__main__':
    sys.exit(1 if sum(main(v) for v in (sys.argv[1:] or ['pro'])) else 0)
