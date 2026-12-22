# which non-power nets collide with the new power copper / moved pads, in the A3 routing
import json,collections,sys
from shapely.geometry import Polygon,Point
from shapely import make_valid
from shapely.strtree import STRtree
A=json.load(open('/tmp/a3tools/final.json')); N=json.load(open('/tmp/a3tools/pw/s3.json'))
HV=set('VIN_RAW VIN_F VIN VIN_S VBUS48'.split())|{f'P{i}_{x}' for i in range(1,6) for x in('OUT','SRC','SH')}
old={(p['ref'],p['num'],round(p['x'],2),round(p['y'],2)) for p in A['pads']}
mov={(p['ref']) for p in N['pads'] if (p['ref'],p['num'],round(p['x'],2),round(p['y'],2)) not in old}
print('moved',sorted(mov))
C=[]
for i in N['items']:
    if (i['k'] in('zone','via') and i['net'] in HV and i['layer']!='In3.Cu') or (i['k']=='pad' and i['ref'] in mov):
        for o,h in i['polys']:
            if len(o)>2: C.append((make_valid(Polygon(o,h)),i['layer'],i['net']))
T=STRtree([c[0] for c in C]); aff=collections.Counter()
for i in A['items']:
    if i['k'] not in('trk','via') or i['net'] in HV: continue
    for o,h in i['polys']:
        g=Polygon(o,h).buffer(.1)
        if any(C[j][1]==i['layer'] and C[j][2]!=i['net'] for j in T.query(g,predicate='intersects')): aff[i['net']]+=1
att={p['net'] for p in N['pads'] if p['ref'] in mov and p['net'] and p['net'] not in HV}
allr=sorted(set(aff)|att); print(len(aff),'hit;',len(att),'attached to moved parts; union',len(allr)); print(aff.most_common(200))
seg=collections.Counter(i['net'] for i in A['items'] if i['k']=='trk'); print('total signal nets',len(set(seg)-HV),'segs in affected',sum(seg[n] for n in allr),'of',sum(seg.values()))
json.dump(allr,open('/tmp/a3tools/pw/aff.json','w'))
