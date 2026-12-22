import pcbnew,sys
b=pcbnew.LoadBoard('/tmp/a3tools/pw/base.kicad_pcb'); mm=lambda v:round(v*1e6); F={f.GetReference():f for f in b.GetFootprints()}
P0={r:(f.GetPosition().x/1e6,f.GetPosition().y/1e6,f.GetOrientationDegrees()) for r,f in F.items()}
R=lambda r,d=180:P0[r][2]+d
MV={ # input chain
'Q1':(29.4,14,90),'RS1':(36.65,14,-90),'Q2':(43.8,14,-90),'Q3':(54.5,14,-90),'F1':(40.0,24,180),'Q4':(55.0,24.4,0),'FB1':(37.5,4.7,90),'C1':(28.3,24.2,0),'D1':(29.0,23.3,P0['D3'][2]),'D3':(54.5,16.1,P0['D1'][2]),
# P1
'Q21':(P0['Q21'][0],P0['Q21'][1],R('Q21')),'Q11':(17.0,27.4,P0['Q11'][2]),'RS11':(22.1,25.0,P0['RS11'][2]),'Q31':(22.1,14.4,P0['Q31'][2]),'Q32':(22.1,18.3,P0['Q32'][2]),
# P3
'Q13':(P0['Q23'][0],P0['Q23'][1],P0['Q23'][2]),'Q23':(68.0,25.4,R('Q23')),'Y4':(63.1,27.4,P0['Y4'][2]),'FB3':(63.3,23.6,0),
# P4
'Q14':(P0['Q14'][0],P0['Q14'][1]+1.4,R('Q14')),'Q24':(P0['Q24'][0],P0['Q24'][1]+1.4,R('Q24')),
# P5
'Q25':(P0['Q15'][0],P0['Q15'][1],R('Q15')),'Q15':(P0['Q25'][0],P0['Q25'][1],P0['Q25'][2]),
}
import json,os
if os.path.exists('/tmp/a3tools/pw/extra.json'): MV.update({k:(v[0],v[1],P0[k][2]+v[2]) for k,v in json.load(open('/tmp/a3tools/pw/extra.json')).items()})
for r,(x,y,a) in MV.items(): F[r].SetPosition(pcbnew.VECTOR2I(mm(x),mm(y))); F[r].SetOrientationDegrees(a)
fixed='J1 J5 J7 J11 J12 J13 J14 J15 H1 H2 H3 H4'.split(); assert not set(fixed)&set(MV)
cy=lambda f:f.GetCourtyard(pcbnew.B_CrtYd if f.IsFlipped() else pcbnew.F_CrtYd)
def bb(p): q=p.GetBoundingBox(); return tuple(round(v/1e6,1) for v in(q.GetLeft(),q.GetTop(),q.GetRight(),q.GetBottom()))
for r in MV:
    if r[0] in 'QR' and r not in('Q31','Q32'): print(r,{p.GetNumber()+':'+p.GetNetname():bb(p) for p in F[r].Pads() if p.GetNumber()})
seen=set()
for r in MV:
    for g in F.values():
        k=tuple(sorted((r,g.GetReference())))
        if k[0]==k[1] or k in seen: continue
        seen.add(k)
        if g.IsFlipped()==F[r].IsFlipped():
            a=pcbnew.SHAPE_POLY_SET(cy(F[r])); a.BooleanIntersection(cy(g))
            if a.Area()>5e9: print('OVERLAP',*k,round(a.Area()/1e12,2),'mm2', [round(v/1e6,2) for v in(g.GetPosition().x,g.GetPosition().y)],g.GetValue())
        for p in F[r].Pads():   # THT collisions
            for q in g.Pads():
                if (p.HasHole() or q.HasHole()) and p.GetNetname()!=q.GetNetname() and p.GetBoundingBox().Intersects(q.GetBoundingBox()): print('THT',r,g.GetReference()); break
b.Save('/tmp/a3tools/pw/s2.kicad_pcb')
