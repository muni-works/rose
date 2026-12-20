"""Checks for the fork concept: mass per link, gravity torque, structural deflection, fold ranges.

Same conventions and limits as the original arm (arm/rose_arm_layout.py): 2.5 kg at the flange,
arm straight out, RS06 peak 36 / rated 11 N.m, RS00 14 / 5. Deflection budget 0.5 mm sag and
0.5 mm twist at the flange. Fold ranges: sweep a joint, report where two links' bodies come
within 1 mm (bodies of the two links a joint connects are allowed to nest - they sit in
different planes by design, so they only count if they actually touch).
"""
import itertools
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import rose_fork as F
import rose_arm_geom as Gm
from rose_arm_geom import add, sub, mul, norm

G = 9.81
E, Gs = 69e9, 26e9
PAYLOAD = 2.5
ACT_KG = {round(F.RS02['d'] / 2, 4): F.RS02['kg'], round(F.RS04['d'] / 2, 4): F.RS04['kg'], round(F.RS03['d'] / 2, 4): F.RS03['kg'], round(F.RS06['d'] / 2, 4): F.RS06['kg'], round(F.RS00['d'] / 2, 4): F.RS00['kg'], round(F.EDU['d'] / 2, 4): F.EDU['kg']}


_MASS_CACHE = {}


def masses():
    """(link, kg, x of centroid, zero pose) per primitive. Cached per arm length."""
    key = (F.UPPER, F.FORE, F.W)
    if key in _MASS_CACHE:
        return _MASS_CACHE[key]
    rows = []
    for p in F.build():
        link, mat, o, u, v, ol, vec = p[:7]
        if mat == 'actuator':
            r = round(abs(ol[0][1][0]), 4)
            m = ACT_KG.get(r, 0.0)   # noses are drawn as a second cylinder; the body carries the mass
            c = add(o, mul(vec, 0.5))
        else:
            m = F.prim_mass(p) or 0.0
            pts = Gm.prim_points(p[:7], step=0.02)
            c = tuple(sum(q[i] for q in pts) / len(pts) for i in range(3))
        rows.append((link, max(m, 0.0), c[0]))
    rows.append(('harness', 0.20, 0.35 * F.W / 0.48))   # spread along the arm; 0.35 m on the full arm
    if F.V10 and os.environ.get('ROSE_ARM_BARE') != '1':    # v10.3: the skin, Al flank panels and gap pad (skin_v10.py --mass)
        import json
        sz, sk = os.environ.get('ROSE_ARM', 'full'), os.environ.get('LYMB_SKIN', 'plastic')
        sz = 'v10max' if getattr(F, 'MAX', False) else sz   # the lymb max's own skin file (skin_v10.mass_file)
        _t = '-bio' if 'bio' in set(os.environ.get('LYMB_ID', 'tube').split(',')) else ''   # v11 jam (skin_v10.skin_tag)
        _t = '-v11' if getattr(F, 'V11', False) else _t   # the v11 lymb, T2 shell (skin_v11.py)
        sz += _t + ('-' + os.environ['ROSE_ARM_LEN'].replace(',', '-') if _t and os.environ.get('ROSE_ARM_LEN') else '')
        fn = 'skin_mass_v10.json' if (sz == 'v10' and sk == 'plastic') else 'skin_mass_%s_%s.json' % (sz, sk)
        if getattr(F, 'BONES', False):
            fn = ('skin_mass_%s_%s_' + ('kit' if getattr(F, 'KIT', False) else 'bones') + '.json') % (sz, sk)
        f = os.path.join(os.path.dirname(os.path.abspath(__file__)), fn)
        if not os.path.exists(f):     # never borrow another arm's skin
            raise SystemExit('%s missing: run ROSE_ARM=%s LYMB_SKIN=%s skin_v10.py --mass' % (fn, sz, sk))
        rows += [(l, kg, x) for l, kg, x in json.load(open(f))]
    import fab
    for name, where, qty, m, sp, bush, ring, bore in fab.SLEEVES:
        kg = fab.sleeve_kg(fab.sleeve_dims(m, sp, bush, ring, bore))
        xs = [('turret', 0.0), ('upper', F.UPPER)] if name == 'RS04' else [('yoke', F.W)]
        if getattr(F, 'BONES', False):  # bones: single-sided joints, no sleeves past the turret's (single J2 only)
            xs = [(l, x) for l, x in xs if l == 'turret' and not F.TWIN_SH]
        for link, x in xs:            # J2's sleeve is on the upper arm's axis at the shoulder; J4's at the elbow
            rows.append(('upper' if name == 'RS04' else link, kg, x) if not (F.V10 and x == F.UPPER) else ('upperd', kg, x))
    _MASS_CACHE[key] = rows
    return rows


def flange_x():
    return F.flange_x()


