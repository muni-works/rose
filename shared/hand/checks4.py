"""gryp D (gryp4.py) engineering screen: heat of the enclosed EduLite, drive-train and jaw strength, guide, arm side.

Hand calcs in the style of arm/thermal_v10.py and arm/fork_checks.py. Every number is MODELLED; inputs are labelled
  manual = EL05 User Manual 260713 (~/Developer/robstride_assets/Product Literature/CAN2.0/EL05), p. 8-10
  geom   = read from gryp4.Gryp4
  est    = assumption, stated where it is used
Run (from a scratch dir; -P because this folder's numbers.py shadows the stdlib):
  uv run -q --with numpy --with manifold3d --with trimesh python -P shared/hand/checks4.py > shared/hand/checks4.txt
Env: GRYP_CAP_NM=gryp=..,mini=.. firmware peak torque caps to check (default: gryp none = the 6 N.m peak, mini 3.8 N.m).
"""
import math
import os
import numpy   # noqa: before the path insert
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gryp4 as G4

OUT = []
def p(s=''):
    OUT.append(s)

# ------------------------------------------------------------------ EduLite 05, manual
T_LIMIT = 135.0            # manual: winding limit temperature used by the protection (C)
T_REF_AMB = 25.0           # manual: test ambient
T_STALL_CONT = 1.1         # manual: stall, continuous ("rated"), on a 70 x 70 Al plate
STALL_TABLE = [(6, 1), (5, 2), (4, 6), (3, 13), (1.8, 175)]   # manual: N.m at stall -> seconds
T_PEAK = 6.0               # manual
ETA = 0.8                  # est, as README / numbers.py
CAN_D, CAN_L = 46.0, 44.0  # manual
H, ETA_PLATE, H_IN = 10.0, 0.7, 5.0       # est, as thermal_v10.py: free convection + radiation; enclosed air
R_INT = (0.5, 1.5, 3.0)    # est bracket, winding -> can (K/W): not in the manual
K_PAD, PAD_T = 3.0, 2.5    # est: 3 W/mK gap pad, mean thickness over the strip where the can is within 3 mm of the spine
H_CONTACT = 2000.0         # est: bolted dry Al-Al contact, W/m2K
T_TOUCH = 60.0             # est: short-contact limit for bare metal a hand meets (IEC 62368-1 TS1, metal, < 1 min)

A_CAN = math.pi * CAN_D * CAN_L * 1e-6 + math.pi * (CAN_D / 2) ** 2 * 1e-6
R_REF = 1.0 / (H * (A_CAN + ETA_PLATE * 2 * 0.070 ** 2))


def solve(G, inject, n):
    """Thermal network: G = {(i, j): W/K}, node -1 = ambient. Returns node temperature rises for 1 W at `inject`."""
    import numpy as np
    A = np.zeros((n, n)); b = np.zeros(n); b[inject] = 1.0
    for (i, j), g in G.items():
        for a, c in ((i, j), (j, i)):
            if a >= 0:
                A[a, a] += g
                if c >= 0:
                    A[a, c] -= g
    return np.linalg.solve(A, b)


