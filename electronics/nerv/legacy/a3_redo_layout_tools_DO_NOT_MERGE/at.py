# at.py export.json x0 y0 x1 y1 : copper & holes per layer in a window (zones flagged)
import json,sys
from shapely.geometry import Polygon,box
from shapely import make_valid
D=json.load(open(sys.argv[1])); w=box(*map(float,sys.argv[2:6]))
for i in D['items']:
    for o,h in i['polys']:
        if len(o)<3: continue
        g=make_valid(Polygon(o,h)).intersection(w)
        if g.area>1e-4 and not(i['k']=='zone' and i['layer'] in('In1.Cu','In3.Cu','In4.Cu')): print(i['layer'],i['k'],i['net'],i.get('ref'),i.get('num'),[round(v,2) for v in g.bounds])
for h in D['holes']:
    if w.buffer(.6).contains(box(h[0],h[1],h[0]+.01,h[1]+.01)): print('hole',[h[0],h[1],h[2],h[3]])
