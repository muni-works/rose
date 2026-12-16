"""frog actuator sizing: stance + trot load cases, mass fixed point, thermal continuous, nerv bus current.

frog is a 12-DoF quadruped built from rose's limb module (body/quad.py inline_parts): per leg an ab/ad
motor on the yoke base, a hip-pitch and a knee motor carried in the thigh box, knee direct (1:1). It is
the same module rose mini's legs are built from (body/fab/BOM.csv: RS06 hip pitch + roll + knee, RS02 yaw).

Every figure is a MODEL output unless tagged:
  [manual]  RobStride RS spec book 2026-10-09 (~/Developer/robstride_assets, pdftotext page read 2026-12-16)
  [kp]      kinepedia record (~/Developer/actuator.wiki/data/actuators/robstride/<m>.yaml), list price
  [est]     my estimate, no source

Load cases (foot in the leg plane; planar Jacobian about hip pitch and knee, lever about ab/ad):
  stand   4 feet down, F = m g / 4 each, foot under the hip
  trot    diagonal pairs, duty D = 0.5, vertical GRF a half sine of peak  m g pi / (8 D)  per leg,
          horizontal GRF +-0.15 Fz across the stance (brake then push), lateral 0.10 Fz,
          foot sweeps +-STRIDE/2 fore-aft under the hip. RMS over the whole gait cycle (swing ~ 0)
          plus SWING_ALLOW for swing-leg inertia.
  peak    trot peak x DYN (stumble / landing) -- compared with the vendor peak torque
  getup   lying flat, knees folded to KNEE_FOLD interior, all four legs lift m g together

Thermal (arm/thermal_v10.py's method, same constants): copper loss at the manual's rated point,
  P = 1.5 R_line (I_pk / sqrt2)^2; manual sink plate R_ref = 1 / (h eta 2 a^2); R_int = 95 K / P - R_ref.
  In the leg the motor is bare (frog has skins only on the body), mounted on 3.2 mm plates:
  G = h (A_can + eta_p A_plates). Allowed loss 95 / (R_int + 1/G); f = sqrt(P_max / P), capped at 1.
  Two continuous limits: a moving joint (trot, walk) against ROTATING-rated x f (the manual's rated torque is
  measured turning at 100 rpm), a held pose (stand, get-up) against STALL-continuous x f = 0.63 x rated x f
  (the RS02 / RS04 ratio of fork_checks' stall ratings to their manual rating; [est] for RS06 / RS03). The
  stall figure is also reported for the gaits as a lower bound.
  Walking air speed would help; it is not counted.

  uv run -q --with 'manifold3d<3' --with numpy --with trimesh --with scipy --with shapely --with ezdxf \
     --with networkx --with mapbox_earcut python frog/sizing.py
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
G = 9.81
BUS_V = 48.0

# ---------------------------------------------------------------- motors
# rated N.m (manual sink a, m), rated phase A pk, line ohm, peak N.m, kg, no-load rpm @48 V, ratio
MAN = {   # [manual] spec book 2026-10-09
    'RS00': dict(rated=5.0, a=0.150, ipk=4.7, R=1.5, peak=14.0, kg=0.310, rpm=315, n=10.0),
    'RS02': dict(rated=7.0, a=0.150, ipk=7.0, R=0.55, peak=17.0, kg=0.380, rpm=410, n=7.75),
    'RS06': dict(rated=11.0, a=0.200, ipk=14.3, R=0.23, peak=36.0, kg=0.621, rpm=480, n=9.0),
    'RS03': dict(rated=21.0, a=0.200, ipk=13.0, R=0.39, peak=60.0, kg=0.900, rpm=195, n=9.0),
    'RS04': dict(rated=40.0, a=0.345, ipk=27.0, R=0.16, peak=120.0, kg=1.420, rpm=200, n=9.0),
}
LIST_USD = {'RS00': 125, 'RS02': 145, 'RS06': 210, 'RS03': 225, 'RS04': 255}   # [kp] list, retrieved 2026-11-29..12-15
LANDED_USD = {'RS00': 140, 'RS02': 190, 'RS06': 235, 'RS03': 251, 'RS04': 275}  # lymb-line-spec q1/q10 landed retail; RS06 [est]
STALL_K = 0.63            # [est] stall-continuous / manual rated (fork_checks: RS02 4.4/7, RS04 25/40)
H, ETA_REF, ETA_P, DT = 10.0, 0.7, 0.5, 95.0   # thermal_v10.py constants

# envelope used for the can area: quad.MOTORS (rose's model) -- RS06 there is D88 L64, the spec book says
# D82 H49: rose's RS06 envelope is larger than the drawing (see FROG.md blockers)
ENV = {'RS00': (0.057, 0.051), 'RS02': (0.0785, 0.0415), 'RS06': (0.0826, 0.049),   # RS06: D from RS06-new.step (82.6), body H49 [manual]
       'RS03': (0.098, 0.054), 'RS04': (0.120, 0.052)}

# ---------------------------------------------------------------- frog geometry + mass
LT, LS = 0.180, 0.180      # thigh, shin (m): equal (rose's 1:1 leg rule); 210 fails the knee (see FROG.md)
HH = 0.290                 # standing hip height to the paw centre (m), knee interior ~106 deg
STRIDE = 0.20              # trot foot sweep (m)
KNEE_FOLD = math.radians(45.0)   # interior knee angle lying down
DYN = 1.5                  # stumble / landing factor on the trot peak
SWING_ALLOW = 1.10
D = 0.5

# fixed masses (kg). out/mass.json (from frog.py: plate volumes x 2.68 g/cc 5052) replaces the [est] structure.
FIXED = {
    'battery 12S1P P50B 216 Wh + BMS + case': 1.15,   # [est] 12 x 70 g cells + 0.31 BMS/case/dock
    'nerv x2 (one per leg pair)': 0.30,              # [est]
    'cortex head (Orin NX, 50 Wh own pack)': 1.10,   # [est] head/SPEC.md: battery 0.21 kg, rest unweighed
    'harness, fasteners, bearings': 0.60,            # [est]
}
STRUCT_EST = {'leg plates x4': 2.1, 'body plates + neck': 1.25, 'body skins (printed PETG)': 0.75, 'paws (TPU) x4': 0.09}   # [est] until frog.py has run


def struct():
    p = os.path.join(HERE, 'out', 'mass.json')
    if os.path.exists(p):
        return json.load(open(p)), 'frog.py plate volumes'
    return STRUCT_EST, 'estimate (run frog.py)'


def ik(x, h=None):
    """thigh angle a1 and shin angle a2 from vertical (rad, + = foot side forward), knee bending back,
    for a foot at (x, -h) from the hip."""
    h = HH if h is None else h
    r = math.hypot(x, h)
    c = (LT ** 2 + r ** 2 - LS ** 2) / (2 * LT * r)
    phi = math.atan2(x, h)
    a1 = phi + math.acos(max(-1.0, min(1.0, c)))           # the knee's side; torque magnitudes are the same either way
    kx, kz = LT * math.sin(a1), -LT * math.cos(a1)
    a2 = math.atan2(x - kx, kz + h)
    return (kx, kz), a1, a2


def leg_torques(x, fz, fx, fy, lever, h=None):
    """ab/ad, hip pitch, knee torque magnitudes (N.m) for a GRF (fx, fy, fz) at the foot (x, -h)."""
    h = HH if h is None else h
    (kx, kz), _, _ = ik(x, h)
    # torque about +y of the force on the foot at r: tau_y = r_z F_x - r_x F_z
    t_hip = (-h) * fx - x * fz
    t_knee = (-h - kz) * fx - (x - kx) * fz
    t_ab = fz * lever + fy * h
    return abs(t_ab), abs(t_hip), abs(t_knee)          # abad, hip, knee: the rows' order


def thermal(name, plate_m2):
    m = MAN[name]
    P = 1.5 * m['R'] * (m['ipk'] / math.sqrt(2)) ** 2
    R_ref = 1 / (H * ETA_REF * 2 * m['a'] ** 2)
    R_int = DT / P - R_ref
    d, l = ENV[name]
    A_can = math.pi * d * l + math.pi * d * d / 4           # side + the free end face
    Gc = H * (A_can + ETA_P * plate_m2)
    Pmax = DT / (R_int + 1 / Gc)
    f = min(1.0, math.sqrt(Pmax / P))
    return dict(P=P, R_int=R_int, G=Gc, f=f, cont=m['rated'] * f, stall=STALL_K * m['rated'] * f)


# plate area each motor dumps into (both faces, m^2) [est from the module's plates at LT = 210]
def plate_areas():
    """plate area (both faces, m^2) each motor sinks into, from the module's own profiles (quad.LIMB_PROFILES):
    hip = outer thigh plate (its output) + half the inner; knee = shin (2 layers, 4 faces) + half the inner;
    ab/ad = its yoke base (not profiled: taken as half a thigh plate) + a quarter of a body wall [est split]."""
    try:
        sys.path.insert(0, os.path.join(HERE, '..', 'body'))
        import quad as Q
        th, rel = Q.stance(HH * 1000, LT * 1000, LS * 1000)
        Q.inline_parts(th, rel, LT=LT * 1000, LS=LS * 1000, mot='rs06', ab_mot='rs02')
        a = lambda key, i=0: Q.LIMB_PROFILES[key][i][0].area * 1e-6
        inner, outer, shin = a('thigh', 0), a('thigh', 1), a('shin')
        wall = 0.161 * 0.110                                   # frog.py wall, one face
        return {'hip': 2 * (outer + inner / 2), 'knee': 2 * (2 * shin + inner / 2), 'abad': 2 * (outer / 2 + wall / 4)}
    except Exception:
        return {'hip': 0.040, 'knee': 0.030, 'abad': 0.050}


PLATE = plate_areas()


def lever_abad(ab, mot):
    """ab/ad lever (m): foot line to ab/ad axis, from rose's module stack (quad.module_dims)."""
    try:
        sys.path.insert(0, os.path.join(HERE, '..', 'body'))
        import quad as Q
        d = Q.module_dims(mot.lower(), ab.lower())
        return (sum(Q.IL_SHIN) / 2 - d['ABAD']) / 1000.0
    except Exception:
        return 0.065