def thermal(g):
    """Nodes: 0 can, 1 internal metal (spines + plates + top disc), 2 enclosed air."""
    T, s = g.T, g.size
    # pad strip: where the Ø46 can is within 3 mm of the flat spine at GY
    x = math.sqrt((CAN_D / 2) ** 2 - (G4.GY - 3.0) ** 2) if G4.GY - 3.0 < CAN_D / 2 else 0.0
    a_pad = 2 * x * 41.0 * 1e-6
    g_pad = 2 * K_PAD * a_pad / (PAD_T * 1e-3)
    if g.LITE:   # 4 standoffs: Al conduction in series with two contacts each
        a_sd = 4 * math.pi * (3.5 ** 2 - 1.6 ** 2) * 1e-6
        g_mount = 1.0 / (2.0 / (H_CONTACT * a_sd) + 0.007 / (167 * a_sd))
    else:        # spacer ring
        a_r = math.pi * (23 ** 2 - 17.5 ** 2) * 1e-6
        g_mount = 1.0 / (2.0 / (H_CONTACT * a_r) + 0.007 / (167 * a_r))
    # exposed metal: spine flats (outer face), top disc rim outside the chuk tool plate
    zf_top = (g.ZT - g.W - 0.2) if g.LITE else g.ZD
    if g.SLEEVE:   # the column is the 6061 sleeve, padded to the spines: its outside and the deck ring are exposed metal
        hcol = g.ZT - G4.DECK_T - g.zcol()
        a_flat = (2 * math.pi * g.RCOL * hcol + math.pi * (g.RCOL ** 2 - 26.0 ** 2)) * 1e-6
    else:          # spine flats, outer face
        a_flat = 2 * g.SPW * max(zf_top - g.zflat, 0.0) * 1e-6
    r_disc = 28.5 if g.LITE else g.RCOL - g.W - 0.3
    a_rim = (math.pi * (r_disc ** 2 - 26.0 ** 2) + 2 * math.pi * r_disc * T * (1.0 if g.LITE else 0.0)) * 1e-6
    a_metal_in = 2 * g.SPW * g.ZD * 1e-6 + 2 * (2 * g.PL) * 2 * (G4.GY + T) * 1e-6   # spines' inner faces + plate tops
    shell = sum(it[2].surface_area() for it in g.items if it[0].startswith('shell_')) * 1e-6 / 2.0
    G = {(0, 1): g_pad + g_mount,
         (0, 2): H_IN * (A_CAN - a_pad),
         (1, 2): H_IN * a_metal_in,
         (1, -1): H * (a_flat + a_rim),
         (2, -1): 1.0 / (1.0 / (H_IN * shell) + 1.0 / (H * shell))}
    t = solve(G, 0, 3)
    return dict(R_case=t[0], R_metal=t[1], g_pad=g_pad, g_mount=g_mount, a_flat=a_flat, a_rim=a_rim, shell=shell)


def grip(T, r):
    return T * ETA / (2 * r * 1e-3)          # N per finger


def need(m_kg, mu=0.5, sf=2.0):
    return m_kg * 9.81 * sf / (2 * mu)       # N per finger to hold m_kg between two pads


LEFT = {'gryp': (('lymb pro', 0.39), ('lymb max', 2.39)), 'mini': (('lymb mini', 0.16),)}


def section_thermal(g, rows):
    th = thermal(g)
    p('  heat path (modelled): pads can->spines %.2f W/K, motor mount %.2f W/K; exposed spine flats %.0f cm2, deck rim %.0f cm2, shell %.0f cm2'
      % (th['g_pad'], th['g_mount'], th['a_flat'] * 1e4, th['a_rim'] * 1e4, th['shell'] * 1e4))
    p('  can -> ambient: %.1f K/W enclosed vs %.1f K/W on the manual\'s 70 x 70 plate' % (th['R_case'], R_REF))
    for amb in (25.0, 40.0):
        for ri in R_INT:
            P_ref = (T_LIMIT - T_REF_AMB) / (ri + R_REF)
            P = (T_LIMIT - amb) / (ri + th['R_case'])
            Tc = T_STALL_CONT * math.sqrt(P / P_ref)
            touch = amb + P * th['R_metal']
            rows.append((amb, ri, Tc, grip(Tc, g.R), touch))
            p('  ambient %2.0f C, R_int %.1f K/W: continuous stall %.2f N.m -> %3.0f N/finger; metal at %3.0f C' % (amb, ri, Tc, grip(Tc, g.R), touch))
    worst = min(r[2] for r in rows)
    for amb in (25.0, 40.0):
        P_ref = (T_LIMIT - T_REF_AMB) / (1.5 + R_REF)
        P_t = (T_TOUCH - amb) / th['R_metal']
        Tt = T_STALL_CONT * math.sqrt(P_t / P_ref)
        p('  touch limit (metal <= %.0f C) at %2.0f C ambient: continuous %.2f N.m -> %3.0f N/finger, holds %.2f kg (mu 0.5, SF 2)'
          % (T_TOUCH, amb, Tt, grip(Tt, g.R), grip(Tt, g.R) * 2 * 0.5 / (9.81 * 2)))
    c_heat = sum(m_ for n_, m_, _ in g.mass if 'PA12' not in n_ and 'TPU' not in n_) * 0.85   # J/K: metal + motor, ~0.85 J/gK (est)
    for arm, m in LEFT[g.size]:
        F = need(m)
        T_need = F * 2 * g.R * 1e-3 / ETA
        P_frac = (T_need / worst) ** 2
        p('  %s, %.2f kg payload left: needs %.0f N/finger (mu 0.5, SF 2) = %.2f N.m, %.0f%% of the worst continuous; heat %.0f%% of the limit'
          % (arm, m, F, T_need, 100 * T_need / worst, 100 * P_frac))
        P_need = (T_LIMIT - T_REF_AMB) / (1.5 + R_REF) * (T_need / T_STALL_CONT) ** 2
        t_touch = c_heat * (T_TOUCH - 25.0) / P_need
        p('    at that grip: %.1f W; from cold (25 C) the bare metal reaches %.0f C after ~%.0f min (lumped, no losses: a lower bound)'
          % (P_need, T_TOUCH, t_touch / 60))
    return th


