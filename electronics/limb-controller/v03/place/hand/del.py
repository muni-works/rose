"""del.py board NET x0 y0 x1 y1 : delete NET's tracks/vias with both ends inside the box (logs to HANDROUTE.md)."""
import pcbnew,sys
b=pcbnew.LoadBoard(sys.argv[1]); net=sys.argv[2]; x0,y0,x1,y1=map(float,sys.argv[3:7]); T=pcbnew.ToMM
inb=lambda p:x0<=T(p.x)<=x1 and y0<=T(p.y)<=y1
rm=[t for t in b.GetTracks() if t.GetNetname()==net and inb(t.GetStart()) and inb(t.GetEnd())]
for t in rm: b.Remove(t)
pcbnew.SaveBoard(sys.argv[1],b)
open(__file__.rsplit('/',3)[0]+'/HANDROUTE.md','a').write('- `%s` removed %d stub items in (%s)\n'%(net,len(rm),' '.join(sys.argv[3:7])))
print('removed',len(rm))
