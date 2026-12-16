"""muni battery line: mini / pro / max. Pack sizing from each robot's power budget.

Run: python3 battery/sizing.py  -> table on stdout + battery/out/sizing.json
Every input is tagged: [repo] read from a repo file, [page] read from a vendor page (see SOURCES.md),
[est] an estimate. Nothing here is measured. No pack exists.
"""
import json, math, os

HERE = os.path.dirname(os.path.abspath(__file__))

# ---- cells [page: Molicel datasheets via reseller pages, see SOURCES.md; values to re-confirm]
CELL = {
    'P50B': dict(ah=5.0, v=3.6, a_cont=60.0, kg=0.070, dcir=0.009),   # [page, to confirm] 21700
    'P45B': dict(ah=4.5, v=3.6, a_cont=45.0, kg=0.070, dcir=0.009),   # [page, to confirm] 21700
}
V_MAX_CELL, V_STORE_CELL, V_CUT_CELL = 4.20, 3.80, 3.00
V_ROBOT_FULL_CELL = 4.15          # [est] proposed "robot mode" charge ceiling for regen headroom

# ---- packs. overhead = BMS + holders/nickel + enclosure + connector + latch [est]
PACKS = {
    'mini': dict(s=2,  p=1, cell='P50B', overhead_kg=0.10, bms_cont=20,  bms_peak=40),
    'pro':  dict(s=12, p=1, cell='P50B', overhead_kg=0.40, bms_cont=60,  bms_peak=150),
    'max':  dict(s=12, p=2, cell='P50B', overhead_kg=0.55, bms_cont=100, bms_peak=250),
}

# ---- nerv [repo: rose claude/nerv-review @7fca226, electronics/limb-controller/review/decisions.md]
NERV_VIN = (7.0, 58.0)            # 2S-12S input range
BRAKE_FRAC, BRAKE_CEIL = 1.10, 60.0
NERV_HOTSWAP_A = 45.0             # HV stuffing limit (superseded tier table, ~45 A) [repo]
XT60_A, XT90_A = 60.0, 90.0       # [est] commonly quoted continuous ratings; confirm on Amass sheet

# ---- robots. stand / walk W: frog from rose-frog claude/frog-quad @bfa4723 frog/out/sizing.json [repo];
# rose: frog-style estimate [est]; kywy: estimate [est]. peak_w = bus peak (hop / stand-up / stall) [est]
G = 9.81
def rose_budget(m, elec, hold):
    walk = elec + hold + 0.30 * m * G * 0.7 / 0.80      # 0.7 m/s, mech CoT 0.30, drive eff 0.80 [est]
    return elec + hold, walk

ROBOTS = {
    # name:         pack,  n, stand_w, walk_w, peak_w, nerv boards
    'kywy':        ('mini', 1, 12.0,  30.0,  250.0,  1),   # 13 LX-225: 0.1 A idle each, ~4 A stall [page, unverified]; CM5 ~6 W [est]
    'frog mini':   ('pro',  1, 59.1, 108.3, 1500.0,  2),   # [repo] stand/walk; peak = 4-knee hop [est]
    'frog pro':    ('pro',  1, 59.2, 119.5, 2000.0,  2),
    'frog max':    ('max',  1, 84.9, 213.7, 3000.0,  2),
    'rose mini':   ('max',  1, *rose_budget(18.0, 45.0, 30.0), 2000.0, 1),   # mass 18.0 kg [repo family.py]
    'rose full':   ('max',  2, *rose_budget(55.5, 50.0, 100.0), 4000.0, 1),  # mass 55.5 kg (EST) [repo family.py]
}
USABLE = 0.85   # [est] usable fraction of nameplate (cutoff, ageing margin, cold)


