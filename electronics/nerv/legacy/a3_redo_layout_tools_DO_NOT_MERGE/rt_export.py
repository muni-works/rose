import pcbnew, sys, json
# export copper geometry per layer as polygons (fractured) with net names
b = pcbnew.LoadBoard(sys.argv[1])
out = sys.argv[2]
CU = [pcbnew.F_Cu, pcbnew.In1_Cu, pcbnew.In2_Cu, pcbnew.In3_Cu, pcbnew.In4_Cu, pcbnew.In5_Cu, pcbnew.In6_Cu, pcbnew.B_Cu]
LN = ['F.Cu', 'In1.Cu', 'In2.Cu', 'In3.Cu', 'In4.Cu', 'In5.Cu', 'In6.Cu', 'B.Cu']
MM = 1e-6

def polys(ps):
    res = []
    for i in range(ps.OutlineCount()):
        o = ps.Outline(i)
        pts = [(o.CPoint(j).x * MM, o.CPoint(j).y * MM) for j in range(o.PointCount())]
        holes = []
        for h in range(ps.HoleCount(i)):
            hh = ps.Hole(i, h)
            holes.append([(hh.CPoint(j).x * MM, hh.CPoint(j).y * MM) for j in range(hh.PointCount())])
        res.append([pts, holes])
    return res

items = []  # {kind, net, layer, polys}
holes = []  # (x, y, r, net)
pads = []
for fp in b.GetFootprints():
    ref = fp.GetReference()
    for p in fp.Pads():
        net = p.GetNetname()
        pos = p.GetPosition()
        pads.append(dict(ref=ref, num=p.GetNumber(), net=net, x=pos.x * MM, y=pos.y * MM,
                         smd=p.GetAttribute() == pcbnew.PAD_ATTRIB_SMD,
                         layers=[LN[i] for i, l in enumerate(CU) if p.IsOnLayer(l)]))
        if p.HasHole():
            ds = p.GetDrillSize()
            holes.append((pos.x * MM, pos.y * MM, max(ds.x, ds.y) * MM / 2, net))
        for i, l in enumerate(CU):
            if not p.IsOnLayer(l):
                continue
            if not p.FlashLayer(l):
                continue
            ps = pcbnew.SHAPE_POLY_SET()
            p.TransformShapeToPolygon(ps, l, 0, 5000, pcbnew.ERROR_INSIDE)
            items.append(dict(k='pad', ref=ref, num=p.GetNumber(), net=net, layer=LN[i], polys=polys(ps)))
for t in b.GetTracks():
    net = t.GetNetname()
    if t.Type() == pcbnew.PCB_VIA_T:
        pos = t.GetPosition()
        holes.append((pos.x * MM, pos.y * MM, t.GetDrillValue() * MM / 2, net))
        for i, l in enumerate(CU):
            ps = pcbnew.SHAPE_POLY_SET()
            t.TransformShapeToPolygon(ps, l, 0, 5000, pcbnew.ERROR_INSIDE)
            items.append(dict(k='via', net=net, layer=LN[i], polys=polys(ps), x=pos.x * MM, y=pos.y * MM))
    else:
        l = t.GetLayer()
        if l not in CU:
            continue
        ps = pcbnew.SHAPE_POLY_SET()
        t.TransformShapeToPolygon(ps, l, 0, 5000, pcbnew.ERROR_INSIDE)
        items.append(dict(k='trk', net=net, layer=LN[CU.index(l)], polys=polys(ps),
                          s=(t.GetStart().x * MM, t.GetStart().y * MM), e=(t.GetEnd().x * MM, t.GetEnd().y * MM),
                          w=t.GetWidth() * MM))
for z in b.Zones():
    if z.GetIsRuleArea():
        for i, l in enumerate(CU):
            if z.IsOnLayer(l):
                items.append(dict(k='keepout', net='', layer=LN[i], polys=polys(z.Outline())))
        continue
    net = z.GetNetname()
    for i, l in enumerate(CU):
        if not z.IsOnLayer(l):
            continue
        fp_ = z.GetFilledPolysList(l)
        items.append(dict(k='zone', net=net, layer=LN[i], polys=polys(fp_), prio=z.GetAssignedPriority()))
# graphic copper (non-pad shapes on copper layers inside footprints / board)
for d in b.GetDrawings():
    l = d.GetLayer()
    if l in CU:
        ps = pcbnew.SHAPE_POLY_SET()
        d.TransformShapeToPolygon(ps, l, 0, 5000, pcbnew.ERROR_INSIDE)
        items.append(dict(k='gfx', net='', layer=LN[CU.index(l)], polys=polys(ps)))
for fp in b.GetFootprints():
    for d in fp.GraphicalItems():
        l = d.GetLayer()
        if l in CU:
            ps = pcbnew.SHAPE_POLY_SET()
            d.TransformShapeToPolygon(ps, l, 0, 5000, pcbnew.ERROR_INSIDE)
            items.append(dict(k='gfx', net='', layer=LN[CU.index(l)], polys=polys(ps)))
bb = b.GetBoardEdgesBoundingBox()
edge = pcbnew.SHAPE_POLY_SET()
b.GetBoardPolygonOutlines(edge)
json.dump(dict(items=items, holes=holes, pads=pads,
               bbox=[bb.GetX() * MM, bb.GetY() * MM, bb.GetRight() * MM, bb.GetBottom() * MM],
               edge=polys(edge)), open(out, 'w'))
print('items', len(items), 'holes', len(holes), 'pads', len(pads))
