"""rose (full) with two Lymb Pros: arm mass link by link, what changed against the body's own arms, and the static
loads the arms put on the shoulder (J1) and the waist. Run from body/:  python lymb_check.py

Arm masses and centres of mass come from the arm model (arm/fork_checks.masses(), skinned, nub tool) through
lymb_arms. The body has no whole-body mass model at full size, so the waist rows are the ARMS' share only."""
import collections
import sys
import numpy as np
import k1_structure as KS

VARIANT = sys.argv[1] if len(sys.argv) > 1 else 'full'
KS.use(VARIANT)
import k1_design as KD
import quad as Q
import lymb_arms as LA

G = 9.81
J, M = KS.world()
B = LA.build(J, 'zero')
d = B['l']
j2 = d['j2']
rows = collections.OrderedDict()
for t, link, kg, p in LA.masses(J, 'zero'):
    if t != 'l':
        continue
    r = rows.setdefault(link, [0.0, 0.0])
    r[0] += kg; r[1] += kg * (j2[2] - p[2])                              # lever: along the hanging arm, below J2
print('%s on rose %s, per arm (skinned, nub). Motors: ' % (KS.V['arms'], VARIANT) + ', '.join('%s %s' % (k[:2], v) for k, v in d['motors'].items()))
print('  J2 axis at |y| %.1f, z %.1f (J1 axis: same x, z); chest adapter %.1f mm; J2 -> flange %.0f mm' % (abs(j2[1]), j2[2], LA.flank(J) - LA._plate(J) - LA._stack(), d['flange']))
print('  %-10s %7s %14s' % ('link', 'kg', 'CoM below J2'))
for link, (kg, mx) in rows.items():
    print('  %-10s %7.2f %11.0f mm' % (link, kg, mx / kg if kg else 0))
m_arm = sum(r[0] for r in rows.values())
moving = {k: v for k, v in rows.items() if k not in ('base', 'turret')}       # what swings about J1 with a lever
m_mov, mom = sum(r[0] for r in moving.values()), sum(r[1] for r in moving.values()) / 1e3
print('  base includes the arm\'s %.2f kg foot plate (6.35 mm, corners r 85): on rose the chest adapter takes its place and has no model, so it stands in for it' % d['foot_kg'])
print('  total %.2f kg per arm, %.2f kg for the pair; past J2 %.2f kg at %.0f mm' % (m_arm, 2 * m_arm, m_mov, mom / m_mov * 1e3))

# the body's own arm, for the change
ARMS_ = KS.V['arms']
KS.V['arms'] = None
own = [(n, m) for n, m in KD.structure(KD.design()) if n.endswith('.la')]
KS.V['arms'] = ARMS_
mot = collections.Counter(n.split('-')[0] for n, _ in own if n.startswith('rs'))
kg_mot = sum(Q.MOTORS[k]['kg'] * c for k, c in mot.items())
kg_al = sum(abs(m.volume) for n, m in own if not n.startswith('rs')) / 1e6 * 2.7
print('\nthe body\'s own arm (dropped): motors %s = %.2f kg, plates + wrist + hand %.2f kg (as aluminium), no skin counted -> %.2f kg'
      % (dict(mot), kg_mot, kg_al, kg_mot + kg_al))
print('  change per arm %+.2f kg, pair %+.2f kg' % (m_arm - kg_mot - kg_al, 2 * (m_arm - kg_mot - kg_al)))
new = collections.Counter(v.lower() for v in d['motors'].values())
print('  motors per arm: was %s, now %s' % (dict(mot), dict(new)))

tool_x = d['flange'] / 1e3                                                 # payload at the tool flange
pk1, st1 = d['rating']['J1M']
pk2, st2 = d['rating']['J2M']
n2 = 2 if d['twin_j2'] else 1
print('\nshoulder, arm straight out. J1 (%s, shoulder pitch on rose): %.1f N.m continuous, %.0f peak. J2 (%s%s, roll): %.1f continuous'
      % (d['motors']['J1M'], st1, pk1, '2 x ' if n2 == 2 else '', d['motors']['J2M'], n2 * st2))
for pl in (0.0, 0.5, 1.0, 1.58):
    tq = (mom + pl * tool_x) * G
    print('  payload %.2f kg   %5.1f N.m   J1 (forward) %.2fx continuous, %.2fx peak   J2 (sideways) %.2fx continuous' % (pl, tq, st1 / tq, pk1 / tq, n2 * st2 / tq))
print('  on a desk J1 is a yaw and carries no gravity load; on rose it is the shoulder pitch and carries the whole arm')