def solve(motors, payload=0.0, verbose=False, duty=None):
    ab, hip, knee = motors
    Dg = D if duty is None else duty                       # 0.5 trot, 0.75 walk (three feet down)
    st, src = struct()
    act = 4 * (MAN[ab]['kg'] + MAN[hip]['kg'] + MAN[knee]['kg'])
    m = 0.0
    lever = lever_abad(ab, hip)
    m_robot = act + sum(st.values()) + sum(FIXED.values())
    m = m_robot + payload
    W = m * G
    # stand
    s = leg_torques(0.0, W / 4, 0.0, 0.0, lever)
    # trot: sample the stance
    fpk = W * math.pi / (8 * Dg)                            # mean per leg = W / 4
    N = 200
    sq = [0.0, 0.0, 0.0]
    pk = [0.0, 0.0, 0.0]
    pw = 0.0
    for i in range(N):
        u = (i + 0.5) / N
        fz = fpk * math.sin(math.pi * u)
        x = STRIDE / 2 - STRIDE * u                         # foot moves back under the body
        fx = -0.15 * fz * math.cos(math.pi * u)             # brake then push
        t = leg_torques(x, fz, fx, 0.10 * fz, lever)
        for j in range(3):
            sq[j] += t[j] ** 2 / N
            pk[j] = max(pk[j], t[j])
    rms = [math.sqrt(Dg * v) * SWING_ALLOW for v in sq]      # stance is Dg of the cycle
    peak = [p * DYN for p in pk]
    # get up: knees folded, foot under hip at h = 2 L cos(fold/2)
    hg = 2 * LT * math.sin(KNEE_FOLD / 2)                 # hip-foot at interior knee angle KNEE_FOLD (equal segments)
    g_ = leg_torques(0.0, W / 4, 0.0, 0.0, lever, h=hg)
    th = [thermal(ab, PLATE['abad']), thermal(hip, PLATE['hip']), thermal(knee, PLATE['knee'])]
    names = ['abad', 'hip', 'knee']
    rows = []
    for j, (nm, mot) in enumerate(zip(names, motors)):
        rows.append(dict(joint=nm, motor=mot, stand=s[j], trot_rms=rms[j], trot_peak_x_dyn=peak[j], getup=g_[j],
                         cont=th[j]['cont'], stall=th[j]['stall'], f=th[j]['f'], peak=MAN[mot]['peak'],
                         cont_margin=th[j]['cont'] / rms[j], stall_margin=th[j]['stall'] / rms[j],
                         hold_margin=min(99.0, th[j]['stall'] / max(s[j], 1e-9)),   # standing still is the hold; get-up is a transient (peak)
                         peak_margin=MAN[mot]['peak'] / max(peak[j], g_[j])))
    return dict(m=m, m_robot=m_robot, act=act, struct=st, struct_src=src, lever=lever, rows=rows, hg=hg)


