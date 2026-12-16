import pcbnew,sys,collections,itertools
b=pcbnew.LoadBoard(sys.argv[1]); mm=pcbnew.ToMM
print("copper layers",b.GetCopperLayerCount())
bb=b.GetBoardEdgesBoundingBox(); print("outline mm",round(mm(bb.GetWidth()),2),round(mm(bb.GetHeight()),2))
ds=b.GetDesignSettings()
print("rules: min track",mm(ds.m_TrackMinWidth),"min clear",mm(ds.m_MinClearance),"min via dia",mm(ds.m_ViasMinSize),"min through drill",mm(ds.m_MinThroughDrill),"min annular",mm(ds.m_ViasMinAnnularWidth),"hole-hole",mm(ds.m_HoleToHoleMin),"copper-edge",mm(ds.m_CopperEdgeClearance))
tr=[t for t in b.GetTracks()]
vias=[t for t in tr if t.GetClass()=="PCB_VIA"]; segs=[t for t in tr if t.GetClass()=="PCB_TRACK"]
print("segments",len(segs),"vias",len(vias))
w=collections.Counter(round(mm(t.GetWidth()),3) for t in segs); print("track widths",sorted(w.items())[:12])
vs=collections.Counter((round(mm(v.GetWidth(pcbnew.F_Cu)),3),round(mm(v.GetDrillValue()),3),v.GetViaType()) for v in vias); print("via (dia,drill,type)",vs)
print("min annular via", min((mm(v.GetWidth(pcbnew.F_Cu))-mm(v.GetDrillValue()))/2 for v in vias))
pads=[p for f in b.GetFootprints() for p in f.Pads()]
th=[p for p in pads if p.GetAttribute() in (pcbnew.PAD_ATTRIB_PTH,pcbnew.PAD_ATTRIB_NPTH)]
print("pads",len(pads),"TH pads",len(th),"min TH drill",min(mm(p.GetDrillSize().x) for p in th))
fps=b.GetFootprints(); print("footprints",len(fps),"bottom-side",[f.GetReference() for f in fps if f.IsFlipped()])
# via in pad: via center inside an SMD pad on same layer
vip=[]
for v in vias:
  for p in pads:
    if p.GetAttribute()==pcbnew.PAD_ATTRIB_SMD and p.HitTest(v.GetPosition()):
      vip.append(p.GetParentFootprint().GetReference()+"."+p.GetNumber()); break
print("via-in-pad",len(vip),sorted(set(vip)))
z=[(zz.GetNetname(),b.GetLayerName(zz.GetLayer())) for zz in b.Zones()]; print("zones",z)
print("stackup thickness", mm(ds.GetBoardThickness()))
