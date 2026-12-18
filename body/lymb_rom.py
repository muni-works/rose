"""rose (full) with two Lymb Pros: each arm joint swept alone from the rest pose, both sides, against the body and the
other arm. Run from body/:  python lymb_rom.py

The arm's own self-collision and combined-pose limits are the arm model's (arm/soft_limits.py); this is the body's
side: does a link hit the torso, head, pelvis, legs or the other arm. Arm parts are taken as the convex hull of each
skin shell (conservative). A hit = overlap with the body grown more than 0.5 cc over the rest pose."""
import sys
import numpy as np
import trimesh
from manifold3d import Manifold, Mesh
import k1_structure as KS

KS.use('full')
import k1_design as KD
import lymb_arms as LA

sys.path.insert(0, LA.ARM)
STEP = 10
RANGES = {'J1_yaw': (-180, 180), 'J2_sho_pitch': (-130, 10), 'J3_upper_roll': (-180, 180),       # arm/soft_limits.py RANGES + BODY_RANGES
          'J4_elbow': (-110, 110), 'J6_wrist_pitch': (-100, 100), 'J7_tool_roll': (-180, 180)}
ORDER = ['base', 'turret', 'upper', 'upperd', 'fore', 'yoke', 'wrist', 'tool']
JOINT_LINK = {'J1_yaw': 'turret', 'J2_sho_pitch': 'upper', 'J3_upper_roll': 'upperd', 'J4_elbow': 'fore', 'J6_wrist_pitch': 'wrist', 'J7_tool_roll': 'tool'}
toM = lambda m: Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))


def hulls(d, W, links=None):
    out = []
    for nm, link, V, F in d['local']:
        if links and link not in links:
            continue
        R, t = W[link]
        out.append((nm, link, trimesh.convex.convex_hull(np.asarray(V) @ R.T + t)))
    return out


def main():
    J, M = KS.world()
    D = KD.design(); C = KD.structure(D)
    body = [(n, m) for n, m in D + C if not n.startswith('lymb-')]
    solids = [(n, toM(m)) for n, m in body]
    solids = [(n, s) for n, s in solids if s.volume() > 0]
    rest = LA.POSES['rest']
    plan = {1: [], -1: []}
    for s in (1, -1):
        for j, (lo, hi) in RANGES.items():
            for a in range(lo, hi + 1, STEP):
                plan[s].append((j, a, dict(rest[s], **{j: a})))
    B = LA.build(J, 'rest', fk={s: [dict(rest[s])] + [q for _, _, q in plan[s]] for s in (1, -1)})
    ok = True
    for s, t in ((1, 'l'), (-1, 'r')):
        d, o = B[t], B['r' if t == 'l' else 'l']
        other = [(nm + '.' + ('r' if t == 'l' else 'l') + 'a', toM(h)) for nm, _, h in hulls(o, o['fk'][0])]
        env = solids + other

        def overlap(W, links):
            tot, worst = 0.0, (0.0, None)
            for nm, link, h in hulls(d, W, links):
                A = toM(h); lo_, hi_ = h.bounds
                for n, Sd in env:
                    bb = Sd.bounding_box()
                    if any(hi_[k] < bb[k] or bb[3 + k] < lo_[k] for k in range(3)):
                        continue
                    v = (A ^ Sd).volume() / 1e3
                    tot += v
                    if v > worst[0]:
                        worst = (v, '%s x %s' % (nm, n))
            return tot, worst[1]
        print('%s arm' % ('left' if s > 0 else 'right'))
        i = 1
        for j, (lo, hi) in RANGES.items():
            links = ORDER[ORDER.index(JOINT_LINK[j]):]
            base, _ = overlap(d['fk'][0], links)
            hits = []
            for a in range(lo, hi + 1, STEP):
                v, w = overlap(d['fk'][i], links); i += 1
                if v > base + 0.5:
                    hits.append((a, v - base, w))
            r0 = rest[s].get(j, 0)
            neg = max([a for a, _, _ in hits if a < r0], default=None)
            pos = min([a for a, _, _ in hits if a > r0], default=None)
            free = (lo if neg is None else neg + STEP, hi if pos is None else pos - STEP)
            full = free == (lo, hi)
            ok &= full or j in ('J1_yaw', 'J2_sho_pitch', 'J4_elbow')
            first = '; '.join('%+d deg: %s (%.0f cc)' % (h[0], h[2], h[1]) for h in ([h for h in hits if h[0] == neg] + [h for h in hits if h[0] == pos]))
            print('  %-15s soft %5d..%4d  free from rest (%+d) %5d..%4d  %s' % (j, lo, hi, r0, free[0], free[1], 'clear' if full else 'first hits ' + first))
    return ok


if __name__ == '__main__':
    main()
