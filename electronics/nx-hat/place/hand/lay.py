"""Write a hand-picked route into the board, after checking its clearance.

    lay.py board.kicad_pcb NET  path...  [--dry]

path tokens, left to right:
    F | In2 | In3 | In4 | In5 | B   set the current layer (8L: In2/In5 signal, In3/In4 power planes)
    x,y                   next point on the current layer (first point starts the run)
    V                     a 0.45/0.2 through via at the last point (follow it with a layer)
    V@x,y                 a lone through via at x,y; the next point starts a new run
    W=0.2                 track width for the points after it (default 0.1)
    X=x,y                 rip: remove every track (any net) on the current layer that passes
                          within 0.06 mm of x,y, and every via centred there

Each new track and via is checked against every other-net pad, track and via
(exact shapes, 0.1 mm clearance, vias against all copper layers, 0.25 mm hole gap).
Conflicts are printed and nothing is saved; --dry checks only. Ripped items are listed.
"""
import math, sys
import pcbnew

FM, TM = pcbnew.FromMM, pcbnew.ToMM
args = [a for a in sys.argv[1:] if a != '--dry']
dry = '--dry' in sys.argv
b = pcbnew.LoadBoard(args[0])
net = args[1]
ni = b.FindNet(net)
if ni is None:
    sys.exit('no net ' + net)
LAY = {'F': pcbnew.F_Cu, 'In2': pcbnew.In2_Cu, 'In3': pcbnew.In3_Cu, 'In4': pcbnew.In4_Cu, 'In5': pcbnew.In5_Cu, 'B': pcbnew.B_Cu}   # 8L: In1/In6 GND, In3/In4 power planes
CU = [pcbnew.F_Cu, pcbnew.In1_Cu, pcbnew.In2_Cu, pcbnew.In3_Cu, pcbnew.In4_Cu, pcbnew.In5_Cu, pcbnew.In6_Cu, pcbnew.B_Cu]
CLR = FM(0.1) + 2000          # 0.1 mm + 2 um margin
HV = {'DOCK_VBUS', 'HAT_VBAT', 'VWIDE', 'WB_SW', 'WB_HO', 'WB_BST'}   # 54-58 V nets: 0.13 mm outer (board.kicad_dru rule hv)
CLRH = FM(0.13) + 2000
SWG = {'WB_SW', 'WB_HO', 'WB_BST'}
clr = lambda a, b, L=None: CLRH if (L in (pcbnew.F_Cu, pcbnew.B_Cu) and (a.GetNetname() in HV or b.GetNetname() in HV) and not (a.GetNetname() in SWG and b.GetNetname() in SWG)) else CLR
new, ripped = [], []
layer, last, width = None, None, 0.1


def seg_d(p, a, c):
    ax, ay, cx, cy = a[0], a[1], c[0], c[1]
    dx, dy = cx - ax, cy - ay
    L = dx * dx + dy * dy
    t = 0 if L == 0 else max(0, min(1, ((p[0] - ax) * dx + (p[1] - ay) * dy) / L))
    return math.hypot(p[0] - ax - t * dx, p[1] - ay - t * dy)


for tok in args[2:]:
    if tok in LAY:
        layer = LAY[tok]
    elif tok.startswith('W='):
        width = float(tok[2:])
    elif tok == 'V':
        v = pcbnew.PCB_VIA(b)
        v.SetPosition(pcbnew.VECTOR2I(FM(last[0]), FM(last[1])))
        v.SetLayerPair(pcbnew.F_Cu, pcbnew.B_Cu)
        v.SetWidth(pcbnew.F_Cu, FM(0.45)) if hasattr(v, 'SetWidth') else None
        v.SetDrill(FM(0.2))
        v.SetNet(ni)
        new.append(v)
    elif tok.startswith('V@'):       # a lone via at x,y (no track to it)
        last = tuple(map(float, tok[2:].split(',')))
        v = pcbnew.PCB_VIA(b)
        v.SetPosition(pcbnew.VECTOR2I(FM(last[0]), FM(last[1])))
        v.SetLayerPair(pcbnew.F_Cu, pcbnew.B_Cu)
        v.SetDrill(FM(0.2))
        v.SetNet(ni)
        new.append(v)
        last = None
    elif tok.startswith('X='):
        p = tuple(map(float, tok[2:].split(',')))
        for t in list(b.GetTracks()):
            if t.m_Uuid.AsString() in {r.m_Uuid.AsString() for r in ripped}:
                continue
            if t.Type() == pcbnew.PCB_VIA_T:
                q = t.GetPosition()
                if math.hypot(TM(q.x) - p[0], TM(q.y) - p[1]) < 0.06:
                    ripped.append(t)
                continue
            elif t.GetLayer() == layer:
                a, c = t.GetStart(), t.GetEnd()
                if seg_d(p, (TM(a.x), TM(a.y)), (TM(c.x), TM(c.y))) < 0.06:
                    ripped.append(t)
    else:
        p = tuple(map(float, tok.split(',')))
        if last is not None and layer is not None and p != last:
            t = pcbnew.PCB_TRACK(b)
            t.SetStart(pcbnew.VECTOR2I(FM(last[0]), FM(last[1])))
            t.SetEnd(pcbnew.VECTOR2I(FM(p[0]), FM(p[1])))
            t.SetWidth(FM(width))
            t.SetLayer(layer)
            t.SetNet(ni)
            new.append(t)
        last = p