def section_strength(g, cap):
    T, R, RK = g.T, g.R, g.RK
    Tp = min(T_PEAK, cap) if cap else T_PEAK
    p('  torque checked: %.1f N.m %s' % (Tp, '(firmware cap)' if cap else '(EduLite peak, 1 s at stall)'))
    rows = []
    # 1. rack teeth, Lewis (pinion is steel). Ft per mesh = T / (2 r): two meshes share the torque.
    # Racks are 6061-T6, hard anodized (Cam 2026-12-17): tooth bending against 6061's fatigue strength ~96 MPa (5e8 cycles,
    # est) since every grip loads the same teeth; rack bending against yield 276.
    Y_RACK = 0.485                  # Lewis form factor, rack, 20 deg (est, textbook)
    S_TOOTH, S_RACK = 96.0, 276.0
    for lab, Tq in (('continuous 1.1', 1.1), ('175 s 1.8', 1.8), ('checked', Tp)):
        Ft = Tq / (2 * R * 1e-3)
        sig = Ft / (RK * 1.0 * Y_RACK)
        rows.append(('6061 rack teeth, Lewis (%s N.m)' % lab, sig, S_TOOTH))
    F = grip(Tp, R)
    # 2. blade root: F at the pad centre, blade flat in y-z, bending through its thickness T (6061-T6, yield 276)
    zc0 = getattr(g, 'zc0', g.zb0 + 3.0)
    L = zc0 - 1.0 - (g.zk - g.JAW / 2)
    b = g.FW
    t_bl = getattr(g, 'TB', T)
    sig = 6 * F * L / (b * t_bl ** 2)
    rows.append(('blade root bending, %.1f thick, %.0f wide, arm %.0f' % (t_bl, b, L), sig, 276.0))
    # 3. carrier: cantilever from the rack's centre line to the pad centre; section CAR (along travel) x carrier y-width
    yb, ya = (g.TC, 0.0) if hasattr(g, 'TC') else (R + RK - 2, R + 1.2)
    CL = getattr(g, 'CL', g.CAR)
    arm_z = (g.z1 + 0.2 + RK / 2) - (g.zk - g.JAW / 2)
    sig = 6 * F * arm_z / ((yb - ya) * CL ** 2)
    rows.append(('carrier bending, %.2f x %.0f, arm %.0f' % (yb - ya, CL, arm_z), sig, 276.0))
    # 4. rack-end joint (gryp4 fab detail): blade ear + carrier on the rack's end face, 2 flat-head screws (10.9, proof 830) at zr +- dr tapped
    # axially into the rack. The grip moment F * arm_z tips the joint about the rack end's far edge (RK/2 from the centre):
    # the far screw takes T = M (RK/2 + dr) / ((RK/2 - dr)^2 + (RK/2 + dr)^2), plus F/2 direct.
    if hasattr(g, 'dr'):
        FR = g.FR
        AS = {'M2': 2.07, 'M2.5': 3.39, 'M3': 5.03}[FR]           # tensile stress area, ISO 898
        d_ = float(FR[1:])
        M = F * arm_z * 1e-3
        # Envelope: the face may tip about either edge with the direct load in tension (+F/2 per screw) for both.
        zb_, zt_ = g.z1 + 0.2, g.z1 + 0.2 + RK
        Tb = 0.0
        for pv, direct in ((zt_, +F / 2), (zb_, +F / 2)):
            a = sorted(abs(z - pv) * 1e-3 for z in (g.zrs - g.dr, g.zrs + g.dr))
            Tb = max(Tb, M * a[1] / (a[0] ** 2 + a[1] ** 2) + direct)
        rows.append(('rack-end screws, 2x %s 10.9 flat head, tension (moment %.1f N.m)' % (FR, M), Tb / AS, 830.0))
        # thread strip in the 6061 rack: engaged length le, shear area ~ 0.6 pi d le, 6061 shear ~ 0.6 x 276 (est)
        le = getattr(g, 'le_rack', 5.8)
        rows.append(('rack-end thread strip in 6061, %s x %.1f engaged' % (FR, le), Tb / (0.6 * math.pi * d_ * le), 0.6 * 276.0))
    else:
        brg = F / (2 * 3.0 * RK)
        rows.append(('rack-end bolt bearing in 6061, 2x M3 across %g' % RK, brg, 276.0))
    # 4b. primary load path: chuk tool plate -> top disc (4x M3 flat heads tapped into the disc, r 17.5) and top disc ->
    # EduLite back face (4x M3, r 19.25). Load: gripper + 2.4 kg held (lymb max payload left, numbers3), x3 dynamic (est),
    # hanging sideways at the jaw tip. (The stall grip could hold far more than the arm can lift, so the arm sets the load.) Two screws take the moment at lever ~ r. Thread strip in the disc, 6061, engaged = disc T.
    if hasattr(g, 'zrs'):
        m_held = 2.4
        W = (g.total() * 1e-3 + m_held) * 9.81 * 3.0
        Lt = g.seat() - g.zk + g.JAW
        Mt = W * Lt * 1e-3
        Ts = Mt / (2 * 17.5e-3) + W / 4
        rows.append(('tool plate -> top disc, 4x M3 (A2-70), tension (%.1f kg x3 at %.0f mm)' % (W / 9.81 / 3, Lt), Ts / 5.03, 450.0))
        rows.append(('tool plate -> top disc thread strip in 6061, M3 x %.2f engaged' % T, Ts / (0.6 * math.pi * 3.0 * T), 0.6 * 276.0))
        Tb2 = Mt / (2 * 19.25e-3) + W / 4
        rows.append(('top disc -> EduLite back, 3x M3, 3.3 of thread in at worst (housing alloy TBC, 6061 assumed), thread strip', Tb2 / (0.6 * math.pi * 3.0 * 3.3), 0.6 * 276.0))
    # 5. rack bending where it leaves the plates: the pad force's moment about the rack line, carried by the rack
    M = F * arm_z * 1e-3
    sig = 6 * M / ((RK * 1e-3) * (RK * 1e-3) ** 2) / 1e6
    rows.append(('rack bending at the plate edge (moment %.2f N.m)' % M, sig, S_RACK))
    # overhang at full open and jaw-tip deflection at the continuous grip
    x_end = g.XB + g.TRAVEL
    over = max(x_end - g.PLX, 0.0)
    E_POM, I = 69e3, RK ** 4 / 12.0   # 6061 (name kept)
    Fc = grip(1.1, R)
    th = Fc * arm_z * over / (E_POM * I)
    tip = th * (arm_z + over)
    p('  rack overhang past the plates at full open: %.1f mm; jaw-tip give at the continuous grip %.0f N: %.2f mm' % (over, Fc, tip))
    # 6. yaw: grip force at the centre line, rack at y = R + RK/2, reacted over the guided length
    e = R + RK / 2.0
    Lg = min(g.PLX + g.XB, g.RL)
    Ny = F * e / Lg
    p('  yaw: jaw %.0f mm off the rack line -> %.0f N side load on the bar / pinion at %.1f N.m; tip error at 0.1 mm clearance %.2f mm'
      % (e, Ny, Tp, 2 * 0.1 / Lg * (e + 30)))
    if g.LITE:
        Fs = Tp / (4 * 20.75e-3)
        rows.append(('standoff screw shear, reaction %.1f N.m, M3 (A2 / 7075 >= 210 MPa shear)' % Tp, Fs / 5.03, 210.0))
    for nm, s_, a in rows:
        p('  %-62s %6.1f MPa vs %5.0f  %s' % (nm, s_, a, 'ok (SF %.1f)' % (a / s_) if s_ <= a / 1.5 else ('MARGINAL (SF %.1f)' % (a / s_) if s_ <= a else 'FAILS')))


