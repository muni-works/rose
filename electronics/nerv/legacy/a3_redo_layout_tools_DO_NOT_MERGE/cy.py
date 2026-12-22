import pcbnew,json,sys
b=pcbnew.LoadBoard(sys.argv[1]); R={}
for f in b.GetFootprints():
    f.BuildCourtyardCaches()
    c=f.GetCourtyard(pcbnew.B_CrtYd if f.IsFlipped() else pcbnew.F_CrtYd)
    if c.OutlineCount(): x=c.BBox(); R[f.GetReference()]=['B.Cu' if f.IsFlipped() else 'F.Cu',x.GetLeft()/1e6,x.GetTop()/1e6,x.GetRight()/1e6,x.GetBottom()/1e6]
json.dump(R,open(sys.argv[2],'w'))
