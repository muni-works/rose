"""Rip-up for the last open connections (nx-hat): for each pair KiCad's DRC calls unconnected, delete the tracks
and vias of *other* signal nets that pass within RIP mm of either open end, so the next astar_fix pass can lay the
open net first; the ripped nets then show up as unconnected and are re-laid by astar_fix in turn.
    ripup.py board.kicad_pcb drc.json        (KiCad's Python; finish.sh: RIPUP=1)
Plane nets (GND) are never ripped. Prints how many items it removed; logs the nets to ripup.log."""
import json, math, os, sys
import pcbnew
RIP = float(os.environ.get('RIP', 0.8)); MAXN = int(os.environ.get('RIPMAX', 400))
mm, to_mm = pcbnew.FromMM, pcbnew.ToMM
board = pcbnew.LoadBoard(sys.argv[1]); report = json.load(open(sys.argv[2]))
keep = {'GND'}
ends = []
for v in report.get('unconnected_items', []):
    items = v.get('items', [])
    if len(items) < 2:
        continue
    net = items[0].get('description', '')
    for it in items[:2]:
        ends.append((it['pos']['x'], it['pos']['y'], it.get('description', '')))
def seg_d(p, a, b):
    ax, ay = a; bx, by = b; px, py = p; dx, dy = bx - ax, by - ay; L = dx * dx + dy * dy
    t = 0 if L == 0 else max(0, min(1, ((px - ax) * dx + (py - ay) * dy) / L))
    return math.hypot(px - ax - t * dx, py - ay - t * dy)
gone, nets = [], set()
own = {}
for (x, y, desc) in ends:
    own.setdefault((round(x, 2), round(y, 2)), desc)
for t in list(board.GetTracks()):
    n = t.GetNetname()
    if n in keep or len(gone) >= MAXN:
        continue
    a = (to_mm(t.GetStart().x), to_mm(t.GetStart().y)); b = (to_mm(t.GetEnd().x), to_mm(t.GetEnd().y))
    for (x, y, desc) in ends:
        if '[%s]' % n in desc:
            continue                     # the open net's own copper stays
        if seg_d((x, y), a, b) < RIP:
            gone.append(t); nets.add(n); break
for t in gone:
    board.Remove(t)
board.Save(sys.argv[1])
open('ripup.log', 'a').write(' '.join(sorted(nets)) + '\n')
print(len(gone))
