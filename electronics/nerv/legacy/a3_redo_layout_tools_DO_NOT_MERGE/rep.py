# pf_repair.py export.json out.json [nets] : actual connectivity on refilled board, no rip
import json,sys,collections
from shapely.geometry import Polygon,Point
from shapely import make_valid
from shapely.strtree import STRtree
D=json.load(open(sys.argv[1])); LN=['F.Cu','In1.Cu','In2.Cu','In3.Cu','In4.Cu','In5.Cu','In6.Cu','B.Cu']
HV=set('P1_OUT P1_SH P1_SRC P2_OUT P2_SH P2_SRC P3_OUT P3_SH P3_SRC P4_OUT P4_SH P4_SRC P5_OUT P5_SH P5_SRC VBUS48 VIN VIN_F VIN_RAW VIN_S'.split())
PL={'GND':'In1.Cu','+3V3':'In4.Cu','VBUS48':'In3.Cu'}; WIDE={'+5V','+5V_BK','USB_VBUS','VIN_BUCK','BK1_SW','BK2_SW'}; REFILL={('In1.Cu','GND'),('B.Cu','GND'),('In3.Cu','VBUS48'),('In4.Cu','+3V3')}
ids={}; nid=lambda n: ids.setdefault(n,len(ids)+1) if n else -1
smd={(p['ref'],p['num']):p['smd'] for p in D['pads']}; EP={(u,n) for u,n in (('U18','15'),('U19','15'),('U20','15'),('U29','9'),('U30','9'),('U31','9'))}
by=collections.defaultdict(list)
for i in D['items']: by[i['net']].append(i)
hb=collections.defaultdict(list)
for h in D['holes']: hb[h[3]].append(h)
def comps(net):
    fl=[]
    for i in by[net]:
        for o,h in i['polys']:
            if len(o)>2: fl.append((make_valid(Polygon(o,h)),LN.index(i['layer']),i,[o]+h))
    par=list(range(len(fl)))
    def f(a):
        while par[a]!=a: par[a]=par[par[a]]; a=par[a]
        return a
    if not fl: return []
    tr=STRtree([x[0] for x in fl])
    for a,x in enumerate(fl):
        for b in tr.query(x[0],predicate='intersects'):
            if b>a and fl[b][1]==x[1]: par[f(a)]=f(int(b))
    for hx,hy,r,n in hb[net]:
        c=[int(a) for a in tr.query(Point(hx,hy).buffer(r+0.02),predicate='intersects') if fl[a][2]['k'] in('via','pad')]
        for b in c[1:]: par[f(b)]=f(c[0])
    G=collections.defaultdict(list)
    for a in range(len(fl)): G[f(a)].append(fl[a])
    return list(G.values())
nets=[]
for net in list(by):
    if not net: continue
    cs=[]; 
    for m in comps(net):
        pads=sorted({x[2]['ref']+'.'+x[2]['num'] for x in m if x[2]['k']=='pad'})
        cs.append((sum(x[0].area for x in m),pads,m))
    pc=[c for c in cs if c[1]]
    if len(pc)>1: 
        pc.sort(key=lambda c:-c[0]); print('OPEN',net,len(pc))
        plane=net in PL
        if plane: pc=pc[1:]
        if net in (sys.argv[3].split(',') if len(sys.argv)>3 else []): continue
        nets.append(dict(wide=net in WIDE,hv=net in HV,name=net,id=nid(net),plane=plane,terms=[dict(name=','.join(c[1][:3]),polys=[dict(l=x[1],rings=x[3]) for x in c[2] if x[2]['k']!='zone']) for c in pc]))
    fr=[c for c in cs if not c[1] and any(x[2]['k'] in('trk','via') for x in c[2])]
    if fr: print('  floating copper',net,[(sorted({(x[2]['k'],x[2]['layer']) for x in c[2]}),[round(v,2) for v in c[2][0][0].centroid.coords[0]]) for c in fr][:6])
items=[]
for i in D['items']:
    k=i['k']
    if k=='zone' and ((i['layer'],i['net']) in REFILL or i['layer'] in('In1.Cu','In3.Cu','In4.Cu')): continue
    if k=='pad': k='ep' if (i['ref'],i['num']) in EP else ('smd' if smd[(i['ref'],i['num'])] else 'tht')
    for o,h in i['polys']: items.append(dict(k=k,n=nid(i['net']),l=LN.index(i['layer']),c=0.2 if i['net'] in HV else 0.1,rings=[o]+h))
planes=[dict(n=nid(n),polys=[[o]+h for i in by[n] if i['k']=='zone' and i['layer']==l for o,h in i['polys']]) for n,l in PL.items()]
json.dump(dict(bbox=D['bbox'],edge=[r for o,h in D['edge'] for r in [o]+h],items=items,holes=[[x,y,r,nid(n),x,y] for x,y,r,n in D['holes']],nets=nets,planes=planes,ripped=[],keep=json.loads(sys.argv[4]) if len(sys.argv)>4 else []),open(sys.argv[2],'w'))