MOVING = ('upper', 'upperd', 'fore', 'yoke', 'wrist', 'tool', 'harness')
# Gripper v2 (485 g, jaw tips 55 mm past the model's: 786 vs 731 mm on v9) in place of the model's
# EL05 + jaws: a lump at GRIP_V2_CX past the J7 output, the payload at its jaw tips.
GRIP_V2_KG, GRIP_V2_REACH = 0.485, 0.055
GRIP_V2_CX = 0.050
GRIPPER = ['model']


def _rows():
    if GRIPPER[0] == 'model':
        return masses()
    xt = F.stations()['xt']
    return [r for r in masses() if r[0] != 'tool'] + [('tool', GRIP_V2_KG, xt + GRIP_V2_CX)]


def flange_x():
    return F.flange_x() + (GRIP_V2_REACH if GRIPPER[0] == 'v2' else 0.0)


def moment(x0, payload=PAYLOAD):
    return G * (sum(m * (x - x0) for l, m, x in _rows() if l in MOVING and x > x0) + payload * (flange_x() - x0))


def derate(j):
    """v10.3: the skin's thermal derating of joint j's continuous rating (thermal_v10.py writes
    thermal_v10.json; design of record = open-ring pucks + Al flank panels). 1.0 for v9 / no table."""
    if not F.V10:
        return 1.0
    import json
    f = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'thermal_v11.json' if getattr(F, 'V11', False) else 'thermal_max.json' if getattr(F, 'MAX', False) else 'thermal_lymb-mini.json' if getattr(F, 'LYMB_MINI', False) else 'thermal_v10.json')
    return json.load(open(f)).get(j, 1.0) if os.path.exists(f) else 1.0


def holds():
    """{joint: kg held straight out, continuously} for the current GRIPPER. J3 (v10 upper-arm roll) and
    J1 (when it is the humanoid's shoulder pitch) are the worst pose: the load's lever about their axis."""
    R = lambda j, m: F.RATING[id(m)][1] * (2 if (j == 'J2' and F.TWIN_SH) else 1)   # by joint: J4 may share J2's motor type
    out = {}
    for j, x0, m in (('J2', 0.0, F.J2M), ('J4', F.UPPER, F.J4M)) + ((('J6', F.W, F.J6M),) if not getattr(F, 'NO_J6', False) else ()):
        out[j] = (R(j, m) * derate(j) - moment(x0, 0.0)) / (G * (flange_x() - x0))
    if F.V10:
        # J3 rolls the elbow: with the upper arm level and the forearm swung out level to the side, the
        # forearm + hand moment about the upper-arm axis is exactly the elbow's load
        out['J3'] = (F.RATING[id(F.J3M)][1] * derate('J3') - moment(F.UPPER, 0.0)) / (G * (flange_x() - F.UPPER))
        # J1 as the humanoid's shoulder pitch: the whole arm, same lever as J2, on J1's own motor (2026-12-18: this was
        # out['J2'], which gave the mini's EL05 J1 the twin RS02's rating - rose's session caught it)
        if not getattr(F, 'NO_J5', True):   # J5 (forearm roll) with the wrist pitched 90: the hand's moment about the
            # forearm axis is J6's own load; derated as J3 (the other roll cartridge inside a sleeve)
            out['J5'] = (F.RATING[id(F.J5M)][1] * derate('J3') - moment(F.W, 0.0)) / (G * (flange_x() - F.W))
        out['J1 body'] = (F.RATING[id(F.J1M)][1] * derate('J1') - moment(0.0, 0.0)) / (G * flange_x())
    return out


def section(h, W, t=F.T_PL, tc=F.T_CV, hw=None, window_frac=0.55):
    """Fork link section: two side plates (h deep, windowed over window_frac of the length),
    a top cover and a bottom cover. Flat sheet only (v6)."""
    hw = hw if hw is not None else max(0.0, h - 2 * F.FLANGE)
    # bending, averaged along the length between solid and windowed stations
    I_solid = 2 * t * h ** 3 / 12
    I_win = 2 * t * (h ** 3 - hw ** 3) / 12
    I_pl = window_frac * I_win + (1 - window_frac) * I_solid
    I = I_pl + 2 * W * tc * (h / 2) ** 2          # v6: no 2020 bars - plates and covers only
    # torsion, Bredt: the windowed side walls carry shear only through their flanges (Vierendeel),
    # so their effective shear thickness drops with the window - keep it honest with (1 - hw/h)^3
    t_side = window_frac * t * (1 - hw / h) ** 3 + (1 - window_frac) * t
    J = 4 * (W * h) ** 2 / (2 * h / t_side + 2 * W / tc)
    return I, J


