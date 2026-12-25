"""lymb pro + gryp D: pick a block, lift, turn it with the wrist, place it. Frames -> mp4.

ROSE_ARM=v10 ROSE_ARM_TOOL=nub ROSE_ARM_BARE=0 LYMB_CW=black python -P anim_gryp4.py WORK [--test] [--spp N] [--size WxH] [--fps F]
"""
import math, os, re, subprocess, sys
import numpy as np
from scipy.optimize import minimize
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import render_gryp3 as RG
ARM = RG.ARM
sys.path.insert(0, ARM); sys.path.insert(0, os.path.dirname(ARM))
sys.path.insert(0, os.path.join(HERE, '..', '..', 'shared', 'hand'))
import render_v10 as R
import rose_fork as F
import gryp3 as G
import gryp4

a = sys.argv[1:]
WORK = os.path.abspath(a[0]); os.makedirs(WORK, exist_ok=True)
SPP = int(a[a.index('--spp') + 1]) if '--spp' in a else 32
SIZE = a[a.index('--size') + 1] if '--size' in a else '1280x800'
FPS = int(a[a.index('--fps') + 1]) if '--fps' in a else 12
AT = np.array(RG.AT)
Rc = ((0.0, 0.0, -1.0), (0.0, 1.0, 0.0), (1.0, 0.0, 0.0))
BLK = 0.040                     # block edge, m
G0 = gryp4.Gryp4('gryp', 0, detail=False)
ZOFF = -G0.seat() - 6.0
ZTIP = G0.ZF0 - 6.0             # jaw tip, gryp coords (mm)
CLR = 3.0                       # jaw tips stay this far above the table at the grasp (mm)
ZG = ZTIP + BLK * 1e3 / 2 - CLR  # grasp point = block centre (20 mm up); the tips are then CLR above the table
JOINTS = ['J1_yaw', 'J2_sho_pitch', 'J4_elbow', 'J6_wrist_pitch']


def tool_frame(qd):
    q = {k: math.radians(v) for k, v in qd.items()}
    Rt, tt = F.fk(q)['tool']
    Rw = F.mm_(Rt, Rc)
    tw = F.add(F.add(F.mv(Rt, F.sub((F.stations()['xt'], 0.0, F.Z_SH), F.ORIGIN['tool'])), tt), tuple(AT))
    return np.array(Rw), np.array(tw)


def grasp(qd):
    Rw, tw = tool_frame(qd)
    return tw + Rw @ np.array([0, 0, (ZOFF + ZG) * 1e-3]), Rw


def ik(p, roll, seed):
    def cost(x):
        qd = dict(zip(JOINTS, x)); qd.update(J3_upper_roll=0.0, J5_fore_roll=0.0, J7_tool_roll=roll)
        g, Rw = grasp(qd)
        down = Rw @ np.array([0, 0, 1.0])          # gryp +z (towards the chuk) must point up: jaws down
        return 1e4 * np.sum((g - p) ** 2) + 50.0 * np.sum((down - [0, 0, 1]) ** 2)
    r = minimize(cost, seed, method='Nelder-Mead', options=dict(maxiter=6000, xatol=1e-3, fatol=1e-9))
    qd = dict(zip(JOINTS, r.x)); qd.update(J3_upper_roll=0.0, J5_fore_roll=0.0, J7_tool_roll=roll)
    err = np.linalg.norm(grasp(qd)[0] - p) * 1e3
    return qd, err


A = np.array([0.34, -0.16, BLK / 2])
B = np.array([0.30, 0.20, BLK / 2])
UP = np.array([0, 0, 0.10])
seed = [-25, -50, 100, -45]
KEYS = []   # (t, q, opening mm, block state: 'A' | 'held' | 'B')
qh = dict(J1_yaw=-25, J2_sho_pitch=-60, J3_upper_roll=0, J4_elbow=110, J5_fore_roll=0, J6_wrist_pitch=-30, J7_tool_roll=90)
q_aU, e1 = ik(A + UP, 90, seed)
q_a, e2 = ik(A, 90, list(q_aU[j] for j in JOINTS))
q_bU, e3 = ik(B + UP, 0, list(q_aU[j] for j in JOINTS))
q_b, e4 = ik(B, 0, list(q_bU[j] for j in JOINTS))
print('ik error mm', [round(float(e), 2) for e in (e1, e2, e3, e4)],
      'tilt deg', [round(math.degrees(math.acos(min(1.0, (grasp(q)[1] @ np.array([0, 0, 1.0]))[2]))), 1) for q in (q_aU, q_a, q_bU, q_b)], flush=True)
OPEN, SHUT = 80.0, BLK * 1e3          # pads touch the block, no squeeze-through
KEYS = [(0.0, qh, 30, 'A'), (1.2, q_aU, OPEN, 'A'), (2.0, q_a, OPEN, 'A'), (2.5, q_a, SHUT, 'A'), (2.6, q_a, SHUT, 'held'),
        (3.4, q_aU, SHUT, 'held'), (4.8, q_bU, SHUT, 'held'), (5.6, q_b, SHUT, 'held'), (5.7, q_b, SHUT, 'B'),
        (6.2, q_b, OPEN, 'B'), (7.0, q_bU, OPEN, 'B'), (8.4, qh, 30, 'B')]


