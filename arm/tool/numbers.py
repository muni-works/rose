"""chuk + knub + gryp + gryp mini numbers: mass, grip force, stroke, payload left, cost at q1 / q10.
python3 numbers.py > numbers.txt

Sources (label on every figure):
  sheet  = RobStride EL series spec sheet 2026-09-22 (robstride_assets), EduLite 05 page
  manual = EL05 User Manual 260713 (robstride_assets/Product Literature/CAN2.0/EL05)
  repo   = muni-master-plan/hardware/gripper (v2 numbers.txt) or rose fab-v10
  page   = a price read off a vendor page earlier in the project (date given), not re-checked
  est    = my estimate; nothing quoted, nothing ordered"""
G = 9.81

# ---------------------------------------------------------------- EduLite 05 (= EL05)
EL = dict(mass=242, peak=6.0, rated=1.8, stall=1.1, nl_rpm=430)   # sheet + manual
# rated 1.8 N.m is ROTATING at 100 rpm on a 70x70 (manual) / 150x150 (sheet) plate.
# A gripper holds at stall: the sheet's stall table gives 1.1 N.m continuous, 1.8 N.m for 175 s, 3 N.m 13 s.
ETA = 0.8   # rack-and-pinion + guide losses, est

def grip(r_mm, label):
    r = r_mm / 1000
    out = ['%s: pinion pitch r %g mm, EduLite 05 (sheet)' % (label, r_mm)]
    for name, T in (('hold, continuous (stall 1.1)', EL['stall']), ('hold, 175 s (stall 1.8)', 1.8),
                    ('peak 6 N.m, 1 s at stall', EL['peak'])):
        F = T / (2 * r) * ETA
        lift = 2 * 0.5 * F / (G * 2.0)      # mu 0.5, two faces, SF 2
        out.append('  %-30s squeeze/finger %5.0f N  -> holds %4.1f kg (mu 0.5, SF 2)' % (name, F, lift))
    v = EL['nl_rpm'] * 2 * 3.14159 / 60 * r * 1000
    out.append('  jaw speed at no-load: %.0f mm/s per side (cap in firmware to ~100)' % v)
    return out

# ---------------------------------------------------------------- mass tables (g)
# volumes hand-computed from gen_chuk.py / gen_gryp.py geometry (6061 2.70, POM 1.41 g/cm3); unpocketed
CHUK_ARM = {'adapter Ø52x7.5 + Ø62x1.5 shoulder, 6061 (geometry; +1.5 mm for bayonet v2)': 44, 'bayonet ring Ø64, 6061 (geometry)': 19,
           'wave spring 2-turn 0.5x2.8 17-7PH + shim + spiral ring (geometry)': 6, '3x M3 ball plunger (est)': 3, '2x Ø4 datum pins (geometry)': 2,
           '9-pos pogo block + eFuse strip PCB (est)': 8}
CHUK_TOOL = {'tool plate Ø52x5 + 3 lugs, 6061 (geometry)': 30, 'pad strip PCB + 4x M3 (est)': 4}

GRYP = {   # gen_gryp.py: v2 (repo) with the buildable drive; deltas marked
    'v2 side/top/palm plates, plate_l window split (repo + geometry)': 108 + 33 + 22 - 22 + 4,
    'fingers (repo)': 27, 'flat alu tips (repo)': 17, 'EduLite 05 (sheet)': 242,
    'cam + magnets + dowels + fasteners (repo)': 29,
    'POM m1 racks 10x10x72 x2 (geometry; was alu 10 g)': 20,
    'steel m1 20T pinion, face 10, Ø8 shaft (est; was 15 g)': 22,
    'hub disc Ø32x6 6061 (geometry)': 13,
    'EduLite spacer ring Ø46/Ø35x7 6061 (geometry)': 13,
    '688ZZ bearing (est)': 3,
    '2x guide bar 70x50 framed + POM rub strips (geometry)': 25,
    'plate_top Ø61 lobe + 6x M3 removed (geometry)': -14,
}
MINI = {   # first sizing, not drawn: 2.0 mm 5052, 60 mm stroke, same drive pattern as gryp at r 8
    'EduLite 05 (sheet)': 242, 'side/top/palm plates 2 mm (est)': 42, 'fingers + tips (est)': 16,
    'POM m1 racks 8x8x48 x2 (est)': 9, 'steel m1 16T pinion + Ø8 shaft (est)': 12,
    'hub disc + spacer ring (est)': 22, '688ZZ bearing (est)': 3, '2x guide bars (est)': 14, 'fasteners (est)': 8,
}
def tot(d): return sum(d.values())

