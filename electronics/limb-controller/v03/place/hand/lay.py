"""Lay hand-picked copper:  lay.py board.kicad_pcb NET W LAYER x,y x,y ... [V] x,y ...
   tokens: a layer name (F In2 In3 B) switches layer; 'V' puts a through via (0.45/0.25) at the next point; 'P' a via-in-pad (0.4/0.2, filled+capped)
   and continues on the following layer token. W = track width mm. Logs to ../../HANDROUTE.md."""
import pcbnew,sys
b=pcbnew.LoadBoard(sys.argv[1]); net=sys.argv[2]; w=float(sys.argv[3])
n=b.FindNet(net); assert n, net
LY={'F':pcbnew.F_Cu,'In2':pcbnew.In2_Cu,'In3':pcbnew.In3_Cu,'B':pcbnew.B_Cu}
old={i.m_Uuid.AsString() for i in b.GetTracks()}
lay=None; prev=None; via=False; segs=0; vias=0
P=lambda s: pcbnew.VECTOR2I(pcbnew.FromMM(float(s.split(',')[0])),pcbnew.FromMM(float(s.split(',')[1])))
for t in [a for a in sys.argv[4:] if a not in ('--force','--dry')]:
  if t in LY: lay=LY[t]; continue
  if t=='V': via=True; vd=(0.45,0.25); continue
  if t=='P': via=True; vd=(0.4,0.2); continue
  p=P(t)
  if prev is not None and prev!=p and not via:
    s=pcbnew.PCB_TRACK(b); s.SetStart(prev); s.SetEnd(p); s.SetWidth(pcbnew.FromMM(w)); s.SetLayer(lay); s.SetNet(n); b.Add(s); segs+=1
  if via:
    v=pcbnew.PCB_VIA(b); v.SetPosition(p); v.SetWidth(pcbnew.FromMM(vd[0])); v.SetDrill(pcbnew.FromMM(vd[1])); v.SetNet(n); v.SetViaType(pcbnew.VIATYPE_THROUGH); b.Add(v); vias+=1; via=False
  prev=p
CL=pcbnew.FromMM(0.155)
bad=[]
new=[i for i in b.GetTracks() if i.GetNetname()==net and not i.m_Uuid.AsString() in old]
for i in new:
  for ly in LY.values():
    if not i.IsOnLayer(ly): continue
    sh=i.GetEffectiveShape(ly)
    for o in list(b.GetTracks())+[p for f in b.GetFootprints() for p in f.Pads()]:
      if o.GetNetname()==net or not o.IsOnLayer(ly): continue
      HV={'VIN_IN','VIN','VIN_S','VBUS','BRK_R'}
      if sh.Collide(o.GetEffectiveShape(ly),pcbnew.FromMM(0.205) if (net in HV or o.GetNetname() in HV) else CL):
        q=o.GetPosition(); bad.append('%s on %s hits %s %s @(%.2f,%.2f)'%(i.GetClass(),b.GetLayerName(ly),o.GetClass(),o.GetNetname(),pcbnew.ToMM(q.x),pcbnew.ToMM(q.y)))
if '--dry' in sys.argv: print('DRY', 'clear' if not bad else ''); [print(' ',x) for x in sorted(set(bad))[:15]]; sys.exit(0)
if bad and '--force' not in sys.argv:
  print('NOT LAID:'); [print(' ',x) for x in sorted(set(bad))[:15]]; sys.exit(1)
pcbnew.SaveBoard(sys.argv[1],b)
open(__file__.rsplit('/',3)[0]+'/HANDROUTE.md','a').write('- `%s` w=%s: %s (%d seg, %d via)\n'%(net,w,' '.join(sys.argv[4:]),segs,vias))
print('laid',segs,'seg',vias,'via')
