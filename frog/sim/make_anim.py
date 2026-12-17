"""frog pro jointed .loon (current CAD meshes, grouped per link) + vcad timeline from the phyz trajectory.
run from frog/sim after `cargo run --release` (writes out/traj.json) and frog/frog.py (writes ../out/pro/stl).
The base floats through a prismatic x/y/z + yaw/pitch/roll chain; joint states are degrees (mm for sliders)
measured from the CAD stance."""
import json, math, os

HERE = os.path.dirname(os.path.abspath(__file__))
STL = os.path.join(HERE, '..', 'out', 'pro', 'stl')
G = json.load(open(os.path.join(HERE, '..', 'out', 'pro', 'geometry.json')))
LOON = os.path.join(HERE, '..', 'out', 'pro', 'frog-pro.loon')
HX, YAB, YC, HZ, L = G['hip_x'], G['y_ab'], G['leg_plane'], G['hip_z'], G['LT']
TRAJ = json.load(open(os.path.join(HERE, 'out', 'traj.json')))
th0, kq0 = TRAJ['stance'][1], TRAJ['stance'][2]
KX, KZ = L * math.sin(th0), -L * math.cos(th0)                 # knee from hip at stance, mm

ABAD = {'yoke-f1', 'yoke-f2', 'yoke-base', 'yoke-brackets', 'rs06-hip', 'rs06-knee', 'cap-hip', 'cap-hip-ring', 'cap-knee'}
THIGH = {'thigh-outer', 'thigh-inner', 'spacers', 'knee-axle', 'thigh-cover', 'pushrod', 'rod-ends', 'pins', 'knee-crank'}
SHIN = {'shin', 'paw'}
LEGS = {'fl': (1, 1), 'fr': (1, -1), 'rl': (-1, 1), 'rr': (-1, -1)}

# materials + cortex head from the static loon
lines = open(LOON).read().splitlines()
mats = [l for l in lines if l.startswith('[material')]
use = [l for l in lines if l.startswith('[use')]
meshes = []                                                    # (stl, material)
cortex = []                                                    # (expr, material)
for l in lines:
    if l.startswith('[root [import-mesh-scaled'):
        f = l.split('"')[1]
        meshes.append((os.path.basename(f), l.split('"')[-2]))
    elif l.startswith('[root [translate'):
        cortex.append((l[len('[root '):].rsplit(' "', 1)[0], l.split('"')[-2]))


def link_of(fn):
    stem, tag = fn[:-4].rsplit('_', 1)
    if tag == 'body' or stem == 'rs03-abad':
        return 'body', None
    for nm, s in (('abad', ABAD), ('thigh', THIGH), ('shin', SHIN)):
        if stem in s:
            return nm, tag
    raise ValueError(fn)


def pivot(link, tag):
    if link == 'body':
        return (0.0, 0.0, HZ)
    xs, ys = LEGS[tag]
    if link == 'abad':
        return (xs * HX, ys * YAB, HZ)
    if link == 'thigh':
        return (xs * HX, ys * YC, HZ)
    return (xs * HX + KX, ys * YC, HZ + KZ)


f3 = lambda v: ' '.join(f'{x:.3f}' for x in v)
parts, inst, joints = [], [], []
anchor = lambda n: (parts.append(f'[part "L_{n}" [translate -0.05 -0.05 -0.05 [cube 0.1 0.1 0.1]] "satin_black"]'),
                    inst.append(f'[instance "L_{n}_i" "L_{n}" 0.0 0.0 0.0]'))
for n in ('world', 'bx', 'by', 'bz', 'byaw', 'bpitch', 'body'):
    anchor(n)
for tag in LEGS:
    for ln in ('abad', 'thigh', 'shin'):
        anchor(f'{ln}_{tag}')
# floating base
joints += [f'[prismatic-joint "base_x" 1.0 0.0 0.0 -9000.0 9000.0 "L_world_i" 0.0 0.0 {HZ:.3f} "L_bx_i" 0.0 0.0 0.0]',
           '[prismatic-joint "base_y" 0.0 1.0 0.0 -9000.0 9000.0 "L_bx_i" 0.0 0.0 0.0 "L_by_i" 0.0 0.0 0.0]',
           '[prismatic-joint "base_z" 0.0 0.0 1.0 -9000.0 9000.0 "L_by_i" 0.0 0.0 0.0 "L_bz_i" 0.0 0.0 0.0]',
           '[revolute-joint "base_yaw" 0.0 0.0 1.0 -360.0 360.0 "L_bz_i" 0.0 0.0 0.0 "L_byaw_i" 0.0 0.0 0.0]',
           '[revolute-joint "base_pitch" 0.0 1.0 0.0 -360.0 360.0 "L_byaw_i" 0.0 0.0 0.0 "L_bpitch_i" 0.0 0.0 0.0]',
           '[revolute-joint "base_roll" 1.0 0.0 0.0 -360.0 360.0 "L_bpitch_i" 0.0 0.0 0.0 "L_body_i" 0.0 0.0 0.0]']
