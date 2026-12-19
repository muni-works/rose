"""rose's arms are two Lymb Pros (arm/rose_fork.py at ROSE_ARM=v10, kit frame, nub tool), Cam 2026-12-18.

The body build (variant key arms='lymb', full only) drops its own arm parts and places the arm model's here:
  parts(J, pose)   [(name.la / name.ra, trimesh)] in the body frame, mm: the skin shells, link by link, plus hulls of
                   the J1 can ('lymb-j1', without its foot plate) and of the nub ('lymb-tool')
  loon(J, pose)    the posed arms as a loon fragment (structure + skin STLs), for vcad_export
  masses(J, pose)  [(side, link, kg, centre of mass in the body frame mm)], from arm/fork_checks.masses()

rose_fork reads its configuration from the environment at import and works in metres, so the arm is built by a child
process (as arm/render_v10.py does) and cached under body/.lymb/. The placement is render_v10.scene_body2's: J1 on the
body's shoulder-pitch axis, its output face flush on the flank, its foot plate on the torso side plate (full and mini alike).
"""
import hashlib
import json
import math
import os
import pickle
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ARM = os.path.join(HERE, '..', 'arm')
CACHE = os.path.join(HERE, '.lymb')
# the arm per body (k1_structure VARIANTS[...]['arms']): its rose_fork environment, and the flank J1's face lands on.
#   lymb       full: the Lymb Pro. J1 bolts straight to the torso side plate (Cam 2026-12-18: shoulders in): flank =
#              plate + J1 = 145.6, was 186.6 on the desk pedestal's 41 mm adapter tube. Shoulders 33 % of height, was 38.
#   lymb-mini  mini: the lymb mini. No adapter: J1 (EL05) bolts to the torso side plate through its plate, where the
#              body's own RS00 shoulder-pitch motor sat, and the chest's flank comes in to J1's face (flank(J)).
ARMS = {'lymb': dict(env={'ROSE_ARM': 'v10'}, flank=None),
        'lymb-mini': dict(env={'ROSE_ARM': 'lymb-mini-body'}, flank=None, bare_j1=True)}
# lymb-mini-body (arm b342e34, Cam 2026-12-18): the mini's body arm. No wrist pitch (J6 bolted, its drum and yoke gone),
# J2 -> J4 175, J4 -> nub face 186: 361 mm, the full rose's arm-to-height ratio. The desk lymb mini (471 mm) hung to the knee.
# lymb mini on a body: J1 is an RS03, not the desk arm's EL05. On a desk J1 is a yaw and carries no gravity load; on
# rose it is the shoulder pitch and carries the whole arm: 5.8 N.m straight out, empty. EL05 1.1 N.m continuous, one
# RS02 4.4, RS03 12.5 (arm session, 2026-12-18).
# bare_j1: the mini's chest is only 120 mm deep at the shoulder, so the chest corner itself houses the RS03 (Ø107): the
# arm's own fixed drum skin over J1 (Ø128) is left off.
COMMON = {'ROSE_ARM_TOOL': 'nub', 'ROSE_ARM_BARE': '0', 'ROSE_ARM_PEDESTAL': '0'}


def _env():
    import k1_structure as KS
    return dict(COMMON, **ARMS[KS.V['arms']]['env'])


def _plate(J):
    import k1_structure as KS
    return abs(KS.upper_layout(J, 'Left')['sp'][0][1]) - KS.ARM()['L'] / 2 - KS.G   # the torso side plate's outer face


def flank(J):
    """|y| of J1's output face = the chest's flank at shoulder height."""
    import k1_structure as KS
    f = ARMS[KS.V['arms']]['flank']
    return f if f else _plate(J) + _stack()
# per side (+1 left, -1 right). J1 = shoulder pitch (- = forward on the left), J2 = roll, J3 = upper-arm roll
POSES = {
    'zero': {1: {}, -1: {}},
    'rest': {1: dict(J1_yaw=-8, J2_sho_pitch=-4, J3_upper_roll=90, J4_elbow=-25, J6_wrist_pitch=-10),
             -1: dict(J1_yaw=8, J2_sho_pitch=-4, J3_upper_roll=-90, J4_elbow=-25, J6_wrist_pitch=-10)},
    'reach': {1: dict(J1_yaw=-75, J2_sho_pitch=-4, J3_upper_roll=90, J4_elbow=-15, J6_wrist_pitch=-10),
              -1: dict(J1_yaw=75, J2_sho_pitch=-4, J3_upper_roll=-90, J4_elbow=-15, J6_wrist_pitch=-10)},
    'carry': {1: dict(J1_yaw=-20, J2_sho_pitch=-6, J3_upper_roll=90, J4_elbow=-95, J6_wrist_pitch=0),
              -1: dict(J1_yaw=20, J2_sho_pitch=-6, J3_upper_roll=-90, J4_elbow=-95, J6_wrist_pitch=0)},
}