def stiffness():
    U, Fo = F.UPPER, F.FORE
    hu, Wu = 2 * F.R_LOBE_EL, 2 * F.Y_UPPER_DIST
    if F.V10:
        hu = 2 * F.H_UD          # v10: the distal upper arm's box is its holder plates' depth
    hf, Wf = 2 * F.R_LOBE0 + 0.016, 2 * F.Y_FORE_DIST
    Iu, Ju = section(hu, Wu)
    If, Jf = section(hf, Wf, hw=max(0.0, hf - 2 * F.FLANGE_D) if F.V10 else None)
    xF = flange_x()
    m_e, m_w = moment(U), moment(U + Fo)
    F_e, F_w = m_e / (xF - U), m_w / (xF - U - Fo)
    th_u = (F_e * U ** 2 / 2 + m_e * U) / (E * Iu)
    d_u = (F_e * U ** 3 / 3 + m_e * U ** 2 / 2) / (E * Iu)
    th_f = (F_w * Fo ** 2 / 2 + m_w * Fo) / (E * If)
    d_f = (F_w * Fo ** 3 / 3 + m_w * Fo ** 2 / 2) / (E * If)
    # v9: the upper arm's lobes are rings round the motor bores (A: nose bore, B: centre hole), and
    # the covers stop short of them, so over one bore diameter at each end only the ring bends
    def ring_I(R, r):
        w = R - r
        return 2 * (F.T_PL * w ** 3 / 12 + F.T_PL * w * ((R + r) / 2) ** 2)
    th_lobe = 0.0
    for M, m, R in ((moment(0.0), F.J2M, F.R_LOBE_SH), (m_e, F.J4M, F.R_LOBE_EL)):   # each end's own motor
        r_a, r_b = m['nose_d'] / 2 + 0.002, F.bhole(m)
        I_lobe = ring_I(R, r_a) / 2 + ring_I(R, r_b) / 2
        th_lobe += M * 2 * r_a * (1 / I_lobe - 1 / Iu) / E
    th_u += th_lobe
    d_u += th_lobe * U / 2
    if F.V10:
        # the proximal upper arm is two open plates (2 H_UP deep, no covers) out to the J3 end plate;
        # J3's own bearing tilt is NOT modelled (RobStride gives no moment stiffness)
        I_p = 2 * F.T_PL * (2 * F.H_UP) ** 3 / 12
        th_p = moment(0.0) * F.X3_CP * (1 / I_p - 1 / Iu) / E
        th_u += th_p
        d_u += th_p * (U - F.X3_CP / 2)
    sag = d_u + th_u * (xF - U) + d_f + th_f * (xF - U - Fo)
    if F.V10:   # v10.3: the keyhole tower's neck bends in its own plane under the J2 moment
        h_t = F.Z_SH - (F.T_FOOT + F.J1M['L'] + F.T_PL)
        I_n = 2 * F.T_PL * (2 * F.TOWER_NECK) ** 3 / 12
        sag += moment(0.0) * h_t / (E * I_n) * xF
    # twist: wrist pitched 90 puts the hand's moment into the forearm as torque; elbow at 90 the same for the upper arm
    twist = m_w * Fo / (Gs * Jf) * (xF - U - Fo) + m_e * U / (Gs * Ju) * (xF - U) * 0.0 + \
        moment(U, 0) * 0 + (m_e * U / (Gs * Ju)) * (xF - U)
    return sag, twist, (Iu, Ju, If, Jf)


def posed(clouds, q):
    T = F.fk(q)
    out = []
    for link, pts in clouds:
        R, t = T[link]
        o = F.ORIGIN[link]
        P = [add(Gm.mv(R, sub(x, o)), t) for x in pts]
        out.append((link, P, tuple(min(x[i] for x in P) for i in range(3)), tuple(max(x[i] for x in P) for i in range(3))))
    return out


def pair_min(posed_, la, lb):
    best = 1.0
    for l1, P1, lo1, hi1 in posed_:
        if l1 != la:
            continue
        for l2, P2, lo2, hi2 in posed_:
            if l2 != lb:
                continue
            if any(min(hi1[k], hi2[k]) - max(lo1[k], lo2[k]) < -best for k in range(3)):
                continue
            for a in P1[::2]:
                for b in P2[::2]:
                    d = norm(sub(a, b))
                    if d < best:
                        best = d
    return best


def fold(joint, lo, hi, step=5):
    """Sweep one joint; the free range round 0. A pair of links counts as colliding when their bodies
    come within 1 mm AND closer than they sit at the zero pose - so coaxial interfaces that touch by
    design (collar halves, a plate on its sleeve) don't count, but anything new does."""
    clouds = [(p[0], Gm.prim_points(p[:7], step=0.010)) for p in F.build()]
    links = [l[0] for l in F.LINKS]
    z0 = posed(clouds, {})
    base = {(a, b): pair_min(z0, a, b) for a, b in itertools.combinations(links, 2)}
    ok = {}
    for d in range(lo, hi + 1, step):
        P = posed(clouds, {joint: math.radians(d)})
        hit = None
        for a, b in itertools.combinations(links, 2):
            m = pair_min(P, a, b)
            if m < 0.001 and m < base[(a, b)] - 0.0015:
                hit = (a, b)
                break
        ok[d] = hit
    # contiguous free range containing 0
    a = 0
    while a - step >= lo and ok.get(a - step) is None:
        a -= step
    b = 0
    while b + step <= hi and ok.get(b + step) is None:
        b += step
    first_hit = ok.get(b + step) or ok.get(a - step)
    return a, b, first_hit


