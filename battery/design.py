"""muni battery line, detailed design numbers: thermal continuous rating, link ampacity, short circuit,
fuse duty, standby drain, regen budget. Run: python3 battery/design.py -> out/design.txt
Tags as in README: [page] (SOURCES.md), [repo], [est]. Nothing is measured.
"""
import math

CELL = dict(name='P50B', ah=5.0, v=3.6, vmax=4.2, dcir=0.0128, kg=0.071, d=21.0, h=70.0,
            i_dis=60.0, i_chg=5.0, i_chg_max=25.0)   # [page] Molicel P50B TDS V1.1 (SOURCES.md): DCIR 12.8 mOhm @50% SOC
RHO_NI, RHO_CU = 6.9e-8, 1.72e-8     # ohm.m
H_EFF = 10.0                          # W/m2K natural convection + radiation, sealed matte box in still air [est]
DT_OK = 15.0                          # K allowed cell rise over ambient for continuous rating (45 C cells at 30 C ambient) [est]
CP_CELL = 1000.0                      # J/kgK, 21700 [est]

PACKS = {
    #        S   P   box mm (x, y, z)        link: material, t mm, w mm, len mm, layers   BMS R mOhm   standby uA
    'mini': (2,  1, (72.0, 78.0, 29.0),   ('ni', 0.15, 8.0, 12.0, 1), 3.0,   30.0),
    'head': (3,  1, (80.0, 70.0, 26.0),   ('ni', 0.15, 8.0, 12.0, 1), 3.0,   30.0),
    'pro':  (12, 1, (160.0, 78.0, 66.0), ('cuni', 0.3, 10.0, 12.0, 1), 2.0, 300.0),
    'max':  (12, 2, (124.0, 74.0, 153.0), ('cuni', 0.3, 14.0, 12.0, 1), 1.0, 300.0),
}


def link_r(mat, t, w, L, n):
    rho = RHO_NI if mat == 'ni' else RHO_CU * 1.15     # Cu/Ni clad: Cu carries it, +15 % for the Ni skin [est]
    return rho * (L * 1e-3) / (t * 1e-3 * w * 1e-3 * n)


def pack(name):
    S, P, box, lk, bms_mohm, sb_ua = PACKS[name]
    r_cells = S * CELL['dcir'] / P
    r_links = (S - 1) * link_r(*lk) / 1.0 + 2 * link_r(*lk)            # series links + 2 end tabs
    r = r_cells + r_links + bms_mohm * 1e-3 + 0.5e-3                    # + connector/fuse [est]
    x, y, z = [b * 1e-3 for b in box]
    area = 2 * (x * y + y * z + x * z)
    g_th = H_EFF * area                                                  # W/K to ambient
    i_cont = math.sqrt(DT_OK * g_th / r)
    m_cells = S * P * CELL['kg']
    c_th = m_cells * CP_CELL * 1.2                                       # + case/holders
    voc = S * CELL['vmax']
    i_sc = voc / (r_cells + r_links + 0.5e-3)                            # BMS FETs bypassed (failed short): fuse duty
    wh = S * P * CELL['ah'] * CELL['v']
    t_10a = c_th * 10.0 / (r * 50 ** 2) if True else 0                   # seconds at 50 A for +10 K, adiabatic
    standby_days = (P * CELL['ah'] * 0.5) / (sb_ua * 1e-6) / 24          # days from 50 % to 0 % on BMS standby alone
    return dict(name=name, cfg=f'{S}S{P}P', wh=wh, r_mohm=r * 1e3, link_mohm=link_r(*lk) * 1e3,
                link_w_at_cont=link_r(*lk) * i_cont ** 2, g_th=g_th, i_cont=i_cont, i_sc=i_sc,
                s_50a_10k=t_10a, chg_limit=P * CELL['i_chg'], standby_days=standby_days, voc=voc)


if __name__ == '__main__':
    print(f"{'pack':5s} {'cfg':6s} {'Wh':>4s} {'R mOhm':>7s} {'link mOhm':>9s} {'G W/K':>6s} {'I cont (thermal)':>16s} {'s @50A +10K':>11s} {'Isc A (fuse duty)':>17s} {'chg lim A':>9s} {'standby d':>9s}")
    for k in PACKS:
        p = pack(k)
        print(f"{k:5s} {p['cfg']:6s} {p['wh']:4.0f} {p['r_mohm']:7.0f} {p['link_mohm']:9.3f} {p['g_th']:6.2f} {p['i_cont']:16.1f} "
              f"{p['s_50a_10k']:11.0f} {p['i_sc']:17.0f} {p['chg_limit']:9.0f} {p['standby_days']:9.0f}")
