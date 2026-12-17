"""spot.py board REF SIDE x y [r]: legal spots for REF (pads clear of all other-net copper on that side + via-free,
courtyard clear of other courtyards on that side), nearest to (x,y). Prints x y rot."""
import pcbnew,sys,math,os
b=pcbnew.LoadBoard(sys.argv[1]); ref=sys.argv[2]; side=sys.argv[3]; X,Y=float(sys.argv[4]),float(sys.argv[5]); R=float(sys.argv[6]) if len(sys.argv)>6 else 3
F=pcbnew.FromMM;T=pcbnew.ToMM
f=b.FindFootprintByReference(ref)
if (side=='B')!=f.IsFlipped(): f.Flip(f.GetPosition(),pcbnew.FLIP_DIRECTION_TOP_BOTTOM)
L=pcbnew.B_Cu if side=='B' else pcbnew.F_Cu; CY=pcbnew.B_CrtYd if side=='B' else pcbnew.F_CrtYd
def crt(g):
  xs=[];ys=[]
  for it in g.GraphicalItems():
    if it.GetLayer()==CY: bb=it.GetBoundingBox(); xs+=[bb.GetLeft(),bb.GetRight()]; ys+=[bb.GetTop(),bb.GetBottom()]
  return (min(xs),min(ys),max(xs),max(ys)) if xs else None
others=[g for g in b.GetFootprints() if g.GetReference()!=ref and g.IsFlipped()==(side=='B')]
ocrt=[c for c in (crt(g) for g in others) if c]
obs=[o for o in list(b.GetTracks())+[p for g in b.GetFootprints() if g.GetReference()!=ref for p in g.Pads()] if o.IsOnLayer(L)]
edge=b.GetBoardEdgesBoundingBox()
res=[]
n=int(R/0.1)
for i in range(-n,n+1):
  for j in range(-n,n+1):
    x,y=X+i*0.1,Y+j*0.1
    if math.hypot(i,j)*0.1>R: continue
    for rot in (0,90,180,270):
      f.SetPosition(pcbnew.VECTOR2I(F(x),F(y))); f.SetOrientationDegrees(rot)
      c=crt(f)
      if c[0]<edge.GetLeft()+F(0.3) or c[2]>edge.GetRight()-F(0.3) or c[1]<edge.GetTop()+F(0.3) or c[3]>edge.GetBottom()-F(0.3): continue
      if any(c[0]<o[2] and c[2]>o[0] and c[1]<o[3] and c[3]>o[1] for o in ocrt): continue
      ok=True
      if os.environ.get("NOCU"): res.append((math.hypot(i,j)*0.1,x,y,rot)); continue
      for p in f.Pads():
        sh=p.GetEffectiveShape(L)
        for o in obs:
          if o.GetNetname()==p.GetNetname() and o.GetNetname(): continue
          if o.GetBoundingBox().Distance(p.GetPosition())>F(3): continue
          if o.GetEffectiveShape(L).Collide(sh,F(0.2)): ok=False;break
        if not ok: break
      if ok: res.append((math.hypot(i,j)*0.1,x,y,rot))
res.sort()
for r in res[:6]: print('%.2f %.2f %d  d=%.2f'%(r[1],r[2],r[3],r[0]))
print(len(res),'spots')