# ---------------------------------------------------------------- knub ball (gen_chuk.py --knub D): one PA12 print
import math
PA12 = 1.01   # g/cm3, MJF PA12
def knub_mass(D, w=2.0, cut=6.0):
    """hollow ball, wall w, top cap above the plate cut off (ball top sits `cut` mm into the 5 mm plate),
    + Ø52x5 plate with 3 lugs (solid print) + 2 steel datum bushings + nothing else (no pads: passive)."""
    def cap(r, h): return math.pi * h * h * (3 * r - h) / 3          # spherical cap volume
    R, r = D / 2, D / 2 - w
    hcut = cut + 5.0                                                  # cap height removed above the plate bottom
    shell = (4 / 3 * math.pi * (R**3 - r**3) - (cap(R, hcut) - cap(r, max(hcut - w, 0)))) / 1000
    plate = (math.pi * 24**2 * 5 + math.pi * 8**2 * 1.5 + 3 * 40 / 360 * math.pi * (28.1**2 - 23.5**2) * 1.65) / 1000   # chuk v3 plate
    return round(shell * PA12 + plate * PA12 + 2)                     # +2 g bushings + bore inserts (est)
KNUB_D = {'mini': 64, 'lymb': 72, 'pro': 84}   # mini = chuk OD (Ø64) so it reads as a ball, not a cap; est

# ---------------------------------------------------------------- costs (USD) per unit: (q1, q10, label)
C_CHUK_ARM = {'adapter + ring, turned 6061, black anodized (outsourced)': (45, 16, 'est; anodize assumed in'), 'wave spring (2-turn, likely made to order) + shim + spiral ring': (18, 7, 'est'), '3x M3 ball plunger': (6, 3, 'est'),
             'pogo block 9-pos (Mill-Max class)': (14, 8, 'est'), 'datum pins + screws': (3, 1, 'est'),
             'load-switch PCB (60 V eFuse, assembled)': (20, 7, 'est')}
C_CHUK_TOOL = {'tool plate, turned 6061': (20, 7, 'est'), 'pad PCB (ENIG, gold pads)': (6, 2, 'est'),
              'bushings + screws': (2, 1, 'est')}
C_GRYP = {'EduLite 05': (82, 75, 'page OpenELAB Oct 20 / q10 est; sheet list price CNY 299'),
          'sheet plates + fingers, in-house 4040': (12, 8, 'est'),
          'POM m1 racks x2': (8, 5, 'est'), 'steel m1 20T pinion with hub': (14, 9, 'est'),
          'hub disc + spacer ring (turned) + Ø8 shaft + 688ZZ': (22, 9, 'est'),
          'guide bars (4040) + POM rub strips': (6, 3, 'est'), 'tips (flat set)': (8, 4, 'est'),
          'UVC cam 12x12': (15, 10, 'est'), 'magnets, dowels, fasteners': (8, 5, 'est')}
C_KNUB = {'PA12 MJF print, one piece (ball + plate + lugs)': (25, 12, 'est'), '2 steel datum bushings': (2, 1, 'est')}
C_MINI = {'EduLite 05': (82, 75, 'page OpenELAB Oct 20 / q10 est'), 'sheet parts': (8, 5, 'est'),
          'POM racks + 16T pinion + hub + spacer + bearing': (35, 19, 'est'), 'guide bars + rub strips': (5, 3, 'est'),
          'tips + fasteners': (8, 4, 'est')}

def cost(d): return sum(v[0] for v in d.values()), sum(v[1] for v in d.values())

def table(title, d, unit='g'):
    out = [title]
    for k, v in d.items(): out.append('  %-58s %6s %s' % (k, v, unit))
    out.append('  %-58s %6s %s' % ('TOTAL', tot(d), unit))
    return out

# ---------------------------------------------------------------- chuk v3 (lens mount, gen_chuk3.py), proposed
import math as _m
def _leaf(P=100.0, L=14.9, w=3.2, t=0.75, E=193e3):
    I = w * t**3 / 12
    return dict(k_point=48 * E * I / L**3, k_udl=384 * E * I / (5 * L**3),
                s_point=P * L / 4 * (t / 2) / I, s_udl=P * L / 8 * (t / 2) / I)
CHUK3_ARM = {'adapter Ø60x10, disc + skirt + 3 claws, 6061 black anodized (geometry, unpocketed)': 46,
             '3 leaf springs 17-7PH 0.75x3.2x15 (geometry)': 1, 'latch pin Ø3 + spring + release button (est)': 2,
             '7 pogo pins + eFuse/contact PCB (est)': 6}
CHUK3_TOOL = {'tool plate Ø48x5 + Ø16 spigot + 3 lugs, 6061 (geometry)': 26, 'arc pads (ENIG on a thin PCB ring) (est)': 1}
C_CHUK3_ARM = {'adapter, turned + milled claws, anodized': (55, 20, 'est'), '3 leaf springs (laser cut + formed)': (9, 3, 'est'),
               'latch pin, spring, button': (8, 3, 'est'), '7 pogo pins': (10, 6, 'est'), 'eFuse/contact PCB': (20, 7, 'est')}