def body_R0(s):
    """arm frame -> body: J1 axis (arm z) lateral out, the upper arm (arm x) hanging down, J2 axis (arm y) fore-aft."""
    ex, ez = (0.0, 0.0, -1.0), (0.0, float(s), 0.0)
    ey = (ez[1] * ex[2] - ez[2] * ex[1], ez[2] * ex[0] - ez[0] * ex[2], ez[0] * ex[1] - ez[1] * ex[0])
    return [[ex[i], ey[i], ez[i]] for i in range(3)]


# ---------------------------------------------------------------- child (arm environment)
def child(spec):
    sys.path.insert(0, ARM)
    import numpy as np
    import trimesh
    import rose_fork as F
    import skin_v10 as S
    import fork_checks as FC
    s = spec['s']
    q = {k: math.radians(v) for k, v in spec['q'].items()}
    R0 = np.array(body_R0(s))
    at = np.array(spec['at'])                                             # m, body frame: the arm's origin
    T0 = F.fk(q)
    W = {k: (R0 @ np.array(Rk), R0 @ np.array(tk) + at) for k, (Rk, tk) in T0.items()}
    place = lambda link, V: np.asarray(V) @ W[link][0].T + W[link][1] * 1e3   # link-origin mm -> body mm
    meshes = []
    for nm, link, m, mat in S.skin_meshes():
        meshes.append(('lymb-' + nm, link, place(link, m.vertices), np.asarray(m.faces)))
    for nm, link, mats in (('j1', 'base', ('actuator',) if spec.get('bare_j1') else ('actuator', 'printed')), ('tool', 'tool', None)):   # J1 without its foot plate (on the side plate; checked by hand: r 85 x 6.35 at |y| 87, not in these hulls) (the chest adapter replaces it; not modelled)
        h = trimesh.convex.convex_hull(np.asarray(S.link_points(link, mats=mats)))
        meshes.append(('lymb-' + nm, link, place(link, h.vertices), np.asarray(h.faces)))
    local = [('lymb-' + nm, link, np.asarray(m.vertices), np.asarray(m.faces)) for nm, link, m, mat in S.skin_meshes()]
    local.append(('lymb-tool', 'tool', np.asarray(S.link_points('tool')), None))
    fks = []
    for qq in spec.get('fk', []):                                         # frames only, for sweeps: {link: (R, t mm)} per pose
        Tq = F.fk({k: math.radians(v) for k, v in qq.items()})
        fks.append({k: (R0 @ np.array(Rk), (R0 @ np.array(tk) + at) * 1e3) for k, (Rk, tk) in Tq.items()})
    frag = S.frag(q, at=tuple(at), R0=tuple(tuple(r) for r in R0.tolist()), prefix='b' + spec['t'], outdir=spec['stl'],
                  skin=True, skip={('base', 'base')} | ({('base', 'printed')} if spec.get('bare_j1') else set()), stl_tag='lymb-' + spec['t'])
    mass = []
    for link, kg, x in FC.masses():
        l = link if link in W else 'upper'                                # the harness: spread along the arm, booked at its x
        if link == 'harness':
            l = 'fore' if x > F.UPPER else 'upper'
        p = np.array(F.xf(T0, l, (x, 0.0, F.Z_SH)))
        mass.append((link, float(kg), (R0 @ p + at) * 1e3))
    # on the body the foot and the desk pedestal are not there: book what is left of 'base' at J1
    foot = sum(FC.masses()[i][1] for i, p in enumerate(F.build()) if p[0] == 'base' and p[1] == 'base')
    out = dict(foot_kg=float(foot), local=local, fk=fks, links=[l[0] for l in F.LINKS], meshes=meshes, loon=frag, mass=mass, mats=F.MATERIALS, skin_mats=S.SKIN_MATS,
               j1_L=F.J1M['L'] * 1e3, t_foot=F.T_FOOT * 1e3, ped_h=F.PED_H * 1e3,
               motors={k: [n for n in ('RS00', 'RS02', 'RS03', 'RS04', 'RS06', 'EDU05') if getattr(F, n, None) is getattr(F, k)][0]
                       for k in ('J1M', 'J2M', 'J3M', 'J4M', 'J6M', 'J7M')},
               rating={k: tuple(F.RATING[id(getattr(F, k))]) for k in ('J1M', 'J2M', 'J3M', 'J4M', 'J6M', 'J7M') if id(getattr(F, k)) in F.RATING},
               twin_j2=bool(F.TWIN_SH), flange=float(FC.flange_x()) * 1e3,
               j2=(R0 @ np.array(F.ORIGIN['upper']) + at) * 1e3, reach=float(F.W) * 1e3, upper=F.UPPER * 1e3)
    pickle.dump(out, open(spec['out'], 'wb'))


# ---------------------------------------------------------------- parent (body environment)
def _key():
    h = hashlib.md5()
    for fn in sorted(os.listdir(ARM)):
        if fn.endswith(('.py', '.json')):
            h.update(open(os.path.join(ARM, fn), 'rb').read())
    h.update(open(__file__, 'rb').read())
    return h.hexdigest()[:10]


_MEM = {}