W = KS.waist_layout()
if W is not None:
    R4 = Q.MOTORS['rs04']
    wp, wr = W['pitch'][0], W['roll'][0]
    print('\nwaist (RS04 each axis), the ARMS\' share only; the chest and head come on top')
    x_sh = j2[0] - wp[0]
    for pl in (0.0, 1.0, 1.58):
        tq = 2 * G * ((m_arm - m_mov) * x_sh / 1e3 + m_mov * (x_sh / 1e3 + mom / m_mov) + pl * (x_sh / 1e3 + tool_x))
        print('  pitch, both arms straight out forward, %.2f kg each hand   %5.1f N.m   %.0f %% of continuous, %.0f %% of peak' % (pl, tq, 100 * tq / R4['cont'], 100 * tq / R4['peak']))
    y_sh = abs(j2[1]) - abs(wr[1])
    for pl in (0.0, 1.0, 1.58):
        tq = G * (mom + pl * (y_sh / 1e3 + tool_x))                          # the hanging arm's own weight cancels the raised arm's at the shoulder
        print('  roll, one arm straight out sideways, %.2f kg in the hand (other arm hanging)   %5.1f N.m   %.0f %% of continuous, %.0f %% of peak'
              % (pl, tq, 100 * tq / R4['cont'], 100 * tq / R4['peak']))
else:
    # no whole-body mass model: motors by count, electronics from ELEC, plates as aluminium, shells as 2.5 mm PA12 skins. ESTIMATE
    import math
    P_ = KD.structure(KD.design()); D_ = KD.design()
    mot_all = collections.Counter(n.split('-')[0] for n, _ in P_ if n.startswith('rs'))
    kg_m = sum(Q.MOTORS[k]['kg'] * c for k, c in mot_all.items())
    kg_pl = sum(abs(m.volume) for n, m in P_ if n.split('-')[0] in ('chassis', 'torso', 'arm', 'head', 'pelvis', 'neck', 'foot', 'leg')) / 1e6 * 2.7
    kg_sk = sum(m.area for n, m in D_ if n.split('-')[0] in ('cover', 'trim', 'puck', 'accent')) * 2.5 / 1e6 * 1.01
    E = KS.ELEC
    kg_el = E['pack']['kg'] + E.get('jetson_kg', 0.0) + E.get('board_kg', 0.0) + 1.05      # + the head (head/SPEC, 1.05 kg)
    body_kg = kg_m + kg_pl + kg_sk + kg_el
    was = body_kg + 2 * (kg_mot + kg_al)
    now = body_kg + 2 * m_arm
    Lg = KS.layout(J, 'Left')
    L_th = float(np.linalg.norm(Lg['pitch'][0] - Lg['knee'][0])) / 1e3
    knee = Q.MOTORS[KS.V['big']]
    print('\nlegs (ESTIMATE: no whole-body mass model). body without arms %.1f kg = motors %.1f (%s) + plates %.1f + shells %.1f + pack, compute, head %.1f'
          % (body_kg, kg_m, dict(mot_all), kg_pl, kg_sk, kg_el))
    print('  whole robot: %.1f kg with its own arms, %.1f kg with two %s' % (was, now, KS.V['arms']))
    print('  knee (%s: %.0f N.m continuous, %.0f peak), one-leg stance, thigh %.0f mm, torque = m g L sin(knee bend / 2)' % (KS.V['big'], knee['cont'], knee['peak'], L_th * 1e3))
    for bend in (30, 60, 90):
        a, b = (m_ * G * L_th * math.sin(math.radians(bend) / 2) for m_ in (was, now))
        print('    knee bent %2d deg   own arms %4.1f N.m   %s %4.1f N.m (%.2fx peak, %.2fx continuous)' % (bend, a, KS.V['arms'], b, knee['peak'] / b, knee['cont'] / b))

# J1 in the chest corner: the cover is a solid in the model, so measure what sticks OUT of it, and what the can shares with every other part
from manifold3d import Manifold, Mesh
toM = lambda m: Manifold(Mesh(vert_properties=np.asarray(m.vertices, np.float32), tri_verts=np.asarray(m.faces, np.uint32)))
P = KD.structure(KD.design()); D = dict(KD.design())
chest = toM(D['cover-chest'])
print('\nJ1 can (motor + its printed ring, no foot plate) in the chest corner, zero pose')
for t in 'lr':
    j1 = toM(dict(P)['lymb-j1.%sa' % t])
    out = (j1 - chest).volume() / 1e3
    bb = (j1 - chest).bounding_box() if out > 0.01 else None
    print('  %s: can %.0f cc, inside the chest solid %.0f cc, outside it %.1f cc%s' % (t, j1.volume() / 1e3, (j1 ^ chest).volume() / 1e3, out,
          '' if bb is None else ' (|y| %.1f..%.1f: the face at the flank)' % (min(abs(bb[1]), abs(bb[4])), max(abs(bb[1]), abs(bb[4])))))
    for n, m in list(D.items()) + P:
        if n.startswith(('lymb-', 'cover-chest')) or n.endswith(('.la', '.ra')):
            continue
        M_ = toM(m)
        v = (j1 ^ M_).volume() / 1e3 if M_.volume() > 0 else 0.0
        if v > 0.05:
            print('     overlaps %s %.1f cc' % (n, v))
