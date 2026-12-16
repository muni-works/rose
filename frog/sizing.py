"""frog line sizing: mini / pro / max. Stance, trot, walk, peak, hop; arm/thermal_v10.py's thermal method.

Tags: [manual] RobStride RS spec book 2026-10-09 (~/Developer/robstride_assets); [kp] kinepedia list price;
[lymb] lymb-line-spec.md cost notes; [est] my estimate; everything else is a model output from this file and
frog/frog.py's geometry (out/<v>/geometry.json, mass.json).

Leg (frog/legu.py): hip and knee motors on the hip axis; the knee is driven through a four-bar, so knee torque =
motor torque x ratio(q). The ratio is about 1.18 at stance (geometry.json); hop() samples it across the stroke.

Load cases (foot in the leg plane; planar Jacobian about hip pitch and knee, lever about ab/ad):
  stand   4 feet, F = m g / 4, foot under the hip                          vs stall-continuous x f (a hold)
  trot    duty 0.5, half-sine Fz peak m g pi / (8 D), +-0.15 Fz fore-aft, 0.10 Fz lateral, +10 % swing,
          foot sweeps +-STRIDE/2                                            RMS vs rotating-rated x f
  walk    the same at duty 0.75
  peak    trot peak x 1.5                                                   vs vendor peak
  hop     vertical, all four legs: knees extend from a 50 deg crouch to the best take-off angle in 90-135 deg.
          family.py's two ceilings: ENERGY (peak torque x 0.7 through the linkage over the stroke) and
          POWER (take-off speed at half the motor's no-load speed). The hop is the lower; both are ceilings.
Thermal (thermal_v10 constants): f = sqrt(P_max / P_rated) for a bare can on its plates; rotating-rated = manual
rated x f; stall-continuous = 0.63 x rated x f ([est] ratio from fork_checks' RS02 / RS04 stall ratings).

  uv run -q --with 'manifold3d<3' --with numpy --with trimesh --with scipy --with shapely --with ezdxf \
     --with networkx --with mapbox_earcut python frog/sizing.py      -> frog/out/sizing.json
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
G = 9.81

# rated N.m (manual sink plate a, m), rated phase A pk, line ohm, peak N.m, kg, no-load rpm @ 48 V   [manual]
MAN = {
    'RS02': dict(rated=7.0, a=0.150, ipk=7.0, R=0.55, peak=17.0, kg=0.380, rpm=410),
    'RS06': dict(rated=11.0, a=0.200, ipk=14.3, R=0.23, peak=36.0, kg=0.621, rpm=480),
    'RS03': dict(rated=21.0, a=0.200, ipk=13.0, R=0.39, peak=60.0, kg=0.900, rpm=195),
    'RS04': dict(rated=40.0, a=0.345, ipk=27.0, R=0.16, peak=120.0, kg=1.420, rpm=200),
}
LIST_USD = {'RS02': 145, 'RS06': 210, 'RS03': 225, 'RS04': 255}       # [kp] robstride/<m>.yaml, retrieved 2026-11-29..12-15
LANDED_USD = {'RS02': 190, 'RS06': 235, 'RS03': 251, 'RS04': 275}     # [lymb]; RS06 [est]
STALL_K = 0.63
H, ETA_REF, ETA_P, DT = 10.0, 0.7, 0.5, 95.0
ENV = {'RS02': (0.0785, 0.0415), 'RS06': (0.0826, 0.049), 'RS03': (0.098, 0.054), 'RS04': (0.120, 0.052)}
D_TROT, D_WALK, SWING, DYN, DERATE = 0.5, 0.75, 1.10, 1.5, 0.70

# per variant: motors (ab/ad, hip, knee), hart brick (rose battery/DESIGN.md rev B: Wh, kg [est]), harness [est]
LINE = {
    'mini': dict(motors=('RS02', 'RS02', 'RS02'), pack=(216.0, 1.24), harness=0.45),
    'pro':  dict(motors=('RS03', 'RS06', 'RS06'), pack=(216.0, 1.24), harness=0.60),
    'max':  dict(motors=('RS04', 'RS04', 'RS04'), pack=(432.0, 2.23), harness=1.00)   # hart max 12S2P (or 2x hart pro: Cam undecided),
}
NERV_KG, CORTEX_KG = 0.30, 1.10      # [est]


def geo(v):
    return json.load(open(os.path.join(HERE, 'out', v, 'geometry.json')))


def struct(v):
    return json.load(open(os.path.join(HERE, 'out', v, 'mass.json')))


def leg(v):
    import legu as U
    g = geo(v)
    return U.Leg(g['mot'], g['ab'], g['LT'], g['LS'], CR=g['CR'], CR2=g['CR2'], lobe=g['lobe'], pick=g['pick'])


def thermal(name, plate_m2):
    m = MAN[name]
    P = 1.5 * m['R'] * (m['ipk'] / math.sqrt(2)) ** 2
    R_ref = 1 / (H * ETA_REF * 2 * m['a'] ** 2)
    R_int = DT / P - R_ref
    d, l = ENV[name]
    Gc = H * (math.pi * d * l + math.pi * d * d / 4 + ETA_P * plate_m2)
    f = min(1.0, math.sqrt(DT / (R_int + 1 / Gc) / P))
    return dict(f=f, rot=m['rated'] * f, stall=STALL_K * m['rated'] * f)


def plates(name):
    """[est] plate area (both faces) a motor sinks into: its yoke flange + half a thigh plate (hip / knee);
    the yoke base + a quarter of a body wall (ab/ad). Scaled to the can."""
    d = ENV[name][0]
    flange = math.pi * (d / 2 + 0.004) ** 2 * 1.6
    return {'hip': 3 * flange, 'knee': 3 * flange, 'abad': 2 * (0.6 * flange + 0.25 * 0.02)}


def mass(v, payload=0.0):
    c = LINE[v]
    act = 4 * sum(MAN[m]['kg'] for m in c['motors'])
    st = sum(struct(v).values())
    fixed = c['pack'][1] + 2 * NERV_KG + CORTEX_KG + c['harness']
    return dict(act=act, struct=st, fixed=fixed, robot=act + st + fixed, total=act + st + fixed + payload)


def torques(x, fz, fx, fy, lg, hh):
    """|ab/ad|, |hip|, |knee| (at the joint, N.m) for a GRF at the foot (x, -hh) (m)."""
    LT, LS = lg.LT / 1000, lg.LS / 1000
    r = math.hypot(x, hh)
    a1 = math.atan2(x, hh) - math.acos(max(-1, min(1, (LT ** 2 + r ** 2 - LS ** 2) / (2 * LT * r))))   # knee behind
    kx, kz = LT * math.sin(a1), -LT * math.cos(a1)
    t_hip = (-hh) * fx - x * fz
    t_knee = (-hh - kz) * fx - (x - kx) * fz
    return abs(fz * lg.lever / 1000 + fy * hh), abs(t_hip), abs(t_knee)


def gait(v, payload, duty):
    lg = leg(v)
    kr = geo(v)['knee_ratio_stance']
    W = mass(v, payload)['total'] * G
    hh = (lg.LT + lg.LS) * 0.78 / 1000
    stride = 0.24 * lg.LT / 200
    fpk = W * math.pi / (8 * duty)
    sq, pk = [0.0] * 3, [0.0] * 3
    N = 200
    for i in range(N):
        u = (i + 0.5) / N
        fz = fpk * math.sin(math.pi * u)
        t = torques(stride / 2 - stride * u, fz, -0.15 * fz * math.cos(math.pi * u), 0.10 * fz, lg, hh)
        for j in range(3):
            sq[j] += t[j] ** 2 / N
            pk[j] = max(pk[j], t[j])
    rms = [math.sqrt(duty * s) * SWING for s in sq]
    st = torques(0.0, W / 4, 0.0, 0.0, lg, hh)
    return dict(rms=[rms[0], rms[1], rms[2] / kr], peak=[pk[0] * DYN, pk[1] * DYN, pk[2] * DYN / kr],
                stand=[st[0], st[1], st[2] / kr])              # knee as motor torque (through the linkage)


def hop(v, payload=0.0, q0=50.0):
    """vertical hop ceiling; the take-off knee angle q1 is the best in 90..135 deg (a jump policy picks it)."""
    lg = leg(v)
    th, _ = lg.stance()
    mot = MAN[LINE[v]['motors'][2]]
    m = mass(v, payload)['total']
    Lm = lg.LT / 1000
    z = lambda q: 2 * Lm * math.sin(math.radians(q) / 2)
    best = None
    for q1 in range(90, 136, 5):
        n = 30
        rs = [lg.ratio(th, q0 + (q1 - q0) * (i + 0.5) / n) for i in range(n)] + [lg.ratio(th, q1)]
        if not all(0.8 <= r <= 2.5 for r in rs):
            continue                                  # past the linkage's usable stroke (toggle / singular)
        W = sum(4 * mot['peak'] * DERATE * r * math.radians((q1 - q0) / n) for r in rs[:n])
        rise = z(q1) - z(q0)
        h_energy = W / (m * G) - rise
        v_take = 0.5 * mot['rpm'] * 2 * math.pi / 60 / lg.ratio(th, q1) * Lm * math.cos(math.radians(q1) / 2)
        h_power = v_take ** 2 / (2 * G)
        r = dict(q1=q1, h_energy=h_energy, h_power=h_power, hop=min(h_energy, h_power), v=v_take, rise=rise)
        if best is None or r['hop'] > best['hop']:
            best = r
    return best


def margins(v, payload=0.0, duty=D_TROT):
    c = LINE[v]
    pl = plates(c['motors'][1])
    th = [thermal(c['motors'][0], plates(c['motors'][0])['abad']), thermal(c['motors'][1], pl['hip']), thermal(c['motors'][2], pl['knee'])]
    gt = gait(v, payload, duty)
    rows = []
    for j, nm in enumerate(('abad', 'hip', 'knee')):
        mot = MAN[c['motors'][j]]
        rows.append(dict(joint=nm, motor=c['motors'][j], stand=gt['stand'][j], rms=gt['rms'][j], peak_need=gt['peak'][j],
                         rot=th[j]['rot'], stall=th[j]['stall'], f=th[j]['f'],
                         x_rot=th[j]['rot'] / gt['rms'][j], x_stall=th[j]['stall'] / gt['rms'][j],
                         x_hold=min(99.0, th[j]['stall'] / max(gt['stand'][j], 1e-9)), x_peak=mot['peak'] / gt['peak'][j]))
    return rows


def payload(v, floor=1.25, duty=D_TROT, key='x_rot'):
    lo, hi = 0.0, 80.0
    for _ in range(40):
        mid = (lo + hi) / 2
        ok = all(r[key] >= floor and r['x_hold'] >= 1.0 and r['x_peak'] >= 1.0 for r in margins(v, mid, duty))
        lo, hi = (mid, hi) if ok else (lo, mid)
    return lo


def runtime(v):
    c = LINE[v]
    m = mass(v)['robot']
    elec = 20.0 + 2 * 3.0 + 12 * 1.5                    # cortex, 2 nerv, 12 drivers idle [est]

    def copper(key, duty):
        tot = 0.0
        for r in margins(v, 0.0, duty):
            mot = MAN[r['motor']]
            kt = mot['rated'] / (mot['ipk'] / math.sqrt(2))
            tot += 4 * 1.5 * mot['R'] * (r[key] / kt) ** 2
        return tot
    wh = c['pack'][0] * 0.85
    stand = elec + copper('stand', D_TROT)
    walk = elec + copper('rms', D_WALK) + 0.35 * m * G * 0.5 / 0.85     # 0.5 m/s, mechanical CoT 0.35 [est]
    return dict(stand_w=stand, walk_w=walk, stand_h=wh / stand, walk_h=wh / walk, wh=c['pack'][0])


def main():
    out = {}
    for v in LINE:
        g, ms, c = geo(v), mass(v), LINE[v]
        rows, hp, hp3, rt = margins(v), hop(v), hop(v, 3.0), runtime(v)
        pt, pw, pts = payload(v), payload(v, duty=D_WALK), payload(v, 1.0, D_WALK, 'x_stall')
        print(f"\n== frog {v}: {'/'.join(c['motors'])}  {ms['robot']:.1f} kg (act {ms['act']:.2f}, structure {ms['struct']:.2f}, "
              f"fixed {ms['fixed']:.2f})  L {g['LT']:.0f}/{g['LS']:.0f}  knee ratio {g['knee_ratio_stance']}  ab/ad lever {g['abad_lever']:.0f} mm")
        print(f"{'joint':5s} {'motor':5s} {'stand':>6s} {'trotRMS':>8s} {'rot':>6s} {'stall':>6s} {'xrot':>6s} {'xstall':>6s} {'xhold':>6s} {'pk need':>8s} {'xpeak':>6s}")
        for r in rows:
            print(f"{r['joint']:5s} {r['motor']:5s} {r['stand']:6.2f} {r['rms']:8.2f} {r['rot']:6.2f} {r['stall']:6.2f} {r['x_rot']:6.2f} "
                  f"{r['x_stall']:6.2f} {r['x_hold']:6.2f} {r['peak_need']:8.2f} {r['x_peak']:6.2f}")
        print(f"payload (trot, x1.25 rotating): {pt:.1f} kg   walk x1.25: {pw:.1f} kg   walk vs stall x1.0: {pts:.1f} kg")
        print(f"hop (take-off knee {hp['q1']} deg): energy {hp['h_energy'] * 100:.0f} cm, power {hp['h_power'] * 100:.0f} cm -> {hp['hop'] * 100:.0f} cm "
              f"(take-off {hp['v']:.2f} m/s);  with 3 kg: {hp3['hop'] * 100:.0f} cm")
        print(f"runtime [est]: standing {rt['stand_w']:.0f} W -> {rt['stand_h']:.1f} h, walking 0.5 m/s {rt['walk_w']:.0f} W -> {rt['walk_h']:.1f} h  ({rt['wh']:.0f} Wh)")
        out[v] = dict(motors=c['motors'], mass=ms, rows=rows, payload_trot=pt, payload_walk=pw, payload_walk_stall=pts,
                      hop=hp, hop_3kg=hp3, runtime=rt, geometry=g,
                      motors_list=4 * sum(LIST_USD[m] for m in c['motors']), motors_landed=4 * sum(LANDED_USD[m] for m in c['motors']))
    json.dump(out, open(os.path.join(HERE, 'out', 'sizing.json'), 'w'), indent=1)


if __name__ == '__main__':
    main()
