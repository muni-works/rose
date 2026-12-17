"""Render a window of the board to PNG for hand routing: one panel per signal layer.
   look.py board.kicad_pcb drc.json NET [pad=...] [win=mm] -> look_NET.png
Colours: target net = red, other copper = grey, pads of target = red outline, opens = yellow X.
Grid lines every 1 mm, labelled every 5."""
import pcbnew,sys,json,os
b=pcbnew.LoadBoard(sys.argv[1]); d=json.load(open(sys.argv[2])); net=sys.argv[3]
win=float(dict(a.split('=') for a in sys.argv[4:]).get('win',0) or 0)
mm=pcbnew.ToMM
L=[(pcbnew.F_Cu,'F'),(pcbnew.In2_Cu,'In2'),(pcbnew.In3_Cu,'In3'),(pcbnew.B_Cu,'B')]
ends=[]
for u in d['unconnected_items']:
  if any('[%s]'%net in i['description'] for i in u['items']):
    ends.append([(i['pos']['x'],i['pos']['y'],i['description']) for i in u['items']])
pts=[p for e in ends for p in e]
if not pts: print('no opens for',net); sys.exit()
x0=min(p[0] for p in pts); x1=max(p[0] for p in pts); y0=min(p[1] for p in pts); y1=max(p[1] for p in pts)
m=win or 3; x0-=m;x1+=m;y0-=m;y1+=m
if os.environ.get('BOX'): x0,y0,x1,y1=map(float,os.environ['BOX'].split(','))
S=float(os.environ.get('S',60)) # px/mm
W=(x1-x0)*S; H=(y1-y0)*S
def X(x): return (x-x0)*S
def Y(y): return (y-y0)*S
out=[]
LS=os.environ.get('LAYERS');L=[l for l in L if not LS or l[1] in LS.split(',')]
for li,(lay,name) in enumerate(L):
  g=['<clipPath id="c%d"><rect width="%d" height="%d"/></clipPath><g transform="translate(%d,%d)" clip-path="url(#c%d)"><rect width="%d" height="%d" fill="#000"/>'%(li,W,H,(li%2)*(W+20),(li//2)*(H+20),li,W,H)]
  for gx in range(int(x0),int(x1)+1):
    g.append('<line x1="%f" y1="0" x2="%f" y2="%f" stroke="#223" stroke-width="1"/>'%(X(gx),X(gx),H))
    if gx%5==0: g.append('<text x="%f" y="12" fill="#68a" font-size="11">%d</text>'%(X(gx)+2,gx))
  for gy in range(int(y0),int(y1)+1):
    g.append('<line x1="0" y1="%f" x2="%f" y2="%f" stroke="#223" stroke-width="1"/>'%(Y(gy),W,Y(gy)))
    if gy%5==0: g.append('<text x="2" y="%f" fill="#68a" font-size="11">%d</text>'%(Y(gy)-2,gy))
  for z in b.Zones():
    if not z.IsOnLayer(lay): continue
    c='#331' if z.GetNetname()!=net else '#522'
    for poly in [z.GetFilledPolysList(lay)]:
      for k in range(poly.OutlineCount()):
        o=poly.Outline(k); s=' '.join('%f,%f'%(X(mm(o.CPoint(j).x)),Y(mm(o.CPoint(j).y))) for j in range(o.PointCount()))
        g.append('<polygon points="%s" fill="%s"/>'%(s,c))
  for t in b.GetTracks():
    on=t.GetNetname()==net
    if t.GetClass()=='PCB_VIA':
      p=t.GetPosition(); g.append('<circle cx="%f" cy="%f" r="%f" fill="%s"/>'%(X(mm(p.x)),Y(mm(p.y)),mm(t.GetWidth(lay))/2*S,'#f44' if on else '#888'))
    elif t.GetLayer()==lay:
      a,e=t.GetStart(),t.GetEnd()
      g.append('<line x1="%f" y1="%f" x2="%f" y2="%f" stroke="%s" stroke-width="%f" stroke-linecap="round"/>'%(X(mm(a.x)),Y(mm(a.y)),X(mm(e.x)),Y(mm(e.y)),'#f44' if on else '#777',mm(t.GetWidth())*S))
  for f in b.GetFootprints():
    for p in f.Pads():
      if not p.IsOnLayer(lay): continue
      bb=p.GetBoundingBox(); on=p.GetNetname()==net
      g.append('<rect x="%f" y="%f" width="%f" height="%f" fill="%s" stroke="%s"/>'%(X(mm(bb.GetLeft())),Y(mm(bb.GetTop())),mm(bb.GetWidth())*S,mm(bb.GetHeight())*S,'#f66' if on else '#aa8','#fff' if on else 'none'))
  for e in ends:
    for (x,y,_) in e: g.append('<path d="M%f %f l8 8 m-16 0 l8 -8 l8 -8 m-16 0 l8 8" stroke="#ff0" stroke-width="3"/>'%(X(x),Y(y)))
    g.append('<line x1="%f" y1="%f" x2="%f" y2="%f" stroke="#ff0" stroke-dasharray="6"/>'%(X(e[0][0]),Y(e[0][1]),X(e[1][0]),Y(e[1][1])))
  for gx in range(int(x0),int(x1)+1):
    for gy in range(int(y0),int(y1)+1):
      g.append('<text x="%f" y="%f" fill="#4a6" font-size="9">%d,%d</text>'%(X(gx)+1,Y(gy)+9,gx,gy))
  g.append('<text x="%f" y="%f" fill="#fff" font-size="16">%s %s</text></g>'%(W-80,H-6,name,net))
  out+=g
cols=2
svg='<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d">%s</svg>'%(min(2,len(L))*(W+20),((len(L)+1)//2)*(H+20),''.join(out))
fn='look_%s.svg'%net.replace('+','P').replace('/','_'); open(fn,'w').write(svg)
for e in ends: print(' -- '.join('(%.2f,%.2f) %s'%p for p in e))
print(fn, 'window', round(x0,1),round(y0,1),round(x1,1),round(y1,1))
