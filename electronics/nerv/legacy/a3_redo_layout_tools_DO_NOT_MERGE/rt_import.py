import pcbnew, sys, json
# usage: rt_import.py in.kicad_pcb rt_out.json out.kicad_pcb solidrefs
b = pcbnew.LoadBoard(sys.argv[1])
R = json.load(open(sys.argv[2]))
solid = set(sys.argv[4].split(',')) if len(sys.argv) > 4 else set()
LMAP = {'F.Cu': pcbnew.F_Cu, 'In1.Cu': pcbnew.In1_Cu, 'In2.Cu': pcbnew.In2_Cu, 'In3.Cu': pcbnew.In3_Cu,
        'In4.Cu': pcbnew.In4_Cu, 'In5.Cu': pcbnew.In5_Cu, 'In6.Cu': pcbnew.In6_Cu, 'B.Cu': pcbnew.B_Cu}
def V(p):
    return pcbnew.VECTOR2I(int(round(p[0] * 1e6)), int(round(p[1] * 1e6)))
nets = b.GetNetsByName()
def net(n):
    return nets[n]
# rip-ups: delete tracks matching ripped segments
rip = {(r['layer'], round(r['s'][0], 3), round(r['s'][1], 3), round(r['e'][0], 3), round(r['e'][1], 3), r['net']) for r in R.get('ripped', [])}
dels = []
for t in b.GetTracks():
    if t.Type() != pcbnew.PCB_TRACE_T:
        continue
    key = (b.GetLayerName(t.GetLayer()), round(t.GetStart().x / 1e6, 3), round(t.GetStart().y / 1e6, 3),
           round(t.GetEnd().x / 1e6, 3), round(t.GetEnd().y / 1e6, 3), t.GetNetname())
    if key in rip:
        dels.append(t)
for t in dels:
    b.Delete(t)
print('deleted', len(dels), 'of', len(rip))
for t in R['tracks']:
    tr = pcbnew.PCB_TRACK(b)
    tr.SetStart(V(t['s'])); tr.SetEnd(V(t['e']))
    tr.SetWidth(int(round(t['w'] * 1e6)))
    tr.SetLayer(LMAP[t['layer']])
    tr.SetNet(net(t['net']))
    b.Add(tr)
for v in R['vias']:
    via = pcbnew.PCB_VIA(b)
    via.SetPosition(V(v['p']))
    via.SetViaType(pcbnew.VIATYPE_THROUGH)
    via.SetLayerPair(pcbnew.F_Cu, pcbnew.B_Cu)
    via.SetWidth(pcbnew.F_Cu, int(0.40e6))
    via.SetDrill(int(0.20e6))
    via.SetNet(net(v['net']))
    b.Add(via)
n = 0
for fp in b.GetFootprints():
    if fp.GetReference() in solid:
        for p in fp.Pads():
            if p.GetNetname() in ('GND', '+3V3', '+5V'):
                p.SetLocalZoneConnection(pcbnew.ZONE_CONNECTION_FULL); n += 1
print('solid pads', n)
f = pcbnew.ZONE_FILLER(b); f.Fill(b.Zones())
b.Save(sys.argv[3])
print('saved', len(R['tracks']), 'tracks', len(R['vias']), 'vias')