for v in new:                     # via width: set on every layer for KiCad 9+
    if v.Type() == pcbnew.PCB_VIA_T:
        for L in CU:
            try:
                v.SetWidth(L, FM(0.45))
            except TypeError:
                v.SetWidth(FM(0.45))
ripset = {r.m_Uuid.AsString() for r in ripped}
others = []                        # (obj, layers, label)
for f in b.GetFootprints():
    for p in f.Pads():
        if p.GetNetname() != net or not p.GetNetname():
            others.append((p, [L for L in CU if p.IsOnLayer(L)], '%s.%s %s' % (f.GetReference(), p.GetNumber(), p.GetNetname())))
for t in b.GetTracks():
    if t.m_Uuid.AsString() in ripset or t.GetNetname() == net:
        continue
    if t.Type() == pcbnew.PCB_VIA_T:
        q = t.GetPosition()
        others.append((t, CU, 'via %s (%.2f,%.2f)' % (t.GetNetname(), TM(q.x), TM(q.y))))
    else:
        a, c = t.GetStart(), t.GetEnd()
        others.append((t, [t.GetLayer()], 'track %s %s (%.2f,%.2f)-(%.2f,%.2f)' % (
            t.GetNetname(), b.GetLayerName(t.GetLayer()), TM(a.x), TM(a.y), TM(c.x), TM(c.y))))
bad = []
for n in new:
    nl = CU if n.Type() == pcbnew.PCB_VIA_T else [n.GetLayer()]
    for o, ol, lab in others:
        for L in nl:
            if L not in ol:
                continue
            if n.GetEffectiveShape(L).Collide(o.GetEffectiveShape(L), clr(n, o, L)):
                if n.Type() == pcbnew.PCB_VIA_T:
                    q = n.GetPosition()
                    me = 'via (%.2f,%.2f)' % (TM(q.x), TM(q.y))
                else:
                    a, c = n.GetStart(), n.GetEnd()
                    me = '%s (%.2f,%.2f)-(%.2f,%.2f)' % (b.GetLayerName(L), TM(a.x), TM(a.y), TM(c.x), TM(c.y))
                bad.append('%s hits %s' % (me, lab))
                break
    if n.Type() == pcbnew.PCB_VIA_T:          # hole to hole, also against the other new vias
        q = n.GetPosition()
        for m in new:
            if m is not n and m.Type() == pcbnew.PCB_VIA_T:
                r = m.GetPosition()
                if math.hypot(TM(q.x - r.x), TM(q.y - r.y)) < 0.2 + 0.25:
                    bad.append('via (%.2f,%.2f) hole near new via' % (TM(q.x), TM(q.y)))
    if n.Type() == pcbnew.PCB_VIA_T:
        q = n.GetPosition()
        for o, ol, lab in others:
            h = o.GetDrill() if o.Type() == pcbnew.PCB_VIA_T else (o.GetDrillSize().x if o.Type() == pcbnew.PCB_PAD_T and o.GetDrillSize().x else 0)
            if not h:
                continue
            r = o.GetPosition()
            if math.hypot(TM(q.x - r.x), TM(q.y - r.y)) - TM(h) / 2 - 0.1 < 0.25:
                bad.append('via (%.2f,%.2f) hole near %s' % (TM(q.x), TM(q.y), lab))
for r in ripped:
    print('rip', r.GetNetname(), 'via' if r.Type() == pcbnew.PCB_VIA_T else b.GetLayerName(r.GetLayer()))
if bad:
    print('CONFLICT')
    print('\n'.join(sorted(set(bad))))
    sys.exit(1)
print('OK %d items' % len(new))
if dry:
    sys.exit(0)
for r in ripped:
    b.Remove(r)
for n in new:
    b.Add(n)
b.Save(args[0])
