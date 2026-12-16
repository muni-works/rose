import pcbnew,sys
b=pcbnew.LoadBoard(sys.argv[1]); mm=pcbnew.ToMM
hc=['VIN','VBUS_SW','VBUS','BRK_R']
if sys.argv[2]=='strip':
  rm=[t for t in b.GetTracks() if t.GetClass()=="PCB_TRACK" and t.GetNetname() in hc+['GND'] and mm(t.GetWidth())<0.70]
  for t in rm: b.Remove(t)
  print("removed",len(rm))
pcbnew.ZONE_FILLER(b).Fill(b.Zones())
b.BuildConnectivity()
pcbnew.SaveBoard(sys.argv[3],b)
