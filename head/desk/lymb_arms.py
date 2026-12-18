#!/usr/bin/env python3
"""Latest lymb arms (rose origin/main a2ccd6d, arm/rose_fork.py) on the rose body renders, after arm/rose_arms.py:
the body's own arms are stripped (skul_rose.sh) and a lymb is mounted at each shoulder, yaw axis forward, J2 on
the shoulder-pitch axis. mini body -> ROSE_ARM=lymb-mini, full -> ROSE_ARM=v10 (Pro). Shoulder faces measured with
vcad eval-json (world mm): mini y 138 z 774, full y 190 z 1410, x ~5.
usage: ARMSRC=<rose checkout at a2ccd6d>/arm lymb_arms.py mini|full out.loon"""
import math, os, sys
body, out = sys.argv[1], sys.argv[2]
os.environ['ROSE_ARM'] = {'mini': 'lymb-mini', 'full': 'v10'}[body]
os.environ.setdefault('LYMB_CW', 'black')
sys.path.insert(0, os.environ['ARMSRC'])
import rose_fork as F
import skin_v10 as S
SX, SY, SZ = {'mini': (0.005, 0.138, 0.774), 'full': (0.007, 0.190, 1.410)}[body]
POSE = dict(J1_yaw=6, J2_sho_pitch=-8, J3_upper_roll=0, J4_elbow=-25, J6_wrist_pitch=-10, J7_tool_roll=0)   # relaxed
L = ['\n'.join(l for l in F.MATERIALS.splitlines() if '"actuator"' not in l), S.SKIN_MATS]
for side in 'LR':
    s = 1 if side == 'L' else -1
    ex, ez = (0.0, 0.0, -1.0), (1.0, 0.0, 0.0)
    ey = F.cross(ez, ex)
    R0 = tuple(tuple(c[i] for c in (ex, ey, ez)) for i in range(3))
    at = F.sub((SX, s * SY, SZ), F.mv(R0, (0.0, 0.0, F.Z_SH)))
    q = {k: math.radians(v * (s if k in ('J1_yaw',) else 1)) for k, v in POSE.items()}
    L.append(S.frag(q, at=at, R0=R0, prefix=side.lower() + 'a', outdir=os.path.dirname(os.path.abspath(out)),
                    skin=True, skip={'base'}, stl_tag='skin-%s-%s' % (body, side)))   # skinned (LYMB_ID tube), no foot
open(out, 'w').write('\n'.join(L) + '\n'); print(out)
