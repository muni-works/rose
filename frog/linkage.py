"""frog knee four-bar strength, per variant: pushrod force at the knee motor's peak torque over the usable stroke,
pins, rod net section / bearing / buckling, and where the hard stops go. [model] + [est] material allowables.
  uv run ... python frog/linkage.py   -> frog/out/linkage.json
Materials: plates 5052-H32 (yield 193 MPa [est]); pins hardened dowels / shoulder bolts (shear allow 250 MPa [est]);
tube pushrod with female rod ends (legu.ROD). Design force = peak torque x 2 (impact) at the worst lever in the stroke."""
import json
import math
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import legu as U            # noqa: E402

PEAK = {'rs02': 17.0, 'rs06': 36.0, 'rs03': 60.0, 'rs04': 120.0}   # [manual]
SY, TAU, IMPACT, E = 193.0, 250.0, 2.0, 70e3
PIN_SY = 1080.0                                                      # ISO 7379 12.9 shoulder bolt yield [est]
RE_STATIC = {6.0: 9000.0, 8.0: 15000.0, 10.0: 25000.0}    # [est] PTFE-lined female rod end static radial, POS class; check the datasheet


def leg(v):
    g = json.load(open(os.path.join(HERE, 'out', v, 'geometry.json')))
    return U.Leg(g['mot'], g['ab'], g['LT'], g['LS'], CR=g['CR'], CR2=g['CR2'], lobe=g['lobe'], pick=g['pick']), g


def main():
    res = {}
    for v in ('mini', 'pro', 'max'):
        lg, g = leg(v)
        th, kq = lg.stance()
        lg.rod_len_c = lg.rod_len()
        T = PEAK[g['mot']]
        rows = []
        for q in range(30, 146, 2):
            try:
                P1 = lg.crank(th, q)
                K, F, P2, _ = lg.pose(th, q)
                r = lg.ratio(th, q)
            except Exception:
                continue
            if not (0.8 <= r <= 2.5):
                continue
            dx, dz = P2[0] - P1[0], P2[1] - P1[1]
            d = abs(P1[0] * dz - P1[1] * dx) / math.hypot(dx, dz)        # motor axis to the rod line, mm
            rows.append((q, r, d, T / (d / 1000)))
        q_lo, q_hi = rows[0][0], rows[-1][0]
        # firmware torque cap near the stops: where the rod's lever d is under half the crank radius, the knee motor's
        # torque limit falls with d so the rod force never exceeds peak / (0.5 CR). Design force = that x IMPACT.
        dmin = 0.5 * lg.CR
        capped = [x for x in rows if x[2] < dmin]
        Fmax = T / (dmin / 1000) * IMPACT
        rd = lg.rod
        Do, tw, mat = rd['tube']
        tw = tw or Do / 2                                                  # solid rod
        Es, Sy_t = (200e3, 460.0) if '4130' in mat else (69e3, 240.0)
        I = math.pi / 64 * (Do ** 4 - (Do - 2 * tw) ** 4)
        Lr = lg.rod_len_c
        euler = math.pi ** 2 * Es * I / Lr ** 2
        tube_y = math.pi / 4 * (Do ** 2 - (Do - 2 * tw) ** 2) * Sy_t
        re_static = RE_STATIC[rd['pin']]
        d, t = rd['pin'], rd['lay'] * 3.2
        bearing = d * t * SY * 1.5
        shear = math.pi * d ** 2 / 4 * TAU                               # single shear: cantilevered shoulder bolt
        arm = rd['ball'] / 2 + 0.5                                       # load at the ball centre, from the plate face
        bend = PIN_SY * math.pi * d ** 3 / 32 / arm                      # force that yields the pin in bending
        stops = (q_lo + 4, q_hi - 4)
        sf = dict(buckling=euler / Fmax, rod_yield=tube_y / Fmax, rod_end_static=re_static / Fmax, pin_shear=shear / Fmax, pin_bending=bend / Fmax, plate_bearing=bearing / Fmax)
        cap = (min(x[0] for x in capped), max(x[0] for x in capped)) if capped else None
        res[v] = dict(stroke=(q_lo, q_hi), torque_cap_where_lever_below_mm=dmin, capped_knee_deg=[x[0] for x in capped], rod_len=Lr, F_rod_design=Fmax, rod=rd, sf=sf)
        print(f"{v}: knee {g['mot']} peak {T} N.m; usable stroke {q_lo}-{q_hi} deg (ratio 0.8-2.5); hard stops at {stops[0]} and {stops[1]} deg")
        print(f"   pushrod {mat}, OD {Do:g}, {Lr:.0f} mm pin to pin, {rd['rod_end']}, pin {d:g} mm, crank/shin {rd['lay']} x 3.2 mm")
        print(f"   torque cap where the lever < {dmin:.1f} mm: knee {', '.join(str(x[0]) for x in capped) or 'none'} deg")
        print(f"   design force {Fmax:.0f} N (peak / 0.5 CR x {IMPACT})   SF " + '  '.join(f'{k} {x:.2f}' for k, x in sf.items()))
    json.dump(res, open(os.path.join(HERE, 'out', 'linkage.json'), 'w'), indent=1)


if __name__ == '__main__':
    main()
