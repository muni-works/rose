# spot.py export.json REF... : nearest free spots for a part (pads clear of others by .25, off foreign pours on its layer), by wire length to its nets
import json,sys,math,collections,re
import numpy as np
from shapely.geometry import Polygon,box
from shapely import make_valid,affinity
from shapely.strtree import STRtree
D=json.load(open(sys.argv[1])); refs=sys.argv[2:]; I=D['items']; CY=json.load(open('/tmp/a3tools/pw/cy.json'))
edge=Polygon(D['edge'][0][0]).buffer(-.5)
L=open('/tmp/rose_pwr/electronics/nerv/nerv.loon').read()
pads=collections.defaultdict(list)
for i in I:
    if i['k']=='pad': pads[i['ref']].append((make_valid(Polygon(i['polys'][0][0])),i))
for r in refs:
    m=re.search(r'\[EcadPlace(Back)? "%s" ([-\d.]+) ([-\d.]+) ([-\d.]+)\]'%r,L); x0,y0=float(m[2]),float(m[3])
    res=[]
    for lay in ('F.Cu','B.Cu'):
        ob=[]; zn=[]
        for i in I:
            if i['layer']!=lay or i.get('ref') in refs and i['k']=='pad': continue
            for o,h in i['polys']:
                if len(o)<3: continue
                if i['k'] in('pad','via'): ob.append(box(*Polygon(o).bounds))
        CB=[box(*c[1:]) for k,c in CY.items() if c[0]==lay and k not in refs]; TC=STRtree(CB); c0=CY[r]; hw,hh=(c0[3]-c0[1])/2,(c0[4]-c0[2])/2
        for z in re.findall(r'\[EcadPourRect "([^"]+)" "%s" ([-\d.]+) ([-\d.]+) ([-\d.]+) ([-\d.]+) \d+\]'%lay.replace('.','\\.'),L): zn.append((z[0],box(*map(float,z[1:]))))
        T=STRtree(ob); P=pads[r]; nets={i['net'] for _,i in P}
        oth={n:[g.centroid for q,l in pads.items() if q!=r for g,i in l if i['net']==n] for n in nets}
        for rot in(0,90):
            Q=[(affinity.translate(affinity.rotate(g,rot,origin=(x0,y0)),-x0,-y0),i['net']) for g,i in P]
            bb=[min(g.bounds[0] for g,_ in Q),min(g.bounds[1] for g,_ in Q),max(g.bounds[2] for g,_ in Q),max(g.bounds[3] for g,_ in Q)]
            for x in np.arange(x0-14,x0+14,.2):
                for y in np.arange(y0-14,y0+14,.2):
                    b=box(bb[0]+x,bb[1]+y,bb[2]+x,bb[3]+y).buffer(.25,join_style=2)
                    if not edge.contains(b) or len(T.query(b,predicate='intersects')): continue
                    w,h=(hw,hh) if rot==0 else (hh,hw)
                    if len(TC.query(box(x-w,y-h,x+w,y+h).buffer(.02),predicate='intersects')): continue
                    if any(z.intersects(b) and n not in nets for n,z in zn): continue
                    c=0
                    for g,n in Q:
                        px,py=g.centroid.x+x,g.centroid.y+y; w=.2 if n in('GND','+3V3') else 1
                        c+=w*min((math.hypot(px-p.x,py-p.y) for p in oth[n]),default=0)
                    res.append((round(c,2),lay,rot,round(float(x),2),round(float(y),2)))
    res.sort(); print(r,(x0,y0),bool(m[1]),[ (i['net']) for _,i in pads[r]],'n',len(res),res[:3],[z for z in res if z[1]=='F.Cu'][:2])