def pack(name):
    c = PACKS[name]; cell = CELL[c['cell']]
    n = c['s'] * c['p']
    wh = n * cell['ah'] * cell['v']
    kg = n * cell['kg'] + c['overhead_kg']
    return dict(name=name, config=f"{c['s']}S{c['p']}P", cell=c['cell'], cells=n, ah=cell['ah'] * c['p'],
                wh=round(wh, 1), kg=round(kg, 2), wh_per_kg=round(wh / kg),
                v_nom=round(c['s'] * cell['v'], 1), v_max=round(c['s'] * V_MAX_CELL, 1),
                v_cut=round(c['s'] * V_CUT_CELL, 1), v_store=round(c['s'] * V_STORE_CELL, 1),
                cell_cont_a=cell['a_cont'] * c['p'], bms_cont_a=c['bms_cont'], bms_peak_a=c['bms_peak'],
                pack_cont_a=min(cell['a_cont'] * c['p'], c['bms_cont']),
                ir_ohm=round(c['s'] * cell['dcir'] / c['p'], 3),
                ground_regime='173.185(c) small, highway only (<=300 Wh) [verify]' if wh <= 300 else 'Class 9 fully regulated',
                usps='ok (<=100 Wh)' if wh <= 100 else 'not mailable (>100 Wh)')


def nerv_check(p):
    s = PACKS[p['name']]['s']
    brake = min(BRAKE_FRAC * p['v_max'], BRAKE_CEIL)
    return dict(in_range=NERV_VIN[0] <= p['v_cut'] and p['v_max'] <= NERV_VIN[1],
                low_end_note=('cutoff %.1f V is under nerv 7 V floor: set cutoff >= 3.5 V/cell' % p['v_cut'])
                if p['v_cut'] < NERV_VIN[0] else '',
                brake_at_full=round(brake, 1), headroom_to_60=round(BRAKE_CEIL - brake, 1),
                brake_fitted=s >= 7)


def robot(name):
    pk, n, stand, walk, peak, nervs = ROBOTS[name]
    p = pack(pk)
    wh = p['wh'] * n
    v = p['v_nom']; vlow = p['v_cut'] * 1.1
    i_peak = peak / vlow
    return dict(robot=name, pack=pk, n=n, wh=round(wh), stand_w=round(stand), walk_w=round(walk),
                stand_h=round(wh * USABLE / stand, 1), walk_h=round(wh * USABLE / walk, 1),
                i_walk=round(walk / v, 1), i_peak=round(i_peak), i_peak_per_pack=round(i_peak / n),
                c_peak=round(i_peak / n / p['ah'], 1),
                nerv_limit=round(nervs * NERV_HOTSWAP_A),
                ok=(i_peak / n) <= p['bms_peak_a'])


def main():
    packs = {k: pack(k) for k in PACKS}
    for k in packs: packs[k]['nerv'] = nerv_check(packs[k])
    robots = [robot(r) for r in ROBOTS]
    print(f"{'pack':5s} {'cfg':6s} {'cell':5s} {'Wh':>6s} {'kg':>5s} {'Vnom':>5s} {'Vmax':>5s} {'Vcut':>5s} {'Icont':>6s} {'Ipk':>5s} {'brake@full':>10s} {'to60':>5s}  ground")
    for k, p in packs.items():
        print(f"{k:5s} {p['config']:6s} {p['cell']:5s} {p['wh']:6.0f} {p['kg']:5.2f} {p['v_nom']:5.1f} {p['v_max']:5.1f} {p['v_cut']:5.1f} "
              f"{p['pack_cont_a']:6.0f} {p['bms_peak_a']:5.0f} {p['nerv']['brake_at_full']:10.1f} {p['nerv']['headroom_to_60']:5.1f}  {p['ground_regime']}")
        if p['nerv']['low_end_note']: print('      !', p['nerv']['low_end_note'])
    print()
    print(f"{'robot':10s} {'pack':>8s} {'Wh':>5s} {'standW':>6s} {'walkW':>6s} {'stand h':>7s} {'walk h':>6s} {'Iwalk':>5s} {'Ipk':>5s} {'Ipk/pk':>6s} {'C':>4s} {'nervlim':>7s}")
    for r in robots:
        print(f"{r['robot']:10s} {r['n']}x{r['pack']:>6s} {r['wh']:5d} {r['stand_w']:6d} {r['walk_w']:6d} {r['stand_h']:7.1f} {r['walk_h']:6.1f} "
              f"{r['i_walk']:5.1f} {r['i_peak']:5d} {r['i_peak_per_pack']:6d} {r['c_peak']:4.1f} {r['nerv_limit']:7d} {'' if r['ok'] else '  OVER BMS PEAK'}")
    os.makedirs(os.path.join(HERE, 'out'), exist_ok=True)
    json.dump(dict(packs=packs, robots=robots), open(os.path.join(HERE, 'out', 'sizing.json'), 'w'), indent=1)


if __name__ == '__main__':
    main()