def build(J, pose='rest', lift=0.0, fk=()):
    """{'l': child dict, 'r': child dict} for a pose (a name in POSES, or {1: q, -1: q} in degrees)."""
    import k1_structure as KS
    qs = POSES[pose] if isinstance(pose, str) else pose
    out = {}
    for side, s, t in (('Left', 1, 'l'), ('Right', -1, 'r')):
        P = KS.upper_layout(J, side)
        sp = P['sp'][0]
        plate = _plate(J)
        sig = hashlib.md5(json.dumps([_key(), KS.V['arms'], t, round(lift, 3), [sorted(q_.items()) for q_ in (fk[s] if fk else [])], sorted(qs[s].items()), [round(float(v), 3) for v in sp], round(plate, 3), round(flank(J), 3)]).encode()).hexdigest()[:12]
        if sig not in _MEM:
            os.makedirs(CACHE, exist_ok=True)
            fn = os.path.join(CACHE, 'arm-%s-%s.pkl' % (t, sig))
            if not os.path.exists(fn):
                # any spacer between the side plate and J1's foot (0 since 2026-12-18; flank = plate + stack)
                ped = flank(J) - plate - _stack()
                at = [sp[0] / 1e3, s * (plate + ped) / 1e3, (sp[2] + lift) / 1e3]
                spec = dict(bare_j1=bool(ARMS[KS.V['arms']].get('bare_j1')), s=s, t=t, q=qs[s], fk=list(fk[s]) if fk else [], at=at, out=fn, stl=os.path.join(CACHE, 'stl'))
                r = subprocess.run([sys.executable, os.path.abspath(__file__), '--child', json.dumps(spec)], capture_output=True, text=True,
                                   env=dict(os.environ, **_env(), ROSE_ARM_PED_H='%.5f' % (ped / 1e3), ROSE_ARM_SIDE=t))
                if r.returncode:
                    raise SystemExit(r.stderr[-3000:])
            _MEM[sig] = pickle.load(open(fn, 'rb'))
        out[t] = _MEM[sig]
    return out


def _stack():
    """foot plate + J1's length (mm): side plate to J1's output face."""
    import k1_structure as KS
    k = ('stack', KS.V['arms'])
    if k not in _MEM:
        code = ("import sys; sys.path.insert(0, %r); import rose_fork as F, rose_arm_geom as G; "
                "r = max((x * x + y * y) ** 0.5 for p in F.build() if p[0] == 'base' and p[1] in MATS for x, y, z in G.prim_points(p[:7], step=0.01)); "
                "print(F.T_FOOT * 1e3 + F.J1M['L'] * 1e3, r * 1e3)") % ARM
        code = code.replace('MATS', "('actuator',)" if ARMS[KS.V['arms']].get('bare_j1') else "('actuator', 'printed')")
        r = subprocess.run([sys.executable, '-c', code], capture_output=True, text=True, env=dict(os.environ, **_env()))
        if r.returncode:
            raise SystemExit(r.stderr[-3000:])
        _MEM[k] = tuple(float(v) for v in r.stdout.strip().splitlines()[-1].split())
    return _MEM[k][0]


def drum_r():
    """radius (mm) of what the chest corner and its bore have to clear: J1's fixed drum skin, or the bare can (bare_j1)."""
    import k1_structure as KS
    _stack()
    return _MEM[('stack', KS.V['arms'])][1]


def parts(J, pose='rest'):
    import trimesh
    out = []
    for t, d in build(J, pose).items():
        for nm, link, V, Fc in d['meshes']:
            out.append(('%s.%sa' % (nm, t), trimesh.Trimesh(V, Fc, process=False)))
    return out


def link_of(name):
    """the arm link a part rides on ('lymb-upper-b.la' -> its link), for the range-of-motion bodies."""
    return _LINKS.get(name.split('.')[0])


_LINKS = {}


def loon(J, pose='rest', lift=0.0, outdir=None):
    """(materials, fragment) for a scene: both arms posed in the body frame lifted by `lift` mm (soles on z = 0).
    The skin STLs are copied beside the scene (outdir) - the fragment imports them by bare file name."""
    import shutil
    sys.path.insert(0, ARM)
    import scenarios as SC
    B = build(J, pose, lift)
    frag = '\n'.join(B[t]['loon'] for t in 'lr')
    for a, b in SC.PHOTO_RENAME.items():
        frag = frag.replace(a, b)
    if outdir:
        import re
        for fn in set(re.findall(r'"(lymb-[^"]+\.stl)"', frag)):
            if not os.path.exists(os.path.join(outdir, fn)):
                shutil.copy(os.path.join(CACHE, 'stl', fn), os.path.join(outdir, fn))
    return SC.PHOTO_MATERIALS + B['l']['mats'] + '\n' + B['l']['skin_mats'], frag


def masses(J, pose='rest'):
    out = []
    for t, d in build(J, pose).items():
        for link, kg, p in d['mass']:
            out.append((t, link, kg, p))
    return out


if __name__ == '__main__':
    if sys.argv[1] == '--child':
        child(json.loads(sys.argv[2]))
