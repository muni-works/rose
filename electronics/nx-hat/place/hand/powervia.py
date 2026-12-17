"""Drop filled via-in-pad (0.45/0.2, VIPPO) into every SMD pad of a plane net so it reaches its plane.

    powervia.py board.kicad_pcb [--dry]

Plane nets: zones named plane_<layer>_<net> on In3/In4. Vias per pad scale with pad area
(1 per ~1.2 mm2, 1-6), on a grid inside the pad shrunk by the via radius. A spot is used only if
the via clears every other-net pad/track/via on all layers (lay.py rule incl. HV class) and keeps
the 0.25 mm hole gap; zones are refilled afterwards so planes clear themselves. Pads whose zone does
not cover the pad centre are listed (they need hand copper).
"""
import math, sys
import pcbnew

FM, TM = pcbnew.FromMM, pcbnew.ToMM
B = sys.argv[1]
dry = '--dry' in sys.argv
b = pcbnew.LoadBoard(B)
CU = [pcbnew.F_Cu, pcbnew.In1_Cu, pcbnew.In2_Cu, pcbnew.In3_Cu, pcbnew.In4_Cu, pcbnew.In5_Cu, pcbnew.In6_Cu, pcbnew.B_Cu]
CLR = FM(0.1) + 2000
HV = {'DOCK_VBUS', 'HAT_VBAT', 'VWIDE', 'WB_SW', 'WB_HO', 'WB_BST'}
CLRH = FM(0.13) + 2000
clr = lambda a, c, L: CLRH if (L in (pcbnew.F_Cu, pcbnew.B_Cu) and (a.GetNetname() in HV or c.GetNetname() in HV)) else CLR
planes = {}
for z in b.Zones():
    nm = z.GetZoneName()
    if nm.startswith('plane_'):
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
added, nocover, nospot = 0, [], []
for f in b.Footprints():
    for p in f.Pads():
        n = p.GetNetname()
        if n not in planes or p.GetAttribute() != pcbnew.PAD_ATTRIB_SMD:
            continue
        c = p.GetPosition()
        if not any(z.Outline().Contains(c) for z in planes[n]):
            nocover.append('%s.%s %s' % (f.GetReference(), p.GetNumber(), n))
        bb = p.GetBoundingBox()
        w, h = TM(bb.GetWidth()), TM(bb.GetHeight())
        want = max(1, min(6, int(w * h / 1.2)))
        xs = [TM(bb.GetX()) + 0.25 + k * (w - 0.5) / max(1, int((w - 0.5) / 0.75)) for k in range(int((w - 0.5) / 0.75) + 1)] if w > 0.5 else [TM(c.x)]
        ys = [TM(bb.GetY()) + 0.25 + k * (h - 0.5) / max(1, int((h - 0.5) / 0.75)) for k in range(int((h - 0.5) / 0.75) + 1)] if h > 0.5 else [TM(c.y)]
        spots = sorted([(x, y) for x in xs for y in ys], key=lambda q: math.hypot(q[0] - TM(c.x), q[1] - TM(c.y)))
        got = 0
        for x, y in spots:
            if got >= want:
                break
            q = pcbnew.VECTOR2I(FM(x), FM(y))
            if not p.HitTest(q):
                continue
            if any(math.hypot(x - hx, y - hy) - hr - 0.1 < 0.25 for hx, hy, hr in holes):
                continue
            v = pcbnew.PCB_VIA(b)
            v.SetPosition(q)
            v.SetLayerPair(pcbnew.F_Cu, pcbnew.B_Cu)
            v.SetWidth(FM(0.45))
            v.SetDrill(FM(0.2))
            v.SetNet(p.GetNet())
            near = [(o, ol) for o, ol in others if o.GetBoundingBox().Distance(q) < FM(0.8)] if hasattr(pcbnew.BOX2I, 'Distance') else \
                [(o, ol) for o, ol in others if o.GetBoundingBox().GetInflated(FM(0.8)).Contains(q)]
            bad = any(o.GetNetCode() != v.GetNetCode() and L in ol and
                      v.GetEffectiveShape(L).Collide(o.GetEffectiveShape(L), clr(v, o, L))
                      for o, ol in near for L in CU)
            if bad:
                continue
            b.Add(v)
            others.append((v, CU))
            holes.append((x, y, 0.1))
            got += 1
            added += 1
        if got == 0:
            nospot.append('%s.%s %s' % (f.GetReference(), p.GetNumber(), n))
print('vias added', added)
print('pads outside their plane:', nocover)
print('pads with no via spot:', nospot)
if not dry:
    b.Save(B)
