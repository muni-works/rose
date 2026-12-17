"""triage.py board drc.json: one line per open: net, ends, length, legal via sites within 1 mm of each end."""
import pcbnew,sys,json,math
b=pcbnew.LoadBoard(sys.argv[1]); d=json.load(open(sys.argv[2])); F=pcbnew.FromMM
ALL=[pcbnew.F_Cu,pcbnew.In1_Cu,pcbnew.In2_Cu,pcbnew.In3_Cu,pcbnew.In4_Cu,pcbnew.B_Cu]
items=list(b.GetTracks())+[p for f in b.GetFootprints() for p in f.Pads()]
def sites(net,x,y,r=1.0):
  near=[o for o in items if o.GetNetname()!=net and o.GetBoundingBox().Intersects(pcbnew.BOX2I(pcbnew.VECTOR2I(F(x-r-1),F(y-r-1)),pcbnew.VECTOR2I(F(2*r+2),F(2*r+2))))]
  n=0
  for i in range(-10,11):
    for j in range(-10,11):
      if math.hypot(i,j)>10: continue
      c=pcbnew.SHAPE_CIRCLE(pcbnew.VECTOR2I(F(x+i*.1),F(y+j*.1)),F(0.225))
      if not any(o.IsOnLayer(l) and o.GetEffectiveShape(l).Collide(c,F(0.16)) for o in near for l in ALL): n+=1
  return n
rows=[]
for u in d['unconnected_items']:
  a,e=u['items'][0],u['items'][1]; net=a['description'].split('[')[1].split(']')[0]
  L=math.hypot(a['pos']['x']-e['pos']['x'],a['pos']['y']-e['pos']['y'])
  rows.append((L,net,a,e))
rows.sort(key=lambda r:r[0])
for L,net,a,e in rows:
  s=lambda i:'%s (%.2f,%.2f) v%d'%(i['description'].split(']')[1].strip()[:28],i['pos']['x'],i['pos']['y'],sites(net,i['pos']['x'],i['pos']['y']))
  print('%5.1f %-12s %s | %s'%(L,net,s(a),s(e)))
