"""Hand power copper: strip nets, add net-tied pours, refill.

    zone.py board.kicad_pcb strip NET[,NET..] [x0,y0,x1,y1]
        remove every track and via of those nets (inside the box, if given)
    zone.py board.kicad_pcb add NET LAYER x,y x,y x,y ... [prio=N] [clr=0.2] [minw=0.25] [name=..]
        add a pour (polygon corners in mm) for NET on LAYER (F, In1..In6, B), solid pad connection
    zone.py board.kicad_pcb del name
        remove the pours whose zone name matches
    zone.py board.kicad_pcb fill
        refill every zone and report per-zone filled area (mm2) and island count
"""
import sys
import pcbnew

FM, TM = pcbnew.FromMM, pcbnew.ToMM
LAY = {'F': pcbnew.F_Cu, 'In1': pcbnew.In1_Cu, 'In2': pcbnew.In2_Cu, 'In3': pcbnew.In3_Cu,
       'In4': pcbnew.In4_Cu, 'In5': pcbnew.In5_Cu, 'In6': pcbnew.In6_Cu, 'B': pcbnew.B_Cu}
b = pcbnew.LoadBoard(sys.argv[1])
cmd = sys.argv[2]


def fill():
    pcbnew.ZONE_FILLER(b).Fill(b.Zones())
    for z in b.Zones():
        if z.GetNetname() == 'GND' and z.GetLayer() in (pcbnew.In1_Cu, pcbnew.In6_Cu):
            continue
        L = z.GetLayer()
        fp = z.GetFilledPolysList(L)
        area = sum(fp.Outline(i).Area() for i in range(fp.OutlineCount())) / 1e12
        print('%-10s %-12s %-4s filled %6.1f mm2, %d island(s)' % (
            z.GetZoneName(), z.GetNetname(), b.GetLayerName(L), area, fp.OutlineCount()))


if cmd == 'strip':
    nets = set(sys.argv[3].split(','))
    box = list(map(float, sys.argv[4].split(','))) if len(sys.argv) > 4 else None
    n = 0
    for t in list(b.GetTracks()):
        if t.GetNetname() not in nets:
            continue
        if box:
            pts = [t.GetPosition()] if t.Type() == pcbnew.PCB_VIA_T else [t.GetStart(), t.GetEnd()]
            if not any(box[0] <= TM(p.x) <= box[2] and box[1] <= TM(p.y) <= box[3] for p in pts):
                continue
        b.Remove(t)
        n += 1
    print('stripped', n)
elif cmd == 'clear':
    # clear LAYER x0,y0,x1,y1 [KEEP,NET..]: rip every track (any net but the kept ones) on LAYER that enters the box,
    # and every via in the box; prints the nets ripped so they can be re-laid
    L, box = LAY[sys.argv[3]], list(map(float, sys.argv[4].split(',')))
    keep = set(sys.argv[5].split(',')) if len(sys.argv) > 5 else set()
    hit = {}
    def inb(x, y): return box[0] <= x <= box[2] and box[1] <= y <= box[3]
    for t in list(b.GetTracks()):
        if t.GetNetname() in keep:
            continue
        if t.Type() == pcbnew.PCB_VIA_T:
            p = t.GetPosition()
            if not inb(TM(p.x), TM(p.y)):
                continue
        else:
            if t.GetLayer() != L:
                continue
            a, c = t.GetStart(), t.GetEnd()
            ok = any(inb(TM(a.x) + (TM(c.x) - TM(a.x)) * k / 8, TM(a.y) + (TM(c.y) - TM(a.y)) * k / 8) for k in range(9))
            if not ok:
                continue
        hit[t.GetNetname()] = hit.get(t.GetNetname(), 0) + 1
        b.Remove(t)
    print('cleared', sum(hit.values()), 'items:', ' '.join('%s:%d' % kv for kv in sorted(hit.items())))
elif cmd == 'add':
    net, layer = sys.argv[3], LAY[sys.argv[4]]
    opts = dict(a.split('=') for a in sys.argv[5:] if '=' in a)
    pts = [tuple(map(float, a.split(','))) for a in sys.argv[5:] if '=' not in a]
    z = pcbnew.ZONE(b)
    z.SetLayer(layer)
    z.SetNet(b.FindNet(net))
    ol = z.Outline()
    ol.NewOutline()
    for x, y in pts:
        ol.Append(FM(x), FM(y))
    z.SetAssignedPriority(int(opts.get('prio', 5)))
    z.SetLocalClearance(FM(float(opts.get('clr', 0.2))))
    z.SetMinThickness(FM(float(opts.get('minw', 0.25))))
    z.SetPadConnection(pcbnew.ZONE_CONNECTION_FULL)
    z.SetIslandRemovalMode(pcbnew.ISLAND_REMOVAL_MODE_ALWAYS)
    z.SetZoneName(opts.get('name', net))
    b.Add(z)
    print('added', z.GetZoneName(), net, sys.argv[4], len(pts), 'corners')
elif cmd == 'del':
    for z in list(b.Zones()):
        if z.GetZoneName() == sys.argv[3]:
            b.Remove(z)
            print('removed', sys.argv[3])
elif cmd == 'dedupe':
    # remove duplicate tracks (same net, layer, endpoints either way) and stacked vias of one net
    seen, n = set(), 0
    for t in list(b.GetTracks()):
        if t.Type() == pcbnew.PCB_VIA_T:
            p = t.GetPosition()
            k = ('v', t.GetNetname(), round(TM(p.x), 3), round(TM(p.y), 3))
        else:
            a, c = t.GetStart(), t.GetEnd()
            e = sorted([(round(TM(a.x), 3), round(TM(a.y), 3)), (round(TM(c.x), 3), round(TM(c.y), 3))])
            k = ('t', t.GetNetname(), t.GetLayer(), tuple(e))
        if k in seen:
            b.Remove(t)
            n += 1
        else:
            seen.add(k)
    print('deduped', n)
elif cmd == 'fill':
    fill()
b.Save(sys.argv[1])