def max_payload(motors, floor=1.0, duty=None, key='cont_margin'):
    """largest back payload with every joint's continuous margin >= floor and peak margin >= 1."""
    lo, hi = 0.0, 40.0
    for _ in range(40):
        mid = (lo + hi) / 2
        r = solve(motors, mid, duty=duty)['rows']
        ok = all(x[key] >= floor and x['hold_margin'] >= 1.0 and x['peak_margin'] >= 1.0 for x in r)
        lo, hi = (mid, hi) if ok else (lo, mid)
    return lo


def power(motors, payload=0.0):
    """average battery power standing and trotting (W) [est]: electronics + copper + mechanical."""
    r = solve(motors, payload)
    elec = 20.0 + 2 * 3.0 + 12 * 1.5        # cortex Orin NX ~20 W, nerv 3 W each, 1.5 W per motor driver idle [est]
    def copper(key):
        tot = 0.0
        for x in r['rows']:
            m = MAN[x['motor']]
            kt = m['rated'] / (m['ipk'] / math.sqrt(2))     # N.m per A rms at the output
            tot += 4 * 1.5 * m['R'] * (x[key] / kt) ** 2
        return tot
    v, cot = 0.6, 0.35                       # trot speed for the runtime estimate (m/s), mechanical CoT [est]
    stand = elec + copper('stand')
    trot = elec + copper('trot_rms') + cot * r['m'] * G * v / 0.85
    return dict(stand=stand, trot=trot, v=v, cot=cot)


