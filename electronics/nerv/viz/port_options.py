"""nerv port-wall options, 85x56 to scale, automatic collision check.  python3 port_options.py && rsvg-convert ..."""
S=6.0; W,H=85,56
X30=(15.5,12.5); X90=(20.8,27.6)
def top(u0,u1,d,lab,col): return ('rect',u0,0,u1-u0,d,lab,col)
def ui(rj=(61,77)):
  return [top(7,16,7.5,'USB-C','#6c8ebf'),top(17,37,4,'btns','#999'),top(38,51,3,'LEDs','#999'),top(52,60,4,'STOP','#c33'),top(rj[0],rj[1],32.8,'RJ45 PoE\n(to nogn)','#6c8ebf')]
def edge(side,pos,kind,lab):
  w,d=X30 if kind=='30' else X90
  col='#e8a33d' if kind=='30' else '#d9534f'
  return {'B':('rect',pos,H-d,w,d,lab,col),'L':('rect',0,pos,d,w,lab,col),'R':('rect',W-d,pos,d,w,lab,col),'T':('rect',pos,0,w,d,lab,col)}[side]
holes=[(3.5,3.5),(81.5,3.5),(3.5,52.5),(81.5,52.5)]
ui2=[top(7,16,7.5,'USB-C','#6c8ebf'),top(17,34,4,'btns','#999'),top(36,52,32.8,'RJ45 PoE\n(to nogn)','#6c8ebf'),top(53,62,3,'LEDs','#999'),top(63,71,4,'STOP','#c33')]
ui3=[top(7,15,7.5,'USB','#6c8ebf'),top(16,29,4,'btns+LEDs','#999'),top(30,37,4,'STOP','#c33'),top(38,54,32.8,'RJ45','#6c8ebf')]
opts=[
 ("1  Spine as SPEC: limbs off the sides, pack + neck at the base",ui(),[edge('L',9,'30','L arm'),edge('L',27,'30','L leg'),edge('R',9,'30','R arm'),edge('R',33.5,'30','R leg'),edge('B',16,'90','PACK XT90'),edge('B',45,'30','neck')],
  "RJ45 (33 mm deep, u61-77) blocks the right edge above v33: R arm can't fit"),
 ("2  Spine, RJ45 moved to u36-52 (top row reshuffled)",ui2,[edge('L',9,'30','L arm'),edge('L',27,'30','L leg'),edge('R',9,'30','R arm'),edge('R',27,'30','R leg'),edge('B',14,'90','PACK XT90'),edge('B',50,'30','neck')],
  "SPEC change: top-edge order USB, buttons, RJ45, LEDs, STOP"),
 ("3  Spine, neck up top beside the RJ45 (brain link)",ui3,[edge('T',58,'30','neck'),edge('L',9,'30','L arm'),edge('L',30,'30','L leg'),edge('R',15,'30','R arm'),edge('R',33,'30','R leg'),edge('B',14,'90','PACK XT90')],
  "SPEC change: UI squeezed to u7-37, RJ45 u38-54, neck XT30 u58-74"),
 ("4  Not biomimetic: XT90 + 3 XT30 at the base, 1 XT30 per side",ui(),[edge('B',6.1,'30','port 1'),edge('B',21.7,'90','PACK'),edge('B',42.6,'30','port 2'),edge('B',58.2,'30','neck'),edge('L',9,'30','port 3'),edge('R',33,'30','port 4')],
  "misses by ~1.2 mm (port 4 vs neck), even with everything pushed left"),
]
def bx(i): return (i[1],i[2],i[1]+i[3],i[2]+i[4])
def ov(a,b): return min(a[2],b[2])-max(a[0],b[0])>0.01 and min(a[3],b[3])-max(a[1],b[1])>0.01
PW,PH=W*S+60,H*S+125
out=[f'<svg xmlns="http://www.w3.org/2000/svg" width="{2*PW}" height="{2*PH+40}" font-family="Helvetica"><rect width="100%" height="100%" fill="#fff"/>']
for k,(title,u,c,note) in enumerate(opts):
  ox=(k%2)*PW+30; oy=(k//2)*PH+60
  items=u+c; B=[bx(i) for i in items]; bad=set()
  for i in range(len(B)):
    for j in range(i+1,len(B)):
      if ov(B[i],B[j]): bad|={i,j}
    if i>=len(u):
      for hx,hy in holes:
        if ov(B[i],(hx-2.6,hy-2.6,hx+2.6,hy+2.6)): bad.add(i)
  out.append(f'<text x="{ox}" y="{oy-28}" font-size="15" font-weight="bold">{title}</text>')
  out.append(f'<rect x="{ox}" y="{oy}" width="{W*S}" height="{H*S}" rx="{4*S}" fill="#2e5c3a" stroke="#123" stroke-width="2"/>')
  for hx,hy in holes: out.append(f'<circle cx="{ox+hx*S}" cy="{oy+hy*S}" r="{2.6*S}" fill="#d4b84a"/><circle cx="{ox+hx*S}" cy="{oy+hy*S}" r="{1.6*S}" fill="#fff"/>')
  for i,(t,x,y,w,h,lab,col) in enumerate(items):
    st,sw=('#ff0000',4) if i in bad else ('#222',1.2)
    out.append(f'<rect x="{ox+x*S}" y="{oy+y*S}" width="{w*S}" height="{h*S}" fill="{col}" fill-opacity="0.85" stroke="{st}" stroke-width="{sw}"/>')
    ls=lab.split('\n')
    for n,l in enumerate(ls): out.append(f'<text x="{ox+(x+w/2)*S}" y="{oy+(y+h/2)*S+5+n*14-(len(ls)-1)*7}" font-size="12" text-anchor="middle" fill="#fff" font-weight="bold">{l}</text>')
  ok=not bad
  out.append(f'<text x="{ox}" y="{oy+H*S+22}" font-size="14" fill="{"#1a7f37" if ok else "#c00"}" font-weight="bold">{"FITS" if ok else "COLLIDES (red)"}</text>')
  out.append(f'<text x="{ox}" y="{oy+H*S+42}" font-size="12" fill="#333">{note}</text>')
out.append(f'<text x="30" y="{2*PH+25}" font-size="12" fill="#555">85x56 to scale, top = shell edge. Orange XT30(2+2) 15.5x12.5, red XT90(2+2) 20.8x27.6, blue RJ45 (Bel, 33 mm deep), gold M3 keep-outs. Collision check is automatic.</text></svg>')
open('port_options.svg','w').write('\n'.join(out))
