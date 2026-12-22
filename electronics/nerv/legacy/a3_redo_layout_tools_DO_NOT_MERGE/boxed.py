# what surrounds a boxed pad: boxed.py export.json REF.PAD ...
import json,sys
from shapely.geometry import Polygon,Point
from shapely import make_valid
D=json.load(open(sys.argv[1])); 
P=[(make_valid(Polygon(o,h)),i) for i in D['items'] for o,h in i['polys'] if len(o)>2]
for t in sys.argv[2:]:
    r,n=t.split('.'); me=[(g,i) for g,i in P if i['k']=='pad' and i['ref']==r and i['num']==n]; g0,i0=me[0]
    print(t,i0['net'],i0['layer'],[round(v,2) for v in g0.bounds])
    near=sorted((round(g.distance(g0),2),i['k'],i['net'],i.get('ref'),i.get('num'),[round(v,2) for v in g.bounds]) for g,i in P if i['layer']==i0['layer'] and i['net']!=i0['net'] and g.distance(g0)<0.75)
    for x in near[:9]: print('   ',*x)
