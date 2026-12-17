"""Draw a window of the board as SVG (then PNG) for hand routing.

    view.py board.kicad_pcb x0 y0 x1 y1 out.svg [NET ...]

Signal layers in colour (F red, In2 orange, In5 purple, B blue), planes not drawn,
the named nets bright green with their pads ringed, a 1 mm grid with labels.
Also prints every item in the window as text (pads with net, tracks, vias).
"""
import sys
import pcbnew

b = pcbnew.LoadBoard(sys.argv[1])
x0, y0, x1, y1 = map(float, sys.argv[2:6])
out = sys.argv[6]
HL = set(sys.argv[7:])
mm = pcbnew.ToMM
S = float(__import__('os').environ.get('VIEW_S', 40))   # px per mm
COL = {pcbnew.F_Cu: '#d33', pcbnew.In2_Cu: '#e90', pcbnew.In5_Cu: '#a3c', pcbnew.B_Cu: '#36d'}
NAME = {pcbnew.F_Cu: 'F', pcbnew.In2_Cu: 'In2', pcbnew.In5_Cu: 'In5', pcbnew.B_Cu: 'B'}


def X(x): return (x - x0) * S
def Y(y): return (y - y0) * S


def inwin(x, y, m=0.5):
    return x0 - m <= x <= x1 + m and y0 - m <= y <= y1 + m


W, H = X(x1), Y(y1)
el = ['<rect width="%g" height="%g" fill="#111"/>' % (W, H)]
for i in range(int(x0), int(x1) + 1):
    el.append('<line x1="%g" y1="0" x2="%g" y2="%g" stroke="#333" stroke-width="1"/>' % (X(i), X(i), H))
    el.append('<text x="%g" y="10" fill="#888" font-size="10">%d</text>' % (X(i) + 1, i))
for j in range(int(y0), int(y1) + 1):
    el.append('<line x1="0" y1="%g" x2="%g" y2="%g" stroke="#333" stroke-width="1"/>' % (Y(j), W, Y(j)))
    el.append('<text x="1" y="%g" fill="#888" font-size="10">%d</text>' % (Y(j) - 1, j))
txt = []
order = [pcbnew.In5_Cu, pcbnew.In2_Cu, pcbnew.B_Cu, pcbnew.F_Cu]
tracks = [t for t in b.GetTracks()]
for L in order:
    for z in b.Zones():
        if z.GetLayer() != L:
            continue
        fp = z.GetFilledPolysList(L)
        hl = z.GetNetname() in HL
        for i in range(fp.OutlineCount()):
            o = fp.Outline(i)
            pts = ' '.join('%g,%g' % (X(mm(o.CPoint(k).x)), Y(mm(o.CPoint(k).y))) for k in range(o.PointCount()))
            el.append('<polygon points="%s" fill="%s" opacity="0.35"/>' % (pts, '#3f3' if hl else COL[L]))
        bb = z.GetBoundingBox()
        txt.append('Z %-4s %-14s %s (%.2f,%.2f)-(%.2f,%.2f)' % (NAME[L], z.GetNetname(), z.GetZoneName(), mm(bb.GetX()), mm(bb.GetY()), mm(bb.GetRight()), mm(bb.GetBottom())))
    for t in tracks:
        if t.Type() != pcbnew.PCB_TRACE_T or t.GetLayer() != L:
            continue
        a, c = t.GetStart(), t.GetEnd()
        ax, ay, cx, cy = mm(a.x), mm(a.y), mm(c.x), mm(c.y)
        if not (inwin(ax, ay) or inwin(cx, cy)):
            continue
        hl = t.GetNetname() in HL
        el.append('<line x1="%g" y1="%g" x2="%g" y2="%g" stroke="%s" stroke-width="%g" stroke-linecap="round" opacity="%s"/>' % (
            X(ax), Y(ay), X(cx), Y(cy), '#3f3' if hl else COL[L], mm(t.GetWidth()) * S, '1' if hl else '0.75'))
        txt.append('T %-4s %-14s (%.2f,%.2f)-(%.2f,%.2f) w%.2f' % (NAME[L], t.GetNetname(), ax, ay, cx, cy, mm(t.GetWidth())))
for t in tracks:
    if t.Type() != pcbnew.PCB_VIA_T:
        continue
    p = t.GetPosition()
    px, py = mm(p.x), mm(p.y)
    if not inwin(px, py):
        continue
    hl = t.GetNetname() in HL
    el.append('<circle cx="%g" cy="%g" r="%g" fill="%s" stroke="#fff" stroke-width="1"/>' % (
        X(px), Y(py), 0.225 * S, '#3f3' if hl else '#bbb'))
    txt.append('V %-14s (%.2f,%.2f)' % (t.GetNetname(), px, py))
for f in b.GetFootprints():
    for p in f.Pads():
        c = p.GetPosition()
        px, py = mm(c.x), mm(c.y)
        if not inwin(px, py, 1):
            continue
        bb = p.GetBoundingBox()
        bx, by, bw, bh = mm(bb.GetX()), mm(bb.GetY()), mm(bb.GetWidth()), mm(bb.GetHeight())
        lay = 'F' if p.IsOnLayer(pcbnew.F_Cu) else ''
        lay += 'B' if p.IsOnLayer(pcbnew.B_Cu) else ''
        hl = p.GetNetname() in HL
        fill = '#3f3' if hl else ('#a66' if lay == 'F' else '#669' if lay == 'B' else '#aa6')
        el.append('<rect x="%g" y="%g" width="%g" height="%g" fill="%s" opacity="0.8" stroke="%s" stroke-width="%d"/>' % (
            X(bx), Y(by), bw * S, bh * S, fill, '#ff0' if hl else 'none', 3 if hl else 0))
        el.append('<text x="%g" y="%g" fill="#fff" font-size="8">%s.%s</text>' % (X(px) - 6, Y(py) + 3, f.GetReference(), p.GetNumber()))
        txt.append('P %-3s %-7s %-14s (%.2f,%.2f) %.2fx%.2f' % (lay, f.GetReference() + '.' + p.GetNumber(), p.GetNetname(), px, py, bw, bh))
open(out, 'w').write('<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d">%s</svg>' % (W, H, ''.join(el)))
print('\n'.join(sorted(txt)))