def section_arm(g):
    """Tool CoM below the flange, from the parts list (positions est per part)."""
    zs = {'EduLite': g.zm + 22, 'hub': g.zm - 3, 'spacer': g.z3 + 3.5, 'standoff': g.z3 + 3.5, 'spine': g.ZD / 2,
          'plate': (g.T + g.z2) / 2, 'top disc': g.ZT, 'POM backing': (g.z1 + g.z2) / 2, 'rack': g.z1 + g.RK / 2,
          'pinion': g.z1 + g.RK / 2, '688': 0.0, 'blade': (g.zk + g.ZF0) / 2, 'carrier': (g.zb0 + g.z2) / 2,
          'jaw': (g.zk + g.ZF0) / 2, 'pad': (g.zk + g.ZF0) / 2, 'shell': (g.zb0 + g.ZD) / 2, 'shim': g.ZD + 1,
          'thermal': g.zm + 23, 'magnets': g.z2, 'shell screws': g.z2, 'sleeve': (g.zcol() + g.ZT) / 2, 'deck ring': g.ZT - 1,
          'gap pads': (g.zcol() + g.ZT) / 2}
    m = mz = 0.0
    for name, mass, _ in g.mass:
        z = next((v for k, v in zs.items() if k.lower() in name.lower()), (g.zb0 + g.ZD) / 2)
        m += mass; mz += mass * z
    m += 38; mz += 38 * (g.seat() - 3.5)
    d = g.seat() - mz / m
    grasp = g.seat() - (g.zk - g.JAW / 2)
    p('  tool %.0f g with the tool half; CoM %.0f mm below the chuk flange (est); grasp point %.0f mm below' % (m, d, grasp))
    p('  moment at the flange, tool straight out: %.2f N.m (v2: 576 g at ~45 mm = %.2f N.m, README)' % (m * 9.81e-6 * d, 0.576 * 9.81 * 0.045))
    return m, d, grasp