for tag, (xs, ys) in LEGS.items():
    joints += [f'[revolute-joint "abad_{tag}" {ys:.1f} 0.0 0.0 -360.0 360.0 "L_body_i" {f3((xs * HX, ys * YAB, 0))} "L_abad_{tag}_i" 0.0 0.0 0.0]',
               f'[revolute-joint "hip_{tag}" 0.0 -1.0 0.0 -360.0 360.0 "L_abad_{tag}_i" {f3((0, ys * (YC - YAB), 0))} "L_thigh_{tag}_i" 0.0 0.0 0.0]',
               f'[revolute-joint "knee_{tag}" 0.0 -1.0 0.0 -360.0 360.0 "L_thigh_{tag}_i" {f3((KX, 0, KZ))} "L_shin_{tag}_i" 0.0 0.0 0.0]']
k = 0
for fn, mat in meshes:
    link, tag = link_of(fn)
    p = pivot(link, tag)
    n = fn[:-4]
    parts.append(f'[part "{n}" [translate {f3([-c for c in p])} [import-mesh-scaled 0.001 0.001 0.001 "../../out/pro/stl/{fn}"]] "{mat}"]')
    inst.append(f'[instance "{n}_i" "{n}" 0.0 0.0 0.0]')
    lk = 'body' if link == 'body' else f'{link}_{tag}'
    joints.append(f'[fixed-joint "fix_{n}" "L_{lk}_i" 0.0 0.0 0.0 "{n}_i" 0.0 0.0 0.0]')
for i, (expr, mat) in enumerate(cortex):
    n = f'cortex_{i}'
    parts.append(f'[part "{n}" [translate 0.000 0.000 {-HZ:.3f} {expr}] "{mat}"]')
    inst.append(f'[instance "{n}_i" "{n}" 0.0 0.0 0.0]')
    joints.append(f'[fixed-joint "fix_{n}" "L_body_i" 0.0 0.0 0.0 "{n}_i" 0.0 0.0 0.0]')
# the floor at paw level: the studio backdrop would sit under the un-posed part bounds instead
mats.append('[material "floor" 0.86 0.86 0.85 0.0 0.8]')
parts.append('[part "floor" [translate -550.0 -420.0 -6.0 [cube 1500.0 840.0 6.0]] "floor"]')
inst.append('[instance "floor_i" "floor" 0.0 0.0 0.0]')
joints.append('[fixed-joint "fix_floor" "L_world_i" 0.0 0.0 0.0 "floor_i" 0.0 0.0 0.0]')
body = '\n'.join(mats + use) + '\n[assembly\n #[' + '\n   '.join(parts) + ']\n #[' + '\n   '.join(inst) + ']\n #[' + \
    '\n   '.join(joints) + ']\n "L_world_i"]\n'
os.makedirs(os.path.join(HERE, 'out'), exist_ok=True)
open(os.path.join(HERE, 'out', 'frog-pro-anim.loon'), 'w').write(
    ';; frog pro, jointed for animation -- generated by frog/sim/make_anim.py from the CAD meshes. mm, x fore, z up.\n' + body)

# timeline
fr = TRAJ['frames']
names = TRAJ['joints']                                          # abad_fl, hip_fl, knee_fl, ...
st = TRAJ['stance']
tracks = {n: [] for n in ['base_x', 'base_y', 'base_z', 'base_yaw', 'base_pitch', 'base_roll'] + names}
for f in fr:
    t = f['t']
    x, y, z = f['pos']
    yw, pt, rl = f['ypr']
    for n, v in (('base_x', x * 1000), ('base_y', y * 1000), ('base_z', z * 1000 - HZ),
                 ('base_yaw', math.degrees(yw)), ('base_pitch', math.degrees(pt)), ('base_roll', math.degrees(rl))):
        tracks[n].append({'t': round(t, 4), 'value': round(v, 3)})
    for i, n in enumerate(names):
        tracks[n].append({'t': round(t, 4), 'value': round(math.degrees(f['q'][i] - st[i % 3]), 3)})
tl = {'durationS': round(fr[-1]['t'], 4), 'fps': 30, 'tracks': [{'joint': n, 'keys': k} for n, k in tracks.items()]}
json.dump(tl, open(os.path.join(HERE, 'out', 'timeline.json'), 'w'))
print(len(parts), 'parts;', len(joints), 'joints;', len(fr), 'frames')
