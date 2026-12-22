import pcbnew,sys; sys.path.insert(0,'/tmp/a3tools/pw'); from pours import Z,V
src,dst,strip=sys.argv[1:4]; b=pcbnew.LoadBoard(src); mm=lambda v:round(v*1e6); N={str(k):v for k,v in b.GetNetsByName().items()}
import json; AFF=set(json.load(open('/tmp/a3tools/pw/aff.json'))) if strip=='aff' else set()
HV=set('VIN_RAW VIN_F VIN VIN_S VBUS48'.split())|{f'P{i}_{x}' for i in range(1,6) for x in('OUT','SRC','SH')}
for t in list(b.GetTracks()):
    if strip=='all' or t.GetNetname() in HV|AFF: b.Delete(t)
for z in list(b.Zones()):
    if z.GetNetname() in HV and not z.IsOnLayer(pcbnew.In3_Cu): b.Delete(z)
for i,(n,l,p) in enumerate(Z):
    z=pcbnew.ZONE(b); z.SetLayer(b.GetLayerID(l)); z.SetNet(N[n]); z.SetAssignedPriority(20+i); z.SetPadConnection(pcbnew.ZONE_CONNECTION_FULL); z.SetLocalClearance(mm(.2)); z.SetMinThickness(mm(.25)); z.SetIslandRemovalMode(pcbnew.ISLAND_REMOVAL_MODE_ALWAYS)
    o=z.Outline(); o.NewOutline(); [o.Append(mm(x),mm(y)) for x,y in p]; b.Add(z)
for n,ps,s,d in V:
    for x,y in ps:
        v=pcbnew.PCB_VIA(b); v.SetPosition(pcbnew.VECTOR2I(mm(x),mm(y))); v.SetViaType(pcbnew.VIATYPE_THROUGH); v.SetLayerPair(pcbnew.F_Cu,pcbnew.B_Cu); v.SetWidth(pcbnew.F_Cu,mm(s)); v.SetDrill(mm(d)); v.SetNet(N[n]); b.Add(v)
pcbnew.ZONE_FILLER(b).Fill(b.Zones()); b.Save(dst); print('ok',len(Z),sum(len(v[1]) for v in V))
