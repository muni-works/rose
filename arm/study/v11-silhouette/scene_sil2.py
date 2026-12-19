import os, sys
ARM = os.path.expanduser('~/Developer/rose/.claude/worktrees/lymb-mini/arm')
sys.path.insert(0, ARM); sys.path.insert(0, os.path.dirname(ARM))
os.environ.setdefault('ROSE_ARM', 'v10')
import render_v10 as R, rose_fork as F
work = os.path.abspath(sys.argv[1]); os.makedirs(work, exist_ok=True)
pre, bare, j3 = sys.argv[2], sys.argv[3] == 'bare', float(sys.argv[4])
env = dict(kv.split('=', 1) for kv in sys.argv[5:])
q = dict(J1_yaw=0, J2_sho_pitch=0, J3_upper_roll=j3, J4_elbow=0, J6_wrist_pitch=0, J7_tool_roll=0)
base = {'ROSE_ARM_BARE': '1' if bare else '0', 'ROSE_ARM_TOOL': 'nub', 'LYMB_SKIN': 'plastic', 'ROSE_ARM_PEDESTAL': '0'}
L = [R.arm(dict(base, **env), q=q, at=[0, 0, 0], prefix=pre, outdir=work, skin=not bare, tag='sil2-' + pre, skip=[['base', 'base']])]
mk = '[let mk1 [translate -160 -2 -200 [cube 2 2 2]]]\n[root mk1 "skin"]\n[let mk2 [translate 760 -2 460 [cube 2 2 2]]]\n[root mk2 "skin"]\n'
fn = os.path.join(work, pre + '.loon')
open(fn, 'w').write(F.MATERIALS + '\n' + '\n'.join(L) + R.skin_mats() + mk)
print(fn)
