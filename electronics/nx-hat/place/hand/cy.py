"""Courtyard map of a board window (both sides) for floorplanning.

    cy.py board.kicad_pcb x0 y0 x1 y1 out.svg [REF ...]

Front courtyards outlined red, back courtyards filled blue, named refs yellow,
board edge white, 1 mm grid. Prints each part in the window: ref side x y rot w h value.
"""
import os, sys
import pcbnew

b = pcbnew.LoadBoard(sys.argv[1])
x0, y0, x1, y1 = map(float, sys.argv[2:6])
out, HL = sys.argv[6], set(sys.argv[7:])
mm = pcbnew.ToMM
S = float(os.environ.get('VIEW_S', 20))


def X(x): return (x - x0) * S
def Y(y): return (y - y0) * S


W, H = X(x1), Y(y1)
el = ['<rect width="%g" height="%g" fill="#111"/>' % (W, H)]
for i in range(int(x0), int(x1) + 1):
    el.append('<line x1="%g" y1="0" x2="%g" y2="%g" stroke="%s"/>' % (X(i), X(i), H, '#555' if i % 5 == 0 else '#262626'))
    if i % 5 == 0:
        el.append('<text x="%g" y="10" fill="#aaa" font-size="10">%d</text>' % (X(i) + 1, i))
for j in range(int(y0), int(y1) + 1):
    el.append('<line x1="0" y1="%g" x2="%g" y2="%g" stroke="%s"/>' % (Y(j), W, Y(j), '#555' if j % 5 == 0 else '#262626'))
    if j % 5 == 0:
        el.append('<text x="1" y="%g" fill="#aaa" font-size="10">%d</text>' % (Y(j) - 1, j))
rows = []
for f in b.GetFootprints():
    side = 'F' if f.GetLayer() == pcbnew.F_Cu else 'B'
    cl = pcbnew.F_CrtYd if side == 'F' else pcbnew.B_CrtYd
    cy = f.GetCourtyard(cl)
    bb = cy.BBox() if cy.OutlineCount() else f.GetBoundingBox(False)
    bx, by, bw, bh = mm(bb.GetX()), mm(bb.GetY()), mm(bb.GetWidth()), mm(bb.GetHeight())
    if bx > x1 or by > y1 or bx + bw < x0 or by + bh < y0:
        continue
    r = f.GetReference()
    hl = r in HL
    if side == 'B':
        el.append('<rect x="%g" y="%g" width="%g" height="%g" fill="%s" opacity="0.55"/>' % (
            X(bx), Y(by), bw * S, bh * S, '#ee3' if hl else '#36c'))
    else:
        el.append('<rect x="%g" y="%g" width="%g" height="%g" fill="none" stroke="%s" stroke-width="2"/>' % (
            X(bx), Y(by), bw * S, bh * S, '#ee3' if hl else '#e44'))
    el.append('<text x="%g" y="%g" fill="%s" font-size="%d">%s</text>' % (
        X(bx + bw / 2) - 8, Y(by + bh / 2) + 4, '#ff0' if hl else ('#fbb' if side == 'F' else '#cdf'), 11 if hl else 9, r))
    p = f.GetPosition()
    rows.append('%-6s %s %6.2f %6.2f r%4.0f  bb %.2f,%.2f..%.2f,%.2f  %s' % (
        r, side, mm(p.x), mm(p.y), f.GetOrientationDegrees(), bx, by, bx + bw, by + bh, f.GetValue()[:22]))
for d in b.GetDrawings():
    if d.GetLayer() == pcbnew.Edge_Cuts and d.GetShape() == pcbnew.SHAPE_T_SEGMENT:
        a, c = d.GetStart(), d.GetEnd()
        el.append('<line x1="%g" y1="%g" x2="%g" y2="%g" stroke="#fff" stroke-width="2"/>' % (X(mm(a.x)), Y(mm(a.y)), X(mm(c.x)), Y(mm(c.y))))
    elif d.GetLayer() == pcbnew.Edge_Cuts:
        bb = d.GetBoundingBox()
        el.append('<rect x="%g" y="%g" width="%g" height="%g" fill="none" stroke="#fff" stroke-width="2"/>' % (
            X(mm(bb.GetX())), Y(mm(bb.GetY())), mm(bb.GetWidth()) * S, mm(bb.GetHeight()) * S))
open(out, 'w').write('<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d">%s</svg>' % (W, H, ''.join(el)))
print('\n'.join(sorted(rows)))