if __name__ == '__main__':
    caps = {'mini': '3.8'}   # proposed firmware peak cap (gryp: none, the full 6 N.m); GRYP_CAP_NM=gryp=..,mini=.. overrides
    caps.update(dict(kv.split('=') for kv in os.environ.get('GRYP_CAP_NM', '').split(',') if '=' in kv))
    p('gryp D engineering screen (checks4.py). MODELLED; nothing built or measured.')
    p('EduLite 05 (manual): stall %.1f N.m continuous, 1.8 N.m 175 s, 3 N.m 13 s, 6 N.m 1 s on a 70 x 70 Al plate; winding limit %.0f C.'
      % (T_STALL_CONT, T_LIMIT))
    p('No winding resistance in the manual: winding -> can is bracketed at %s K/W (est).' % ', '.join('%g' % r for r in R_INT))
    for size in ('gryp', 'mini'):
        g = G4.Gryp4(size, 0, detail=False)
        g.PLX = getattr(g, 'PLX', g.PL)
        p('')
        p('%s (%s)' % ('gryp' if size == 'gryp' else 'gryp mini', 'lymb pro / max' if size == 'gryp' else 'lymb mini'))
        p(' heat')
        section_thermal(g, [])
        p(' strength')
        section_strength(g, float(caps[size]) if size in caps else None)
        p(' arm side')
        section_arm(g)
    print('\n'.join(OUT))
