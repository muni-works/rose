import json,sys
from PIL import Image,ImageDraw,ImageFont
S=14; PAL={'VIN_RAW':'#d62728','VIN_F':'#ff7f0e','VIN':'#d4b500','VIN_S':'#2ca02c','VBUS48':'#1f77b4','SH':'#9467bd','SRC':'#e377c2','OUT':'#17becf'}
def col(n): return PAL.get(n) or (PAL.get(n[3:]) if n[:1]=='P' and n[2:3]=='_' else None)
KEY=set('J1 F1 Q1 RS1 Q2 Q3 Q4 J11 J12 J13 J14 J15'.split())|{f'{a}{i}' for a in('RS1','Q1','Q2') for i in range(1,6)}
fo=ImageFont.load_default(size=15); W=85*S; H=56*S; im=Image.new('RGB',(W*2+30,H+70),'white'); g=ImageDraw.Draw(im)
for k,(f,t) in enumerate((('/tmp/a3tools/final.json','rev A3 today (F.Cu, filled)'),(sys.argv[1],'proposed (F.Cu, filled, signals not routed yet)'))):
    ox=k*(W+30); d=json.load(open(f)); T=lambda q:[(ox+x*S,30+y*S) for x,y in q]; g.text((ox+5,6),t,fill='black',font=fo); g.rectangle([ox,30,ox+W,30+H],outline='black')
    for kind in('zone','trk','pad'):
        for i in d['items']:
            if i['k']!=kind or i['layer']!='F.Cu': continue
            c=col(i['net'])
            if kind!='pad' and not c: continue
            for o,h in i['polys']:
                if len(o)<3: continue
                g.polygon(T(o),fill=c or '#dddddd',outline='#333' if kind=='pad' else None)
                for q in h: g.polygon(T(q),fill='white')
    bb={}
    for p in d['pads']:
        if p['ref'] in KEY: b=bb.setdefault(p['ref'],[]); b.append((p['x'],p['y']))
    for r,v in bb.items():
        x=ox+S*(min(a for a,_ in v)+max(a for a,_ in v))/2; y=30+S*(min(b for _,b in v)+max(b for _,b in v))/2; w=g.textlength(r,font=fo); g.rectangle([x-w/2-2,y-8,x+w/2+2,y+9],fill='white'); g.text((x-w/2,y-8),r,fill='black',font=fo)
x=5
for n,c in PAL.items(): g.rectangle([x,H+42,x+16,H+58],fill=c); g.text((x+20,H+41),n if '_' in n or n in('VIN','VBUS48') else 'port '+n,fill='black',font=fo); x+=130
im.save('/tmp/a3tools/pw/sketch.png')
