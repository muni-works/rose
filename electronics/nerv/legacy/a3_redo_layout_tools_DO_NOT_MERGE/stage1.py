import pcbnew,sys
b=pcbnew.LoadBoard('/tmp/a3tools/pw/base.kicad_pcb'); mm=lambda v:round(v*1e6); F={f.GetReference():f for f in b.GetFootprints()}
MV={'Q1':(30.2,14,90),'RS1':(37.3,14,-90),'Q2':(44.3,14,-90),'Q3':(54.9,14,-90),'F1':(40.0,24,180),'Q4':(55.0,24.4,None),'FB1':(37.5,4.7,'flip'),'C1':(28.9,24.2,None),'D1':(29.5,23.3,'as D3'),'D3':(54.5,16.1,'as D1')}
rot={r:F[r].GetOrientationDegrees() for r in F}
for r,(x,y,a) in MV.items():
    f=F[r]; f.SetPosition(pcbnew.VECTOR2I(mm(x),mm(y)))
    if a=='flip': f.SetOrientationDegrees(rot[r]+180)
    elif isinstance(a,str): f.SetOrientationDegrees(rot[a[3:]])
    elif a is not None: f.SetOrientationDegrees(a)
b.Save('/tmp/a3tools/pw/s1.kicad_pcb')
for r in MV:
    f=F[r]; print(r,f.GetOrientationDegrees(),'B' if f.IsFlipped() else 'F',end=' ')
    for p in f.Pads():
        q=p.GetBoundingBox(); print(p.GetNumber()+':'+p.GetNetname(),*(round(v/1e6,1) for v in(q.GetLeft(),q.GetTop(),q.GetRight(),q.GetBottom())),end=' | ')
    print()
# courtyard overlaps
def cy(f):
    l=pcbnew.B_CrtYd if f.IsFlipped() else pcbnew.F_CrtYd; return f.GetCourtyard(l)
L=list(F.values())
for r in MV:
    for g in L:
        if g.GetReference()==r or g.IsFlipped()!=F[r].IsFlipped(): continue
        a=pcbnew.SHAPE_POLY_SET(cy(F[r])); a.BooleanIntersection(cy(g)); 
        if a.Area()>1e9: print('OVERLAP',r,g.GetReference(),round(a.Area()/1e12,2),'mm2')
# side-independent: THT pads of J1 etc vs B parts not needed here
