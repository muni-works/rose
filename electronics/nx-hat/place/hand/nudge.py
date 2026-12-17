"""Nudge vias out of clearance violations, dragging their attached track ends along.

    nudge.py board.kicad_pcb x,y [x,y ...] [--dry] [r=0.3]

For each via centred within 0.02 mm of x,y: try offsets on rings of 0.025 mm up to r,
nearest first; move the via and every same-net track end that touched it, and accept the
first spot where the via and the moved tracks clear every other-net item (same rule as lay.py,
including the 0.13 mm outer HV class) and holes keep a 0.25 mm gap. Prints the move or FAIL.
"""
import math, sys
import pcbnew

FM, TM = pcbnew.FromMM, pcbnew.ToMM
args = [a for a in sys.argv[1:] if a != '--dry' and not a.startswith('r=')]
dry = '--dry' in sys.argv
R = float(next((a[2:] for a in sys.argv if a.startswith('r=')), 0.3))
b = pcbnew.LoadBoard(args[0])
CU = [pcbnew.F_Cu, pcbnew.In1_Cu, pcbnew.In2_Cu, pcbnew.In3_Cu, pcbnew.In4_Cu, pcbnew.In5_Cu, pcbnew.In6_Cu, pcbnew.B_Cu]
CLR = FM(0.1) + 2000
HV = {'DOCK_VBUS', 'HAT_VBAT', 'VWIDE', 'WB_SW', 'WB_HO', 'WB_BST'}
CLRH = FM(0.13) + 2000
SWG = {'WB_SW', 'WB_HO', 'WB_BST'}
clr = lambda a, c, L: CLRH if (L in (pcbnew.F_Cu, pcbnew.B_Cu) and (a.GetNetname() in HV or c.GetNetname() in HV)
                               and not (a.GetNetname() in SWG and c.GetNetname() in SWG)) else CLR
zl = [z for z in b.Zones()]


def items():
    for f in b.Footprints():
        for p in f.Pads():
            yield p, [L for L in CU if p.IsOnLayer(L)]
    for t in b.GetTracks():
        yield t, (CU if t.Type() == pcbnew.PCB_VIA_T else [t.GetLayer()])


def holes():
    for f in b.Footprints():
        for p in f.Pads():
            if p.GetDrillSize().x > 0:
                yield p.GetPosition(), p.GetDrillSize().x
    for t in b.GetTracks():
        if t.Type() == pcbnew.PCB_VIA_T:
            yield t.GetPosition(), t.GetDrill()


def seg_d(p, t):
    a, c = t.GetStart(), t.GetEnd()
    ax, ay, cx, cy, px, py = TM(a.x), TM(a.y), TM(c.x), TM(c.y), p[0], p[1]
    dx, dy = cx - ax, cy - ay
    L = dx * dx + dy * dy
    u = 0 if L == 0 else max(0, min(1, ((px - ax) * dx + (py - ay) * dy) / L))
    return math.hypot(px - ax - u * dx, py - ay - u * dy)


def joint(net, p0, skip_via=False):
    """the via (if any) and same-net track ends at p0"""
    v = None
    att = []
    for t in b.GetTracks():
        if t.GetNetCode() != net:
            continue
        if t.Type() == pcbnew.PCB_VIA_T:
            if (t.GetPosition() - p0).EuclideanNorm() < 1000:
                v = t
            continue
        if (t.GetStart() - p0).EuclideanNorm() < 1000:
            att.append((t, 's'))
        if (t.GetEnd() - p0).EuclideanNorm() < 1000:
            att.append((t, 'e'))
    return v, att


jobs = []
for xy in args[1:]:
    if '@' in xy:                       # NET@x,y: the closest segment of NET; try each end, then both
        nn, p = xy.split('@')
        x, y = map(float, p.split(','))
        segs = [t for t in b.GetTracks() if t.Type() != pcbnew.PCB_VIA_T and t.GetNetname() == nn]
        t = min(segs, key=lambda t: seg_d((x, y), t))
        jobs.append((xy, t.GetNetCode(), [t.GetStart(), t.GetEnd()]))
    else:
        x, y = map(float, xy.split(','))
        vs = [t for t in b.GetTracks() if t.Type() == pcbnew.PCB_VIA_T
              and math.hypot(TM(t.GetPosition().x) - x, TM(t.GetPosition().y) - y) < 0.02]
        if not vs:
            print('no via at', xy)
            continue
        jobs.append((xy, vs[0].GetNetCode(), [vs[0].GetPosition()]))


def place(att, orig, dxy, v, vorig):
    for (t, w), g in zip(att, orig):
        (t.SetStart if w == 's' else t.SetEnd)(pcbnew.VECTOR2I(g.x + FM(dxy[0]), g.y + FM(dxy[1])))
    if v is not None:
        v.SetPosition(pcbnew.VECTOR2I(vorig.x + FM(dxy[0]), vorig.y + FM(dxy[1])))


cands = [(0, 0)]
r = 0.025
while r <= R + 1e-9:
    n = max(8, int(2 * math.pi * r / 0.025))
    cands += [(r * math.cos(2 * math.pi * k / n), r * math.sin(2 * math.pi * k / n)) for k in range(n)]
    r += 0.025
cands = cands[1:]

for xy, netc, pts in jobs:
    done = False
    for sel in [[p] for p in pts] + ([pts] if len(pts) > 1 else []):
        p0s = [pcbnew.VECTOR2I(p.x, p.y) for p in sel]
        if any(pd.HitTest(p) for p in p0s for f in b.Footprints() for pd in f.Pads() if pd.GetNetCode() == netc):
            continue                    # never drag a point that sits on a pad
        js = [joint(netc, p) for p in p0s]
        vias = [v for v, _ in js if v is not None]
        if len(vias) > 1:
            continue
        v = vias[0] if vias else None
        vorig = pcbnew.VECTOR2I(v.GetPosition().x, v.GetPosition().y) if v else None
        att = [a for _, at in js for a in at]
        orig = [pcbnew.VECTOR2I((t.GetStart() if w == 's' else t.GetEnd()).x, (t.GetStart() if w == 's' else t.GetEnd()).y) for t, w in att]
        moved = ({id(v)} if v else set()) | {id(t) for t, _ in att}
        others = [(o, ol) for o, ol in items() if id(o) not in moved and o.GetNetCode() != netc]
        hl = [(h, d) for h, d in holes() if v is None or (h - vorig).EuclideanNorm() > 1000]
        chk = ([(v, CU)] if v else []) + [(t, [t.GetLayer()]) for t, _ in att]
        for dxy in cands:
            place(att, orig, dxy, v, vorig)
            if v is not None and any(math.hypot(TM(v.GetPosition().x - h.x), TM(v.GetPosition().y - h.y)) - TM(d) / 2 - TM(v.GetDrill()) / 2 < 0.25 for h, d in hl):
                continue
            if all(not (L in ol and n_.GetEffectiveShape(L).Collide(o.GetEffectiveShape(L), clr(n_, o, L)))
                   for n_, nl in chk for o, ol in others for L in nl):
                print('moved', xy, '%d pt(s) by %.3f,%.3f' % (len(sel), dxy[0], dxy[1]))
                done = True
                break
        if done:
            break
        place(att, orig, (0, 0), v, vorig)
    if not done:
        print('FAIL', xy)
if not dry:
    b.Save(args[0])