def bus_peak(motors, payload=0.0):
    """peak bus current per nerv (one leg pair) in the trot peak, A: mechanical power at peak torque x joint
    speed, over 48 V and 85 % efficiency, plus copper."""
    r = solve(motors, payload)
    w = 2 * math.pi * 2.0 * 0.6      # [est] stance joint speed ~ 7.5 rad/s at a 2 Hz trot, 0.6 of full sweep
    p = 0.0
    for x in r['rows']:
        m = MAN[x['motor']]
        kt = m['rated'] / (m['ipk'] / math.sqrt(2))
        t = x['trot_peak_x_dyn']
        p += 2 * (t * w / 0.85 + 1.5 * m['R'] * (t / kt) ** 2)
    return p / BUS_V


SETS = [('RS02', 'RS06', 'RS06'), ('RS06', 'RS06', 'RS06'), ('RS00', 'RS06', 'RS06'), ('RS02', 'RS02', 'RS06'),   # hip != knee: not buildable in rose's module (one thigh motor)
        ('RS02', 'RS06', 'RS03'), ('RS02', 'RS02', 'RS02'), ('RS06', 'RS03', 'RS03'), ('RS02', 'RS03', 'RS03')]


def main():
    out = {}
    for ms in SETS:
        r = solve(ms)
        bind = min(r['rows'], key=lambda x: min(x['cont_margin'], x['peak_margin']))
        pl = max_payload(ms)
        cost = 4 * sum(LIST_USD[m] for m in ms)
        plw = max_payload(ms, duty=0.75)
        print(f"{'/'.join(ms):16s} robot {r['m_robot']:5.1f} kg  binding {bind['joint']:4s} "
              f"trot cont x{bind['cont_margin']:.2f} peak x{bind['peak_margin']:.2f}  payload trot {pl:4.1f} / walk {plw:4.1f} kg  motors list ${cost}")
        out['/'.join(ms)] = dict(m=r['m_robot'], payload_trot=pl, payload_walk=plw, list=cost)
    pick = ('RS02', 'RS06', 'RS06')
    r = solve(pick)
    print(f"\nPICK ab/ad {pick[0]}, hip {pick[1]}, knee {pick[2]}   structure from {r['struct_src']}")
    print(f"mass: actuators {r['act']:.2f}  structure {sum(r['struct'].values()):.2f}  fixed {sum(FIXED.values()):.2f}"
          f"  = {r['m_robot']:.2f} kg   ab/ad lever {r['lever'] * 1000:.0f} mm   get-up hip height {r['hg'] * 1000:.0f} mm")
    print(f"plate areas (m^2, both faces): " + ', '.join(f'{k} {v:.3f}' for k, v in PLATE.items()))
    print(f"{'joint':5s} {'motor':5s} {'stand':>6s} {'trotRMS':>8s} {'rot':>6s} {'stall':>6s} {'f':>5s} {'xrot':>6s} {'xstall':>6s} {'xhold':>6s} {'pk*dyn':>7s} {'getup':>6s} {'peak':>5s} {'xpeak':>6s}")
    for x in r['rows']:
        print(f"{x['joint']:5s} {x['motor']:5s} {x['stand']:6.2f} {x['trot_rms']:8.2f} {x['cont']:6.2f} {x['f']:5.2f} "
              f"{x['stall']:6.2f} {x['f']:5.2f} {x['cont_margin']:6.2f} {x['stall_margin']:6.2f} {x['hold_margin']:6.2f} {x['trot_peak_x_dyn']:7.2f} {x['getup']:6.2f} {x['peak']:5.1f} {x['peak_margin']:6.2f}")
    pl = max_payload(pick)
    plw = max_payload(pick, duty=0.75)
    plw125 = max_payload(pick, floor=1.25, duty=0.75)
    rw = solve(pick, duty=0.75)
    print('walk (duty 0.75): ' + '  '.join(f"{x['joint']} RMS {x['trot_rms']:.2f} xrot {x['cont_margin']:.2f} xstall {x['stall_margin']:.2f}" for x in rw['rows']))
    plt125 = max_payload(pick, floor=1.25)
    plws = max_payload(pick, duty=0.75, key='stall_margin')
    plts = max_payload(pick, key='stall_margin')
    print(f"payload on the back vs rotating-rated: trot {pl:.1f} kg (x1.0) / {plt125:.1f} kg (x1.25);  walk {plw:.1f} (x1.0) / {plw125:.1f} (x1.25)")
    print(f"payload lower bound vs stall-continuous: trot {plts:.1f} kg, walk {plws:.1f} kg")
    pw = power(pick)
    pw5 = power(pick, 5.0)
    wh = 216.0 * 0.85
    print(f"power [est]: stand {pw['stand']:.0f} W -> {wh / pw['stand']:.1f} h;  trot {pw['v']} m/s {pw['trot']:.0f} W -> "
          f"{wh / pw['trot']:.1f} h;  trot +5 kg {pw5['trot']:.0f} W -> {wh / pw5['trot']:.1f} h  (216 Wh x 0.85 usable)")
    print(f"nerv bus current per leg pair at the trot peak x{DYN} [est]: {bus_peak(pick):.1f} A  (nerv: 40 A peak, 45 A trip, 10 A cont)")
    for nm in ('RS02', 'RS06'):
        t = thermal(nm, PLATE['hip'])
        print(f"thermal {nm}: rated loss {t['P']:.1f} W, R_int {t['R_int']:.2f} K/W, leg G {t['G']:.3f} W/K, f {t['f']:.2f}, cont {t['cont']:.2f} N.m")
    rpm = MAN['RS06']['rpm'] * 2 * math.pi / 60
    print(f"RS06 no-load {rpm:.0f} rad/s at 48 V -> foot speed ceiling ~{rpm * LS * 0.7:.1f} m/s (kinematic only; NOT a top speed)")
    json.dump(dict(pick=pick, mass=r['m_robot'], rows=r['rows'], payload=pl, payload_trot125=plt125, payload_walk=plw, payload_walk125=plw125, payload_trot_stall=plts, payload_walk_stall=plws, plate=PLATE, power=pw, sets=out),
              open(os.path.join(HERE, 'out', 'sizing.json'), 'w'), indent=1)


if __name__ == '__main__':
    os.makedirs(os.path.join(HERE, 'out'), exist_ok=True)
    main()
