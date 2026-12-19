# Hand-route helper: for each DRC unconnected pair, try a through via near the ends with straight stubs
# (layer of end A -> via -> layer of end B), collision-checked against all copper (zones ignored, refilled after).
import sys, json, math, pcbnew
B, R = sys.argv[1], sys.argv[2]
b = pcbnew.LoadBoard(B); d = json.load(open(R))
M = pcbnew.FromMM; W, VD, VH, CL = M(0.1), M(0.45), M(0.2), M(0.115)
LN = {b.GetLayerName(l): l for l in range(pcbnew.PCB_LAYER_ID_COUNT)}
cu = [l for l in b.GetEnabledLayers().CuStack()]
def items():
    for t in b.GetTracks(): yield t
    for f in b.GetFootprints():
        for p in f.Pads(): yield p
def hit(shape, layer, net):
    for it in items():
        if it.GetNetCode() == net: continue
        if not it.IsOnLayer(layer): continue
        if it.GetEffectiveShape(layer).Collide(shape, CL): return True
    for f in b.GetFootprints():  # hole clearance
        for p in f.Pads():
            if p.HasHole() and p.GetNetCode()!=net and p.GetEffectiveHoleShape().Collide(shape, M(0.2)): return True
    return False
def seg(a, c, layer, net):
    return a == c or not hit(pcbnew.SHAPE_SEGMENT(a, c, W), layer, net)
def layer_of(desc):
    for n in LN:
        if n.endswith('.Cu') and (' on '+n) in desc: return LN[n]
done = 0
for v in d['unconnected_items']:
    a, c = v['items'][:2]
    la, lc = layer_of(a['description']), layer_of(c['description'])
    if la is None or lc is None: continue
    pa = pcbnew.VECTOR2I(M(a['pos']['x']), M(a['pos']['y'])); pc = pcbnew.VECTOR2I(M(c['pos']['x']), M(c['pos']['y']))
    import os
    if os.environ.get('VIP'):
        if math.hypot(pa.x-pc.x, pa.y-pc.y) <= M(3): continue
        net = b.FindNet(a['description'].split('[')[1].split(']')[0]).GetNetCode()
        for de, pe in ((a['description'], pa), (c['description'], pc)):
            if not de.startswith('Pad'): continue
            pad = None
            for f in b.GetFootprints():
                for p_ in f.Pads():
                    if p_.GetNetCode()==net and p_.HitTest(pe): pad = p_
            if pad is None or pad.HasHole(): continue
            q = pad.GetPosition()
            if any(t.Type()==pcbnew.PCB_VIA_T and t.GetNetCode()==net and t.GetPosition()==q for t in b.GetTracks()): continue
            top = pad.IsOnLayer(pcbnew.F_Cu)
            span = [pcbnew.F_Cu, LN['In1.Cu'], LN['In2.Cu']] if top else [LN['In6.Cu'], pcbnew.B_Cu]
            bad = [b.GetLayerName(l) for l in span if hit(pcbnew.SHAPE_CIRCLE(q, VD//2), l, net)]
            if bad: print('no vip', bad, de[:50]); continue
            if any(t.Type()==pcbnew.PCB_VIA_T and math.hypot(t.GetPosition().x-q.x,t.GetPosition().y-q.y) < M(0.45) for t in b.GetTracks()): print('no vip (hole)', de[:50]); continue
            vi = pcbnew.PCB_VIA(b); vi.SetViaType(pcbnew.VIATYPE_BLIND_BURIED); vi.SetPosition(q)
            vi.SetLayerPair(pcbnew.F_Cu, LN['In2.Cu']) if top else vi.SetLayerPair(LN['In6.Cu'], pcbnew.B_Cu)
            vi.SetWidth(pcbnew.F_Cu, VD); vi.SetDrill(VH); vi.SetNetCode(net); b.Add(vi)
            done += 1; print('vip', de[:50])
        continue
    if os.environ.get('ESCAPE'):
        if math.hypot(pa.x-pc.x, pa.y-pc.y) <= M(3): continue
        net = b.FindNet(a['description'].split('[')[1].split(']')[0]).GetNetCode()
        for pe, le, de in ((pa, la, a['description']), (pc, lc, c['description'])):
            if 'Via' in de: continue
            q0 = None
            for r in [x*0.2 for x in range(1, 10)]:
                for k in range(16):
                    q = pcbnew.VECTOR2I(pe.x+M(r*math.cos(k*math.pi/8)), pe.y+M(r*math.sin(k*math.pi/8)))
                    if any(hit(pcbnew.SHAPE_CIRCLE(q, VD//2), l, net) for l in cu): continue
                    if any(t.Type()==pcbnew.PCB_VIA_T and math.hypot(t.GetPosition().x-q.x,t.GetPosition().y-q.y) < M(0.45) for t in b.GetTracks()): continue
                    if seg(pe, q, le, net): q0 = q; break
                if q0: break
            if not q0: print('no escape', de[:50]); continue
            vi = pcbnew.PCB_VIA(b); vi.SetPosition(q0); vi.SetWidth(pcbnew.F_Cu, VD); vi.SetDrill(VH); vi.SetNetCode(net); b.Add(vi)
            t = pcbnew.PCB_TRACK(b); t.SetStart(pe); t.SetEnd(q0); t.SetWidth(W); t.SetLayer(le); t.SetNetCode(net); b.Add(t)
            done += 1; print('escape', de[:50])
        continue
    if math.hypot(pa.x-pc.x, pa.y-pc.y) > M(3): continue
    net = b.FindNet(a['description'].split('[')[1].split(']')[0]).GetNetCode()
    mx, my = (pa.x+pc.x)//2, (pa.y+pc.y)//2; best = None
    for r in [x*0.2 for x in range(1, 12)]:
        for k in range(16):
            q = pcbnew.VECTOR2I(mx+M(r*math.cos(k*math.pi/8)), my+M(r*math.sin(k*math.pi/8)))
            circ = pcbnew.SHAPE_CIRCLE(q, VD//2)
            if any(hit(circ, l, net) for l in cu): continue
            if any(t.Type()==pcbnew.PCB_VIA_T and math.hypot(t.GetPosition().x-q.x,t.GetPosition().y-q.y) < M(0.45) for t in b.GetTracks()): continue
            if seg(pa, q, la, net) and seg(q, pc, lc, net): best = q; break
        if best: break
    if not best: print('no spot', a['description'][:50]); continue
    vi = pcbnew.PCB_VIA(b); vi.SetPosition(best); vi.SetWidth(pcbnew.F_Cu, VD); vi.SetDrill(VH); vi.SetNetCode(net); b.Add(vi)
    for p0, p1, l in ((pa, best, la), (best, pc, lc)):
        if p0 == p1: continue
        t = pcbnew.PCB_TRACK(b); t.SetStart(p0); t.SetEnd(p1); t.SetWidth(W); t.SetLayer(l); t.SetNetCode(net); b.Add(t)
    done += 1; print('via', a['description'][:50])
b.Save(B); print('placed', done)
