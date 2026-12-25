"""gryp v3 mass, payload left and cost, next to the v2 figures in numbers.txt. Everything is modelled or estimated.

    uv run -q --with numpy --with manifold3d python -P numbers3.py > numbers3.txt
"""
import os, sys
import numpy   # before the path insert: this folder's numbers.py shadows the stdlib module numpy needs
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gryp3 as G
import gryp4

TOOL_HALF = 34                                   # chuk v2 tool half (numbers.txt)
TOOL_HALF3 = 27                                  # chuk v3 tool half (rose claude/gryp-nub numbers.txt, Cam picked v3 2026-12-18)
V2 = {'gryp': 542, 'mini': 368}                  # numbers.txt, without the tool half (mini: first sizing, not drawn)
V2_COST = {'gryp': (203, 138), 'mini': (166, 116)}   # incl. tool half, q1 / q10
PUB = (('lymb mini', 'mini', 0.6), ('lymb pro', 'lymb', 1.0), ('lymb max', 'pro', 3.0))   # shop name, design-file name, published kg
DC = {   # cost change vs v2, USD (q1, q10), all est
    'gryp': {'shell, 2 halves, PA12 MJF dyed black (rmfg)': (30, 14), 'jaws x2 PA12 MJF + TPU pads': (14, 6),
             'black anodize on 7 laser-cut parts (SendCutSend)': (18, 8), 'EduLite end cap + thermal pad': (5, 2),
             'shim ring under the tool plate': (4, 2), 'heat-set inserts + screws': (2, 1),
             'flat alu tips, no longer made': (-8, -4), 'palm plate, no longer made': (-2, -1)},
    'mini': {'shell, 2 halves, PA12 MJF dyed black (rmfg)': (24, 11), 'jaws x2 PA12 MJF + TPU pads': (12, 5),
             'black anodize on 7 laser-cut parts (SendCutSend)': (14, 6), 'EduLite end cap + thermal pad': (5, 2),
             'shim ring under the tool plate': (4, 2), 'heat-set inserts + screws': (2, 1), 'alu tips, no longer made': (-4, -2)},
}
out, tot = [], {}
for size in ('gryp', 'mini'):
    g = G.Gryp(size)
    out.append('%s v3, without the chuk tool half' % ('gryp' if size == 'gryp' else 'gryp mini'))
    for line, grams, how in g.mass:
        out.append('  %-70s %6.1f g  (%s)' % (line, grams, how))
    t = g.total(); tot[size] = t
    skin = sum(m for l, m, _ in g.mass if l.startswith(('shell', 'jaw', 'pad', 'EduLite end cap')))
    shim = sum(m for l, m, _ in g.mass if l.startswith('shim'))
    out.append('  %-70s %6.0f g' % ('TOTAL', t))
    out.append('  with the tool half: %.0f g. v2: %d g. change %+.0f g (%+.1f%%)' % (t + TOOL_HALF, V2[size] + TOOL_HALF, t - V2[size], 100 * (t - V2[size]) / (V2[size] + TOOL_HALF)))
    out.append('  of which: skin (shell, jaws, pads, end cap, inserts) %.0f g; shim ring %.0f g (a fit fix, not looks); frame and tips %+.0f g' % (skin, shim, t - V2[size] - skin - shim))
    out.append('  envelope: body %.0f wide x %.0f deep x %.0f tall, EduLite stands %.0f past the +Y face; jaws reach %.0f below the body' % (
        2 * g.HX, 2 * g.HY, g.ZD - g.ZB, g.Y_EL + 45 - g.HY, g.ZB - (g.ZF0 - 6)))
    out.append('')
out.append('unchanged from v2 (numbers.txt): stroke, pinion radius, grip force table, chuk interface, EduLite 05')
out.append('')
out.append('payload left (kg) at the chuk, published, continuous, straight out:')
out.append('  %-10s %5s %14s %14s %16s %16s' % ('arm', 'publ', 'gryp v2 576', 'gryp v3 %.0f' % (tot['gryp'] + 34), 'gryp mini v2 402', 'gryp mini v3 %.0f' % (tot['mini'] + 34)))
for shop, _, p in PUB:
    out.append('  %-10s %5.2f %14.2f %14.2f %16.2f %16.2f' % (shop, p, p - 0.576, p - (tot['gryp'] + 34) / 1000, p - 0.402, p - (tot['mini'] + 34) / 1000))
out.append('  (gryp fits lymb pro and max; gryp mini fits lymb mini)')
out.append('')
out.append('cost per unit incl. tool half, USD (q1 / q10), all est:')
for size in ('gryp', 'mini'):
    a = sum(v[0] for v in DC[size].values()); b = sum(v[1] for v in DC[size].values())
    for k, v in DC[size].items():
        out.append('  %-58s %+4d / %+4d' % (k, v[0], v[1]))
    out.append('  %-58s %4d / %4d   (v2 %d / %d, change %+d / %+d)' % ('gryp' if size == 'gryp' else 'gryp mini', V2_COST[size][0] + a, V2_COST[size][1] + b, V2_COST[size][0], V2_COST[size][1], a, b))
    out.append('')
out.append('direction D "wrist" (gryp4.py): motor on the tool axis')
for size in ('gryp', 'mini'):
    g = gryp4.Gryp4(size)
    out.append('%s v4, without the chuk tool half' % ('gryp' if size == 'gryp' else 'gryp mini'))
    for line, grams, how in g.mass:
        out.append('  %-70s %6.1f g  (%s)' % (line, grams, how))
    t = g.total()
    out.append('  %-70s %6.0f g' % ('TOTAL', t))
    out.append('  with the chuk v3 tool half: %.0f g. v2 on the v2 chuk: %d g. change %+.0f g' % (t + TOOL_HALF3, V2[size] + TOOL_HALF, t + TOOL_HALF3 - V2[size] - TOOL_HALF))
    out.append('  envelope: column Ø%.0f, crossbar %.0f wide x %.0f deep; chuk flange to bar bottom %.0f, to jaw tip %.0f' % (
        2 * g.RCOL, 2 * g.HX, 2 * g.HY, g.seat() - g.zb0, g.seat() - (g.ZF0 - 6)))
    c = {'gryp': (72, 32), 'mini': (58, 26)}[size]   # shell, jaws + pads, anodize, carriers, standoffs, inserts, gap pads, Al racks, gryp sleeve + deck ring, less the alu tips: all est
    out.append('  cost incl. tool half, q1 / q10 (est): %d / %d  (v2 %d / %d)' % (V2_COST[size][0] + c[0], V2_COST[size][1] + c[1], V2_COST[size][0], V2_COST[size][1]))
    out.append('  payload left: ' + ', '.join('%s %.2f kg' % (shop, p - (t + TOOL_HALF3) / 1000) for shop, _, p in PUB if (shop == 'lymb mini') == (size == 'mini')))
    out.append('')
print('\n'.join(out))