def at(t):
    for (t0, q0, o0, s0), (t1, q1, o1, s1) in zip(KEYS, KEYS[1:]):
        if t0 <= t <= t1:
            s = (t - t0) / (t1 - t0) if t1 > t0 else 1.0
            s = s * s * (3 - 2 * s)
            return {j: q0[j] + (q1[j] - q0[j]) * s for j in q0}, o0 + (o1 - o0) * s, s0
    t1, q1, o1, s1 = KEYS[-1]
    return dict(q1), o1, s1


def block_loon(state, qd):
    e = BLK * 1e3
    if state == 'held':
        p, Rw = grasp(qd)
        c = p * 1e3
        body = '[translate %.3f %.3f %.3f [cube %g %g %g]]' % (-e / 2, -e / 2, -e / 2, e, e, e)
        return '[let blk %s]\n[root blk "g_warm"]\n' % _place_mm(Rw, c, body)
    c = (A if state == 'A' else B) * 1e3
    rot = 0 if state == 'A' else 90
    return '[let blk [translate %.3f %.3f %.3f [rotate 0 0 %g [translate %g %g %g [cube %g %g %g]]]]]\n[root blk "g_warm"]\n' % (
        c[0], c[1], c[2], rot, -e / 2, -e / 2, -e / 2, e, e, e)


def _place_mm(Rw, c, body):
    # rotation matrix -> XYZ euler (loon [rotate rx ry rz] = Rz Ry Rx, degrees)
    Rm = np.array(Rw)
    ry = math.degrees(math.asin(-Rm[2, 0]))
    rx = math.degrees(math.atan2(Rm[2, 1], Rm[2, 2]))
    rz = math.degrees(math.atan2(Rm[1, 0], Rm[0, 0]))
    return '[translate %.3f %.3f %.3f [rotate %.4f %.4f %.4f %s]]' % (c[0], c[1], c[2], rx, ry, rz, body)


def frame(i):
    png = os.path.join(WORK, 'f%04d.png' % i)
    if os.path.exists(png):
        return png
    t = i / FPS
    qd, opening, state = at(t)
    sub = os.path.join(WORK, 'p%04d' % i); os.makedirs(sub, exist_ok=True)
    arm = R.arm({}, q=qd, at=list(AT), prefix='l', outdir=sub, skin=True, tag='an', skip=[['tool', 'sheet'], ['tool', 'nub']])
    Rw, tw = tool_frame(qd)
    g = gryp4.Gryp4('gryp', opening, detail=False)
    L, roots = [], []
    for nm, body, mat in RG.chuk_parts('rs00'):
        L.append('[let c_%s %s]' % (nm, F.place_loon(Rw.tolist(), tuple(tw), body)))
        roots.append('[root c_%s "%s"]' % (nm, {'alu': 'g_drum', 'steel': 'g_steel', 'pcb': 'g_pom'}[mat]))
    zoff = -g.seat() - 6.0
    tool = G.MATS + '\n'.join(L + roots) + '\n' + g.loon(sub, tag='an', R=Rw, t=tw * 1e3 + Rw @ np.array([0, 0, zoff]), skip=('chuk_tool_plate',),
                                                       place=lambda b: F.place_loon(Rw.tolist(), tuple(tw), '[translate 0 0 %.3f %s]' % (zoff, b)))
    desk = '[let dk [translate -190 -310 -30 [cube 820 540 30]]]\n[root dk "desk"]\n'
    anchors = '[let a0 [translate -450 -450 -40 [sphere 1.5]]]\n[let a1 [translate 700 450 700 [sphere 1.5]]]\n[root a0 "desk"]\n[root a1 "desk"]\n'
    src = R.photo(F.MATERIALS + '\n' + arm) + R.skin_mats() + R.DESK_MATS + tool + desk + anchors + block_loon(state, qd)
    src = re.sub(r'\[material "accent" [^\]]*\]', '[material "accent" %s 0.0 0.35]' % RG.WARM, src)
    fn = os.path.join(sub, 'f.loon'); open(fn, 'w').write(src)
    cmd = [RG.RENDER, fn, '--photoreal', '--spp', str(SPP), '--backdrop', 'cyc', '--tonemap', 'neutral', '--vignette', '0.15',
           '--edge-radius', '0.4', '--azimuth=-50', '--elevation=20', '--size', SIZE, '--fill', '0.92', '--seed', '7', '-o', png]
    for _ in (1, 2):
        try:
            subprocess.run(cmd, timeout=540, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        except subprocess.TimeoutExpired:
            pass
        if os.path.exists(png):
            break
    return png


def tip_z(qd):
    Rw, tw = tool_frame(qd)
    return min((tw + Rw @ np.array([sx * 0.04, 0, (ZOFF + ZTIP) * 1e-3]))[2] for sx in (-1, 0, 1)) * 1e3


if __name__ == '__main__':
    n = int(KEYS[-1][0] * FPS) + 1
    zs = [tip_z(at(i / FPS)[0]) for i in range(n)]
    print('lowest jaw tip above the table: %.1f mm (frame %d)' % (min(zs), int(np.argmin(zs))), flush=True)
    if min(zs) < 1.0:
        raise SystemExit('jaws reach the table')
    idx = [int(x) for x in a[a.index('--frames') + 1].split(',')] if '--frames' in a else range(n)
    w, k = (int(os.environ.get('W', 0)), int(os.environ.get('K', 1)))
    for i in idx:
        if i % k == w:
            print(frame(i), flush=True)
