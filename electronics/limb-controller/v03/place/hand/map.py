"""map.py board NET LAYER x0 y0 x1 y1 [step]: ASCII map of where a 0.15 track centreline of NET may go on LAYER.
'.' free  '#' blocked  'o' NET's own copper  'v' via site free on all layers. Rows labelled with y, header with x."""
import pcbnew,sys
b=pcbnew.LoadBoard(sys.argv[1]); net=sys.argv[2]
LY={'F':pcbnew.F_Cu,'In2':pcbnew.In2_Cu,'In3':pcbnew.In3_Cu,'B':pcbnew.B_Cu}[sys.argv[3]]
x0,y0,x1,y1=map(float,sys.argv[4:8]); st=float(sys.argv[8]) if len(sys.argv)>8 else 0.2
F=pcbnew.FromMM; ALL=[pcbnew.F_Cu,pcbnew.In1_Cu,pcbnew.In2_Cu,pcbnew.In3_Cu,pcbnew.In4_Cu,pcbnew.B_Cu]
items=[o for o in list(b.GetTracks())+[p for f in b.GetFootprints() for p in f.Pads()]]
bb=lambda o:o.GetBoundingBox()
items=[o for o in items if pcbnew.ToMM(bb(o).GetRight())>x0-1 and pcbnew.ToMM(bb(o).GetLeft())<x1+1 and pcbnew.ToMM(bb(o).GetBottom())>y0-1 and pcbnew.ToMM(bb(o).GetTop())<y1+1]
nx=int((x1-x0)/st)+1; ny=int((y1-y0)/st)+1
print('      '+''.join(('%-5.0f'%(x0+i*st)) if i%5==0 else '' for i in range(nx)))
for j in range(ny):
  y=y0+j*st; row=''
  for i in range(nx):
    x=x0+i*st; p=pcbnew.VECTOR2I(F(x),F(y))
    c=pcbnew.SHAPE_CIRCLE(p,F(0.075)); ch='.'
    for o in items:
      if o.IsOnLayer(LY) and o.GetEffectiveShape(LY).Collide(c,F(0.16)):
        ch='o' if o.GetNetname()==net else '#'
        if ch=='#': break
    if ch=='.':
      v=pcbnew.SHAPE_CIRCLE(p,F(0.225))
      if not any(o.GetNetname()!=net and any(o.IsOnLayer(l) and o.GetEffectiveShape(l).Collide(v,F(0.16)) for l in ALL) for o in items): ch='v'
    row+=ch
  print('%6.2f '%y+row)
