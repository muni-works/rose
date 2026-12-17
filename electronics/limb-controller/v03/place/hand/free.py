"""free.py board NET x y [r]: list via sites (through, 0.45) legal for NET within r mm of (x,y), nearest first,
and for each say which signal layers a 0.15 stub from (x,y) to it would be clear on."""
import pcbnew,sys,math
b=pcbnew.LoadBoard(sys.argv[1]); net=sys.argv[2]; x,y=float(sys.argv[3]),float(sys.argv[4]); r=float(sys.argv[5]) if len(sys.argv)>5 else 1.5
F=pcbnew.FromMM; CL=F(0.16)
LY={'F':pcbnew.F_Cu,'In2':pcbnew.In2_Cu,'In3':pcbnew.In3_Cu,'B':pcbnew.B_Cu}
obs=[o for o in list(b.GetTracks())+[p for f in b.GetFootprints() for p in f.Pads()] if o.GetNetname()!=net]
near=lambda o,cx,cy: o.GetBoundingBox().Intersects(pcbnew.BOX2I(pcbnew.VECTOR2I(F(cx-r-1),F(cy-r-1)),pcbnew.VECTOR2I(F(2*r+2),F(2*r+2))))
obs=[o for o in obs if near(o,x,y)]
edge=b.GetBoardEdgesBoundingBox()
res=[]
n=int(r/0.1)
for i in range(-n,n+1):
  for j in range(-n,n+1):
    px,py=x+i*0.1,y+j*0.1
    if math.hypot(i*0.1,j*0.1)>r: continue
    c=pcbnew.SHAPE_CIRCLE(pcbnew.VECTOR2I(F(px),F(py)),F(0.225))
    ok=True
    for o in obs:
      for ly in [pcbnew.F_Cu,pcbnew.In1_Cu,pcbnew.In2_Cu,pcbnew.In3_Cu,pcbnew.In4_Cu,pcbnew.B_Cu]:
        if o.IsOnLayer(ly) and o.GetEffectiveShape(ly).Collide(c,CL): ok=False;break
      if not ok: break
    if not ok: continue
    stub=[]
    for nm,ly in LY.items():
      s=pcbnew.SHAPE_SEGMENT(pcbnew.VECTOR2I(F(x),F(y)),pcbnew.VECTOR2I(F(px),F(py)),F(0.15))
      if not any(o.IsOnLayer(ly) and o.GetEffectiveShape(ly).Collide(s,CL) for o in obs): stub.append(nm)
    res.append((math.hypot(i*0.1,j*0.1),px,py,stub))
res.sort()
for d,px,py,st in res[:8]: print('%.2f,%.2f d=%.2f stub:%s'%(px,py,d,','.join(st)))
print(len(res),'sites')
