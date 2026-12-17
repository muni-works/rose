"""Ratsnest render of a placed (unrouted) board: courtyards (top orange, back blue) and per-net
minimum-spanning air-wires; plane nets (GND, +3V3) and GND_ISO left out.
    <KiCad python> place/ratsnest.py place/nerv_placed.kicad_pcb place/ratsnest.svg"""
import math, sys, collections, pcbnew
b = pcbnew.LoadBoard(sys.argv[1]); mm = pcbnew.ToMM
bb = b.GetBoardEdgesBoundingBox(); W, H = mm(bb.GetWidth()), mm(bb.GetHeight()); ox, oy = mm(bb.GetX()), mm(bb.GetY())
S = 10.0
out = ['<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="-2 -2 %g %g">' % ((W + 4) * S, (H + 4) * S, W + 4, H + 4),
       '<rect x="-2" y="-2" width="%g" height="%g" fill="white"/>' % (W + 4, H + 4),
       '<rect x="0" y="0" width="%g" height="%g" fill="#f4f1ea" stroke="black" stroke-width="0.15"/>' % (W, H)]
for fp in b.GetFootprints():
    back = fp.IsFlipped()
    cy = fp.GetCourtyard(pcbnew.B_CrtYd if back else pcbnew.F_CrtYd)
    r = cy.BBox() if cy.OutlineCount() else fp.GetBoundingBox(False)
    col = '#3a6ea5' if back else '#e8731a'
    out.append('<rect x="%.2f" y="%.2f" width="%.2f" height="%.2f" fill="%s" fill-opacity="0.18" stroke="%s" stroke-width="0.08"/>'
               % (mm(r.GetX()) - ox, mm(r.GetY()) - oy, mm(r.GetWidth()), mm(r.GetHeight()), col, col))
    p = fp.GetPosition()
    out.append('<text x="%.2f" y="%.2f" font-size="0.9" font-family="monospace" fill="%s">%s</text>' % (mm(p.x) - ox, mm(p.y) - oy, col, fp.GetReference()))
nets = collections.defaultdict(list)
for pad in b.GetPads():
    n = pad.GetNetname()
    if n and n not in ('GND', '+3V3', 'GND_ISO') and not n.startswith('unconnected'):
        q = pad.GetPosition(); nets[n].append((mm(q.x) - ox, mm(q.y) - oy))
total = 0.0
hv = {'VIN_IN', 'VIN', 'VIN_S', 'VBUS', 'BRK_R', 'PC_S'}
for n, pts in nets.items():
    seen, rest = [pts[0]], pts[1:]
    while rest:                      # Prim
        d, i, j = min((math.dist(a, c), i, j) for i, a in enumerate(seen) for j, c in enumerate(rest))
        a, c = seen[i], rest[j]; total += d
        out.append('<line x1="%.2f" y1="%.2f" x2="%.2f" y2="%.2f" stroke="%s" stroke-width="%s"/>' % (a[0], a[1], c[0], c[1], '#c00' if n in hv else '#333', '0.12' if n in hv else '0.05'))
        seen.append(rest.pop(j))
out.append('<text x="1" y="%.1f" font-size="1.6" font-family="monospace">nerv v0.3 placement study %gx%g mm - ratsnest %.0f mm (red: 48 V nets). NOT FOR FAB</text>' % (H + 1.6, W, H, total))
out.append('</svg>')
open(sys.argv[2], 'w').write('\n'.join(out))
print('air-wire %.0f mm over %d nets' % (total, len(nets)))
