"""nub + gryp + gryp mini numbers: mass, grip force, stroke, payload left, cost at q1 / q10.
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
                    ('peak 6 N.m, ~1 s', EL['peak'])):
        F = T / (2 * r) * ETA
        lift = 2 * 0.5 * F / (G * 2.0)      # mu 0.5, two faces, SF 2
        out.append('  %-30s squeeze/finger %5.0f N  -> holds %4.1f kg (mu 0.5, SF 2)' % (name, F, lift))
    v = EL['nl_rpm'] * 2 * 3.14159 / 60 * r * 1000
    out.append('  jaw speed at no-load: %.0f mm/s per side (cap in firmware to ~100)' % v)
    return out

# ---------------------------------------------------------------- mass tables (g)
NUB_ARM = {'adapter Ø52x6 6061 (pockets)': 22, 'bayonet ring 6061': 14, 'wave spring': 2,
           'pogo block 7-pos + 2 datum pins': 5, 'load-switch PCB + harness clamp': 6}          # est
NUB_TOOL = {'tool plate Ø43x5 6061 + lugs': 14, 'pad PCB + bushings': 4}                           # est

GRYP = {   # v2 (repo 485 g) with the buildable drive; deltas marked
    'v2 side/top/palm plates, windows (repo)': 108 + 33 + 22 - 22,
    'fingers (repo)': 27, 'flat alu tips (repo)': 17, 'EduLite 05 (sheet)': 242,
    'cam + magnets + dowels + fasteners (repo)': 29,
    'POM m1 racks 10x10x68 x2 (was alu 10 g)': 19,
    'steel m1 20T pinion, hub, Ø8 shaft (was 15 g)': 20,
    'pinion hub disc Ø32x6 6061 on EL05 output (new)': 13,
    '688ZZ outboard bearing (new)': 3,
    'MGN7 rail 110 + 2x MGN7H carriages (new; fingers had no guide)': 44,
    'top plate -> nub tool plate (drop Ø61 lobe + 6x M3)': -14,
}
MINI = {   # first sizing: 2.0 mm 5052, 60 mm stroke total, one MGN7 rail; ROUGH
    'EduLite 05 (sheet)': 242, 'side plates 2x 50x60x2 + palm': 42, 'fingers 2x 14x55x2 + tips': 16,
    'POM m1 racks 8x8x48 x2': 9, 'steel m1 16T pinion + hub + shaft': 14, '688ZZ bearing': 3,
    'MGN7 rail 80 + 2x MGN7H': 38, 'fasteners': 8,
}

def tot(d): return sum(d.values())

# ---------------------------------------------------------------- costs (USD) per unit: (q1, q10, label)
C_NUB_ARM = {'adapter + ring, turned 6061 (outsourced)': (45, 16, 'est'), 'wave spring': (4, 2, 'est'),
             'pogo block 7-pos (Mill-Max class)': (12, 7, 'est'), 'datum pins + screws': (3, 1, 'est'),
             'load-switch PCB (60 V eFuse, assembled)': (20, 7, 'est')}
C_NUB_TOOL = {'tool plate, turned 6061': (20, 7, 'est'), 'pad PCB (ENIG, gold pads)': (6, 2, 'est'),
              'bushings + screws': (2, 1, 'est')}
C_GRYP = {'EduLite 05': (82, 75, 'page OpenELAB Oct 20 / q10 est'),
          'sheet plates + fingers, in-house 4040': (12, 8, 'est'),
          'POM m1 racks x2': (8, 5, 'est'), 'steel m1 20T pinion with hub': (14, 9, 'est'),
          'hub disc (turned) + Ø8 shaft + 688ZZ': (15, 6, 'est'),
          'MGN7 rail + 2 carriages': (22, 15, 'est'), 'tips (flat set)': (8, 4, 'est'),
          'UVC cam 12x12': (15, 10, 'est'), 'magnets, dowels, fasteners': (8, 5, 'est')}
C_MINI = {'EduLite 05': (82, 75, 'page OpenELAB Oct 20 / q10 est'), 'sheet parts': (8, 5, 'est'),
          'POM racks + 16T pinion + hub + bearing': (28, 16, 'est'), 'MGN7 rail + 2 carriages': (20, 13, 'est'),
          'tips + fasteners': (8, 4, 'est')}

def cost(d): return sum(v[0] for v in d.values()), sum(v[1] for v in d.values())

def table(title, d, unit='g'):
    out = [title]
    for k, v in d.items(): out.append('  %-58s %6s %s' % (k, v, unit))
    out.append('  %-58s %6s %s' % ('TOTAL', tot(d), unit))
    return out

L = []
L += table('nub arm half (stays on the arm; counted in arm mass)', NUB_ARM)
L += table('nub tool half (on every tool; counts against payload)', NUB_TOOL)
L.append('  bare v10 tool-flange disc it replaces: Ø61 x 3.175 5052 ~ 24 g (repo) -> arm grows ~%d g' % (tot(NUB_ARM) - 24))
L.append('')
L += table('gryp (v2 made buildable), without the nub tool half', GRYP)
L += table('gryp mini (first sizing), without the nub tool half', MINI)
L.append('')
L += grip(10, 'gryp'); L += ['  stroke 50 mm/side, 0-100 mm opening (repo v2 geometry kept)']
L += grip(8, 'gryp mini'); L += ['  stroke 30 mm/side, 0-60 mm opening']
L.append('')
g_tool, m_tool = tot(GRYP) + tot(NUB_TOOL), tot(MINI) + tot(NUB_TOOL)
L.append('payload left at the flange (published, continuous, straight out) after gripper + nub tool half:')
L.append('  %-9s %8s %14s %14s' % ('arm', 'publ kg', 'gryp %d g' % g_tool, 'gryp mini %d g' % m_tool))
for arm, p in (('mini', 0.6), ('lymb', 1.0), ('pro', 3.0)):
    L.append('  %-9s %8.2f %14.2f %14.2f' % (arm, p, p - g_tool / 1000, p - m_tool / 1000))
L.append('  (the nub arm half adds ~%d g past the bare disc: re-run each arm\'s payload model with it; not done here)' % (tot(NUB_ARM) - 24))
L.append('')
L.append('cost per unit, USD (q1 / q10); every line is est unless labelled:')
for title, d in (('nub arm half', C_NUB_ARM), ('nub tool half', C_NUB_TOOL), ('gryp mechanics+motor', C_GRYP), ('gryp mini mechanics+motor', C_MINI)):
    a, b = cost(d); L.append('  %-28s %5d / %4d' % (title, a, b))
na, nb = cost(C_NUB_ARM); ta, tb = cost(C_NUB_TOOL); ga, gb = cost(C_GRYP); ma, mb = cost(C_MINI)
L.append('  %-28s %5d / %4d   (price ~$399 est)' % ('gryp incl. tool half', ga + ta, gb + tb))
L.append('  %-28s %5d / %4d   (price ~$249 est)' % ('gryp mini incl. tool half', ma + ta, mb + tb))
L.append('  %-28s %5d / %4d   vs spec\'s nub $15-25: +$%d-%d per arm at q10' % ('nub per arm (arm half)', na, nb, nb - 25, nb - 15))
print('\n'.join(L))
