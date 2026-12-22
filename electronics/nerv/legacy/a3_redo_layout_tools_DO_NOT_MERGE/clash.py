# clash.py export.json : every pad/via pair of different nets (incl. no-net pads) closer than 0.10 on a layer; footprints overlapping
import json,sys,collections
from shapely.geometry import Polygon,box
from shapely import make_valid
from shapely.strtree import STRtree
D=json.load(open(sys.argv[1])); LN=sorted({i['layer'] for i in D['items']}); seen=collections.defaultdict(lambda:9)
FP=collections.defaultdict(list)
for i in D['items']:
    if i['k']=='pad' and i.get('ref'): FP[(i['ref'],i['layer'])]+=[Polygon(o) for o,h in i['polys'] if len(o)>2]
for l in LN:
    X=[(make_valid(Polygon(o,h)),i) for i in D['items'] if i['layer']==l and i['k'] in('pad','via') for o,h in i['polys'] if len(o)>2]; T=STRtree([x[0] for x in X])
    for a,(g,i) in enumerate(X):
        for b in T.query(g.buffer(.1)):
            j=X[b][1]
            if b<=a or (i['net']==j['net'] and i['net']) or (i.get('ref') and i.get('ref')==j.get('ref')): continue
            d=g.distance(X[b][0])
            if d<0.099: k=tuple(sorted((f"{i.get('ref') or 'via'}.{i.get('num') or ''}[{i['net']}]",f"{j.get('ref') or 'via'}.{j.get('num') or ''}[{j['net']}]"))); seen[k]=min(seen[k],round(d,3))
for k,d in seen.items(): print('CLASH',*k,d)
B={}
for (r,l),p in FP.items():
    if l in('F.Cu','B.Cu'):
        bs=[q.bounds for q in p]; B[(r,l)]=box(min(b[0] for b in bs),min(b[1] for b in bs),max(b[2] for b in bs),max(b[3] for b in bs))
K=list(B.items())
for a,((r,l),g) in enumerate(K):
    for (s,m),h in K[a+1:]:
        if l==m and r!=s and g.intersection(h).area>0.02: print('PADBOX',l,r,s,round(g.intersection(h).area,2))
