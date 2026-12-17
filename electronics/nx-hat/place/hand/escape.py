"""Short wide escape from each plane-net SMD pad that has no via of its own to a new via in its plane.

    escape.py board.kicad_pcb [--dry] [W=0.3] [REF.PAD ...]

Target pads: SMD pads of nets with a plane_<layer>_<net> zone that hold no same-net via and touch no
same-net track. For each: candidate via spots on rings 0.55-2.5 mm from the pad centre (0.05 mm steps),
nearest first, inside one of the net's plane outlines; a W-wide track from the pad centre to the spot
and the 0.45/0.2 via must clear all other-net copper (lay.py rule incl. HV class) and keep the 0.25 mm
hole gap. Prints each pad: escaped / FAIL.
"""
import math, sys
import pcbnew

FM, TM = pcbnew.FromMM, pcbnew.ToMM
args = [a for a in sys.argv[1:] if not a.startswith(('--', 'W='))]
B = args[0]
only = set(args[1:])
dry = '--dry' in sys.argv
W = float(next((a[2:] for a in sys.argv if a.startswith('W=')), 0.3))
b = pcbnew.LoadBoard(B)
CU = [pcbnew.F_Cu, pcbnew.In1_Cu, pcbnew.In2_Cu, pcbnew.In3_Cu, pcbnew.In4_Cu, pcbnew.In5_Cu, pcbnew.In6_Cu, pcbnew.B_Cu]
CLR = FM(0.1) + 2000
HV = {'DOCK_VBUS', 'HAT_VBAT', 'VWIDE', 'WB_SW', 'WB_HO', 'WB_BST'}
CLRH = FM(0.13) + 2000
clr = lambda a, c, L: CLRH if (L in (pcbnew.F_Cu, pcbnew.B_Cu) and (a.GetNetname() in HV or c.GetNetname() in HV)) else CLR
planes = {}
for z in b.Zones():
    if z.GetZoneName().startswith('plane_'):
        planes.setdefault(z.GetNetname(), []).append(z)
others = []
for f in b.Footprints():
    for p in f.Pads():
        others.append((p, [L for L in CU if p.IsOnLayer(L)]))
for t in b.GetTracks():
    others.append((t, CU if t.Type() == pcbnew.PCB_VIA_T else [t.GetLayer()]))
holes = []
for f in b.Footprints():
    for p in f.Pads():
        if p.GetDrillSize().x > 0:
            holes.append((TM(p.GetPosition().x), TM(p.GetPosition().y), TM(p.GetDrillSize().x) / 2))
for t in b.GetTracks():
    if t.Type() == pcbnew.PCB_VIA_T:
        holes.append((TM(t.GetPosition().x), TM(t.GetPosition().y), TM(t.GetDrill()) / 2))


def hits(item, layers, net):
    bb = item.GetBoundingBox()
    bb.Inflate(FM(0.3))
    for o, ol in others:
        if o.GetNetCode() == net or not bb.Intersects(o.GetBoundingBox()):
            continue
        for L in layers:
            if L in ol and item.GetEffectiveShape(L).Collide(o.GetEffectiveShape(L), clr(item, o, L)):
                return True
    return False


ok, bad = [], []
for f in b.Footprints():
    for p in f.Pads():
        n = p.GetNetname()
        name = '%s.%s' % (f.GetReference(), p.GetNumber())
        if n not in planes or p.GetAttribute() != pcbnew.PAD_ATTRIB_SMD or (only and name not in only):
            continue
        nc = p.GetNetCode()
        L = pcbnew.F_Cu if p.IsOnLayer(pcbnew.F_Cu) else pcbnew.B_Cu
        if not only:
            if any(t.GetNetCode() == nc and (t.HitTest(p.GetPosition()) or p.HitTest(t.GetPosition() if t.Type() == pcbnew.PCB_VIA_T else t.GetStart()) or
                   (t.Type() != pcbnew.PCB_VIA_T and p.HitTest(t.GetEnd())))
                   for t in b.GetTracks()):
                continue
        c = p.GetPosition()
        cx, cy = TM(c.x), TM(c.y)
        done = False
        r = 0.55
        while r <= 2.5 and not done:
            k = max(12, int(2 * math.pi * r / 0.1))
            for a in range(k):
                x, y = cx + r * math.cos(2 * math.pi * a / k), cy + r * math.sin(2 * math.pi * a / k)
                q = pcbnew.VECTOR2I(FM(x), FM(y))
                if not any(z.Outline().Contains(q) for z in planes[n]):
                    continue
                if any(math.hypot(x - hx, y - hy) - hr - 0.1 < 0.25 for hx, hy, hr in holes):
                    continue
                v = pcbnew.PCB_VIA(b)
                v.SetPosition(q)
                v.SetLayerPair(pcbnew.F_Cu, pcbnew.B_Cu)
                v.SetWidth(FM(0.45))
                v.SetDrill(FM(0.2))
                v.SetNet(p.GetNet())
                t = pcbnew.PCB_TRACK(b)
                t.SetStart(c)
                t.SetEnd(q)
                t.SetWidth(FM(W))
                t.SetLayer(L)
                t.SetNet(p.GetNet())
                if hits(v, CU, nc) or hits(t, [L], nc):
                    continue
                b.Add(v)
                b.Add(t)
                others += [(v, CU), (t, [L])]
                holes.append((x, y, 0.1))
                ok.append(name)
                done = True
                break
            r += 0.05
        if not done:
            bad.append('%s %s' % (name, n))
print('escaped', len(ok))
print('FAIL', bad)
if not dry:
    b.Save(B)
