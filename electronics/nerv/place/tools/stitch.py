"""Stitch the 48 V pours (S3): via fields that tie each high-current net across its pour layers,
and vias in the big SMD pads of that net that sit on a layer without its pour. Refills zones.
    <KiCad python> place/stitch.py <in.kicad_pcb> <out.kicad_pcb>
Vias 0.6/0.3 mm at 1.2 mm pitch; each is checked against every other-net pad, track and via
(clearance 0.25 mm; 0.6 mm to another 48 V-class net) before it is added."""
import sys, pcbnew
mm, MM = pcbnew.ToMM, pcbnew.FromMM
b = pcbnew.LoadBoard(sys.argv[1])
HC = ['VIN_RAW', 'VIN_F', 'VIN', 'VBUS48', 'VPSE54']   # nerv
VD, VDR, PITCH, CL, CLHV = 0.6, 0.3, 1.2, 0.25, 0.6
pads = [p for f in b.GetFootprints() for p in f.Pads()]
tracks = list(b.GetTracks())
zones = [z for z in b.Zones() if not z.GetIsRuleArea()]
pcbnew.ZONE_FILLER(b).Fill(b.Zones()); b.BuildConnectivity()

def clear(x, y, net):
    pt = pcbnew.VECTOR2I(MM(x), MM(y))
    for p in pads:
        if p.GetNetname() == net:
            continue
        if p.GetNetname() == '' and any(q.GetNetname() == net and q.GetBoundingBox().Intersects(p.GetBoundingBox())
                                        for q in p.GetParentFootprint().Pads()):
            continue                     # unnumbered sub-pad (paste/lead split) of a pad on this net
        c = CLHV if p.GetNetname() in HC else CL
        if p.HitTest(pt, MM(VD / 2 + c)):
            return False
        if p.GetDrillSize().x and (p.GetPosition() - pt).EuclideanNorm() < MM(VD / 2 + mm(p.GetDrillSize().x) / 2 + 0.3):
            return False
    for t in tracks:
        if t.GetNetname() == net:
            if t.GetClass() == 'PCB_VIA' and (t.GetPosition() - pt).EuclideanNorm() < MM(VD + 0.3):
                return False
            continue
        c = CLHV if t.GetNetname() in HC else CL
        if t.HitTest(pt, MM(VD / 2 + c)):
            return False
    return True

def add(x, y, net):
    v = pcbnew.PCB_VIA(b); v.SetPosition(pcbnew.VECTOR2I(MM(x), MM(y)))
    v.SetWidth(MM(VD)); v.SetDrill(MM(VDR)); v.SetNet(b.FindNet(net)); b.Add(v); tracks.append(v)

n = 0
for net in HC:
    zs = [z for z in zones if z.GetNetname() == net]
    layers = {z.GetLayer() for z in zs}
    # 1) via field where this net's filled copper exists on two or more layers
    if len(layers) > 1:
        for z in zs:
            bb = z.GetBoundingBox()
            x = mm(bb.GetLeft()) + 0.8
            while x < mm(bb.GetRight()) - 0.8:
                y = mm(bb.GetTop()) + 0.8
                while y < mm(bb.GetBottom()) - 0.8:
                    pt = pcbnew.VECTOR2I(MM(x), MM(y))
                    on = [o for o in zs if all(o.HitTestFilledArea(o.GetLayer(), pcbnew.VECTOR2I(pt.x + dx, pt.y + dy)) for dx, dy in ((MM(.45), 0), (-MM(.45), 0), (0, MM(.45)), (0, -MM(.45))))]
                    if len({o.GetLayer() for o in on}) > 1 and clear(x, y, net):
                        add(x, y, net); n += 1
                    y += PITCH
                x += PITCH
    # 2) vias in big SMD pads of this net on a layer with none of its pour
    for p in pads:
        if p.GetNetname() != net or p.GetAttribute() != pcbnew.PAD_ATTRIB_SMD:
            continue
        L = pcbnew.F_Cu if p.IsOnLayer(pcbnew.F_Cu) else pcbnew.B_Cu
        if any(z.GetLayer() == L and z.HitTestFilledArea(L, p.GetPosition()) for z in zs):
            continue
        sx, sy = mm(p.GetBoundingBox().GetWidth()), mm(p.GetBoundingBox().GetHeight())
        if min(sx, sy) < 1.1:
            continue
        cx, cy = mm(p.GetPosition().x), mm(p.GetPosition().y)
        nx, ny = max(1, int((sx - 0.4) / PITCH)), max(1, int((sy - 0.4) / PITCH))
        for i in range(nx):
            for j in range(ny):
                x = cx + (i - (nx - 1) / 2) * PITCH; y = cy + (j - (ny - 1) / 2) * PITCH
                if p.HitTest(pcbnew.VECTOR2I(MM(x), MM(y))) and clear(x, y, net):
                    add(x, y, net); n += 1
pcbnew.ZONE_FILLER(b).Fill(b.Zones()); b.BuildConnectivity()
pcbnew.SaveBoard(sys.argv[2], b)
print('stitch vias added', n)
