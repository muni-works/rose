"""Find spots for a through via of NET in a box: every grid point where a 0.45/0.2 via clears
other-net pads, tracks and vias on all copper layers (0.1 mm + hole gap), greedy at a pitch.

    viafind.py board.kicad_pcb NET x0,y0,x1,y1 [pitch=0.9] [max=N] [step=0.1]

Prints the chosen points as V@x,y tokens for lay.py. Zones are ignored (they refill around vias).
"""
import math, sys
import pcbnew

FM, TM = pcbnew.FromMM, pcbnew.ToMM
b = pcbnew.LoadBoard(sys.argv[1])
net = sys.argv[2]
x0, y0, x1, y1 = map(float, sys.argv[3].split(','))
opt = dict(a.split('=') for a in sys.argv[4:])
pitch, mx, step = float(opt.get('pitch', 0.9)), int(opt.get('max', 99)), float(opt.get('step', 0.1))
CU = [pcbnew.F_Cu, pcbnew.In1_Cu, pcbnew.In2_Cu, pcbnew.In3_Cu, pcbnew.In4_Cu, pcbnew.In5_Cu, pcbnew.In6_Cu, pcbnew.B_Cu]
CLR = FM(0.1) + 2000
HV = {'DOCK_VBUS', 'HAT_VBAT', 'VWIDE', 'WB_SW', 'WB_HO', 'WB_BST'}   # 54-58 V nets: 0.13 mm outer (board.kicad_dru rule hv)
CLRH = FM(0.13) + 2000
SWG = {'WB_SW', 'WB_HO', 'WB_BST'}
clr = lambda a, b, L=None: CLRH if (L in (pcbnew.F_Cu, pcbnew.B_Cu) and (a.GetNetname() in HV or b.GetNetname() in HV) and not (a.GetNetname() in SWG and b.GetNetname() in SWG)) else CLR
others, holes = [], []
m = 1.0
for f in b.GetFootprints():
    for p in f.Pads():
        c = p.GetPosition()
        if not (x0 - 3 < TM(c.x) < x1 + 3 and y0 - 3 < TM(c.y) < y1 + 3):
            continue
        if p.GetDrillSize().x:
            holes.append((TM(c.x), TM(c.y), TM(p.GetDrillSize().x) / 2))
        if p.GetNetname() != net or not p.GetNetname():
            others.append((p, [L for L in CU if p.IsOnLayer(L)]))
for t in b.GetTracks():
    if t.Type() == pcbnew.PCB_VIA_T:
        q = t.GetPosition()
        if x0 - 2 < TM(q.x) < x1 + 2 and y0 - 2 < TM(q.y) < y1 + 2:
            holes.append((TM(q.x), TM(q.y), TM(t.GetDrill()) / 2))
            if t.GetNetname() != net:
                others.append((t, CU))
    elif t.GetNetname() != net:
        a, c = t.GetStart(), t.GetEnd()
        if max(TM(a.x), TM(c.x)) > x0 - 1 and min(TM(a.x), TM(c.x)) < x1 + 1 and max(TM(a.y), TM(c.y)) > y0 - 1 and min(TM(a.y), TM(c.y)) < y1 + 1:
            others.append((t, [t.GetLayer()]))
v = pcbnew.PCB_VIA(b)
v.SetLayerPair(pcbnew.F_Cu, pcbnew.B_Cu)
v.SetDrill(FM(0.2))
for L in CU:
    try:
        v.SetWidth(L, FM(0.45))
    except TypeError:
        v.SetWidth(FM(0.45))
        break
chosen = []
y = y0
while y <= y1 + 1e-9 and len(chosen) < mx:
    x = x0
    while x <= x1 + 1e-9 and len(chosen) < mx:
        if all(math.hypot(x - cx, y - cy) >= pitch for cx, cy in chosen) and \
                all(math.hypot(x - hx, y - hy) - hr - 0.1 >= 0.25 for hx, hy, hr in holes):
            v.SetPosition(pcbnew.VECTOR2I(FM(x), FM(y)))
            ok = True
            for o, ol in others:
                if any(v.GetEffectiveShape(L).Collide(o.GetEffectiveShape(L), clr(v, o, L)) for L in ol):
                    ok = False
                    break
            if ok:
                chosen.append((x, y))
        x = round(x + step, 3)
    y = round(y + step, 3)
print(' '.join('V@%.2f,%.2f' % p for p in chosen))