C_CHUK3_TOOL = {'tool plate, turned': (18, 6, 'est'), 'arc-pad PCB ring': (6, 2, 'est')}

L = []
L += table('chuk arm half (stays on the arm; counted in arm mass)', CHUK_ARM)
L += table('chuk tool half (on every tool; counts against payload)', CHUK_TOOL)
L.append('  bare v10 tool-flange disc it replaces: Ø61 x 3.175 5052 ~ 24 g (geometry) -> arm grows ~%d g' % (tot(CHUK_ARM) - 24))
L.append('')
L += table('gryp (v2 made buildable), without the chuk tool half', GRYP)
L += table('gryp mini (first sizing), without the chuk tool half', MINI)
L.append('')
L += grip(10, 'gryp'); L += ['  stroke 50 mm/side, 0-100 mm opening (v2 geometry kept); racks 72 = travel + 2r + 2']
L += grip(8, 'gryp mini'); L += ['  stroke 30 mm/side, 0-60 mm opening']
L.append('')
g_tool, m_tool = tot(GRYP) + tot(CHUK3_TOOL), tot(MINI) + tot(CHUK3_TOOL)   # chuk v3 tool half (Cam 2026-12-18)
L.append('knub ball (gen_chuk3.py --knub D, v3 plate; PA12, 2 mm wall, mounts on the chuk like any tool, no pads):')
for arm, D in KNUB_D.items(): L.append('  %-5s Ø%d  %3d g (geometry, PA12 1.01)' % (arm, D, knub_mass(D)))
L.append('')
L.append('payload left (kg) at the chuk (published, continuous, straight out) after each end effector; chuk arm half counted in the arm:')
L.append('  %-5s %6s %12s %14s %14s %16s' % ('arm', 'publ', 'bare chuk', 'knub ball', 'gryp %d g' % g_tool, 'gryp mini %d g' % m_tool))
for arm, p in (('mini', 0.6), ('lymb', 1.0), ('pro', 3.0)):
    k = knub_mass(KNUB_D[arm])
    L.append('  %-5s %6.2f %12.2f %9.2f (%2dg) %14.2f %16.2f' % (arm, p, p, p - k / 1000, k, p - g_tool / 1000, p - m_tool / 1000))
L.append('  (the chuk v3 arm half adds ~%d g past the bare disc: re-run each arm\'s payload model with it; not done here)' % (tot(CHUK3_ARM) - 24))
L.append('')
L.append('cost per unit, USD (q1 / q10); every line is est unless labelled:')
for title, d in (('chuk arm half', C_CHUK_ARM), ('chuk tool half', C_CHUK_TOOL), ('gryp mechanics+motor', C_GRYP), ('gryp mini mechanics+motor', C_MINI), ('knub ball (any size)', C_KNUB)):
    a, b = cost(d); L.append('  %-28s %5d / %4d' % (title, a, b))
na, nb = cost(C_CHUK_ARM); ta, tb = cost(C_CHUK_TOOL); ga, gb = cost(C_GRYP); ma, mb = cost(C_MINI)
L.append('  %-28s %5d / %4d   (price ~$399 est)' % ('gryp incl. tool half', ga + ta, gb + tb))
L.append('  %-28s %5d / %4d   (price ~$249 est)' % ('gryp mini incl. tool half', ma + ta, mb + tb))
L.append('  %-28s %5d / %4d   vs spec\'s tool changer $15-25: +$%d-%d per arm at q10' % ('chuk per arm (arm half)', na, nb, nb - 25, nb - 15))
print('\n'.join(L))
lf = _leaf()
_i3 = len(L)
L += ['', 'chuk v3 (lens mount, gen_chuk3.py) - PROPOSED, v2 still the drawn design until Cam picks:']
L += table('  chuk3 arm half', CHUK3_ARM) + table('  chuk3 tool half', CHUK3_TOOL)
a3, b3 = cost(C_CHUK3_ARM); c3, d3 = cost(C_CHUK3_TOOL)
L.append('  cost q1/q10: arm half %d / %d, tool half %d / %d (est)  vs v2 %d / %d and %d / %d' % (a3, b3, c3, d3, na, nb, ta, tb))
L.append('  leaf spring (each, 100 N for 300 N clamp): rate %.0f-%.0f N/mm (point..spread load), stress %.0f-%.0f MPa (17-7PH CH900)'
         % (lf['k_point'], lf['k_udl'], lf['s_udl'], lf['s_point']))
L.append('  twist to lock: ~%.1f N.m friction at the lugs (mu 0.15, r 26) - RS00 and EduLite J7 both have margin' % (300 * 0.15 * 0.026))
print('\n'.join(L[_i3:]))
