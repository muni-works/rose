import pcbnew,sys
b=pcbnew.LoadBoard(sys.argv[1]);T=pcbnew.ToMM;n=sys.argv[2]
for f in b.GetFootprints():
  for p in f.Pads():
    if p.GetNetname()==n: s=p.GetSize(); print('PAD',f.GetReference(),p.GetNumber(),round(T(p.GetPosition().x),3),round(T(p.GetPosition().y),3),'size',round(T(s.x),2),round(T(s.y),2),'F' if p.IsOnLayer(pcbnew.F_Cu) else '','B' if p.IsOnLayer(pcbnew.B_Cu) else '')
for t in b.GetTracks():
  if t.GetNetname()==n: print(t.GetClass()[4:],b.GetLayerName(t.GetLayer()),round(T(t.GetStart().x),3),round(T(t.GetStart().y),3),round(T(t.GetEnd().x),3),round(T(t.GetEnd().y),3),round(T(t.GetWidth()),2))
for z in b.Zones():
  if z.GetNetname()==n: print('ZONE',b.GetLayerName(z.GetLayer()))
