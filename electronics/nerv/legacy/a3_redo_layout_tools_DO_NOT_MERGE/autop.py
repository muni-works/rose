# free-spot placer: courtyard boxes + vias + THT pads; targets = same-net pads
import json,re,math
c=json.load(open('cy.json')); D=json.load(open('s3.json')); d=json.load(open('lx/n.vcad'))
FP={x['ref']:x['footprintId'] for x in d['schematic']['components']}; nets=d['schematic']['nets']; nm={}
for n in (nets.items() if isinstance(nets,dict) else [(x['name'],x['pins']) for x in nets]):
    for q in n[1]: nm[q if isinstance(q,str) else '.'.join(map(str,q))]=n[0]
S={'C_1210':(2.3,1.6),'L_CommonMode':(1.84,2.73),'TSSOP-14':(3.85,2.75),'R_0402':(.93,.47),'C_0402':(.91,.46),'C_0603':(1.48,.73),'R_0603':(1.48,.73),'R_1206':(2.28,1.13),'SOT-23':(1.93,1.7),'D_SOD-323':(1.6,.95)}
# order matters; optional explicit target (x,y) where the net alone is not enough
PE=(59.9,47);PT=(57.4,47)
JOB=[('C1',(27,26)),('D44',None),('L4',PT),('D40',(62.4,47)),('D25',(64.9,47)),('Q35',(64,50)),('D42',PE),('D43',PE),('R93',PE),('R94',PE),('R91',PE),('R92',PE),('R101',(70,46)),('R102',None),('C96',None),('C94',None),('C95',None),('R95',None),('R96',None),('R97',None),('R98',None),('R99',None),('R100',None),('D41',None),('R706',(39.8,52)),('R707',(39.8,54)),('R708',(39.8,55)),('R82',None),('R83',None),('R80',None),('R81',None),('R44',None),('R45',None),('R46',None),('C88',None),('R610',None),('C86',None),('C87',None)]
jobs={j for j,_ in JOB}; ob={'F.Cu':[],'B.Cu':[]}
for k,v in c.items():
    if k not in jobs: ob[v[0]].append(v[1:5])
for p in D['pads']:
    if not p['smd'] and p['ref'] not in jobs:
        r=3.3 if p['ref'][0]=='H' and p['num']=='1' and p['ref'][1:].isdigit() else 1.0 if p['ref']=='J15' else (3.2 if p['num'] in '12' else 1.4) if p['ref']=='J1' else 1.75 if p['ref'] in('J11','J12','J13','J14') else .6
        [ob[l].append([p['x']-r,p['y']-r,p['x']+r,p['y']+r]) for l in ob]
import sys
ob['B.Cu']+=[[38.1,49.4,39.3,55.6]]
for v in re.finditer(r'\[EcadVia ([\d.]+) ([\d.]+) ([\d.]+)',open('/tmp/rose_pwr/electronics/nerv/nerv.loon').read()):
    x,y,r=float(v[1]),float(v[2]),float(v[3])/2+.12; [ob[l].append([x-r,y-r,x+r,y+r]) for l in ob]
pads={}
for p in D['pads']:
    if p['ref'] not in jobs: pads.setdefault(p['net'],[]).append((p['x'],p['y']))
import numpy as np
out={}
for ref,tg in JOB:
    w,h=next(v for k,v in S.items() if FP[ref].split(':')[1].startswith(k)); T=[]
    for k,n in nm.items():
        if k.split('.')[0]==ref and n not in('GND','+3V3','+5V') and n in pads: T.append(pads[n])
    if ref in('C96','R95','R96','R97','R98','R99','R100') : T=[[(75.1,52.1)]]*2+T
    if tg: T=[[tg]]*2+T
    best=None
    for lay in ob:
        O=np.array(ob[lay])
        for a in(0,90):
            W,H=(w,h) if a==0 else (h,w)
            X,Y=np.meshgrid(np.arange(.6+W,84.4-W,.2),np.arange(.6+H,55.45-H,.2)); X=X.ravel();Y=Y.ravel()
            ok=np.ones(len(X),bool)
            for o in O: ok&=~((X-W<o[2]-.005)&(X+W>o[0]+.005)&(Y-H<o[3]-.005)&(Y+H>o[1]+.005))
            X,Y=X[ok],Y[ok]; cost=np.zeros(len(X))+(.4 if lay=='F.Cu' else 0)
            for t in T: cost+=np.min([np.hypot(X-x,Y-y) for x,y in t],axis=0)
            if len(X):
                i=cost.argmin()
                if best is None or cost[i]<best[0]: best=(cost[i],lay,X[i],Y[i],a,W,H)
    if not best: print('NO SPOT',ref); continue
    q,lay,x,y,a,W,H=best; ob[lay].append([x-W,y-H,x+W,y+H]); out[ref]=('EcadPlace' if lay=='F.Cu' else 'EcadPlaceBack',round(x,2),round(y,2),a)
    for k,n in nm.items():
        if k.split('.')[0]==ref: pads.setdefault(n,[]).append((x,y))
    print(ref,lay,round(x,2),round(y,2),a,'cost',round(q,1))
json.dump(out,open('auto.json','w'))