def cable_roll_clearance(step=10):
    """v10: the harness against the roll cartridges (J3, J7) across the full +/-180 deg of roll. The cable's
    surface to the motor's can (a cylinder in the stator link's frame); min over all segments and angles."""
    out = {}
    S = F.stations()
    for j, link, m, x0, x1 in (('J3_upper_roll', 'upper', F.J3M, F.X3_CP + F.T_PL, F.X3_OUT),
                               ('J7_tool_roll', 'wrist', F.J7M, S['x_ep'] + F.T_PL, S['xt'])):
        worst = (1.0, None)
        for a in range(-180, 181, step):
            T = F.fk({j: math.radians(a)})
            R, t = T[link]
            o = F.ORIGIN[link]
            pts = F.cable_points(T)
            loc = [add(tuple(sum(R[k][i] * (p[k] - t[k]) for k in range(3)) for i in range(3)), o) for p in pts]
            for p, q in zip(loc, loc[1:]):
                for s in range(11):
                    c = tuple(p[i] + (q[i] - p[i]) * s / 10 for i in range(3))
                    if x0 - 0.001 <= c[0] <= x1 + 0.001:
                        d = math.hypot(c[1], c[2] - F.Z_SH) - m['d'] / 2 - F.R_CABLE
                        if d < worst[0]:
                            worst = (d, a)
        out[j] = worst
    return out


def main():
    by = {}
    for l, m, x in masses():
        by[l] = by.get(l, 0.0) + m
    tot = sum(by.values())
    print('mass by link: ' + ', '.join('%s %.2f' % (k, v) for k, v in by.items()))
    print('total %.2f kg   moving (shoulder outward) %.2f kg' % (tot, sum(by[k] for k in MOVING if k in by)))
    print('flange at %.0f mm from the shoulder' % (flange_x() * 1e3))
    print('\ngravity torque, arm straight out, %.1f kg at the flange:' % PAYLOAD)
    R = lambda m, j=None: tuple(v * (2 if (j == 'J2' and F.TWIN_SH) else 1) for v in F.RATING[id(m)])
    for name, x0, peak, stall in (('J2 shoulder (%s%s)' % ('2x ' if F.TWIN_SH else '', F.NAME[id(F.J2M)]), 0.0) + R(F.J2M, 'J2'), ('J4 elbow (%s)' % F.NAME[id(F.J4M)], F.UPPER) + R(F.J4M),
                                  ('J6 wrist (%s)' % F.NAME[id(F.J6M)], F.W) + R(F.J6M)):
        m = moment(x0)
        print('  %-20s %5.1f N.m   %3.0f%% of peak   %.2fx stall-continuous' % (name, m, 100 * m / peak, m / stall))
    for name, x0, stall in (('J2', 0.0, R(F.J2M, 'J2')[1]), ('J4', F.UPPER, R(F.J4M)[1]), ('J6', F.W, R(F.J6M)[1])):
        free = stall * derate(name) - moment(x0, 0.0)
        print('  %s holds %.2f kg straight out, continuously, no spring' % (name, free / (G * (flange_x() - x0))))
    if F.V10:
        h = holds()
        print('  J3 upper-arm roll (%s) holds %.2f kg, worst pose (upper arm level, forearm level out to the side)' % (F.NAME[id(F.J3M)], h['J3']))
    GRIPPER[0] = 'v2'
    h = holds()
    print('  with gripper v2 (%.0f g, jaw tips at %.0f mm): ' % (GRIP_V2_KG * 1e3, flange_x() * 1e3) + ', '.join('%s %.2f kg' % kv for kv in h.items()))
    GRIPPER[0] = 'model'

    if F.V10:
        for j, (d, a) in cable_roll_clearance().items():
            print('  harness vs %s cartridge over +/-180 deg roll: min clearance %.1f mm (at %s deg)' % (j, d * 1e3, a))
    sag, tw, secs = stiffness()
    print('\nflange deflection from structure: %.2f mm sag, %.2f mm twist   (budget 0.5 / 0.5)' % (sag * 1e3, tw * 1e3))
    print('\njoint ranges: run audit.py - the old surface-distance fold check here missed buried overlaps')


if __name__ == '__main__':
    main()
