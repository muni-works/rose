# apply nerv.loon placement + pours + vias to a board. sync.py nerv.loon base out aff|all|hv
import pcbnew,sys,re,json
loon,src,dst,strip=sys.argv[1:5]; T=open(loon).read(); b=pcbnew.LoadBoard(src); sys.path.insert(0,'/tmp/a3tools/pw'); import netsync; netsync.run(b,'/tmp/a3tools/pw/lx/n.vcad'); mm=lambda v:round(float(v)*1e6); N={str(k):v for k,v in b.GetNetsByName().items()}; F={f.GetReference():f for f in b.GetFootprints()}
Q=r'"([^"]+)"'; num=r'([-\d.]+)'; n=0
for m in re.finditer(r'\[EcadPlace(Back)? '+Q+' '+' '.join([num]*3)+r'\]',T):
    f=F[m[2]]; p=pcbnew.VECTOR2I(mm(m[3]),mm(m[4])); a=(-float(m[5]))%360
    if f.IsFlipped()!=bool(m[1]): f.Flip(f.GetPosition(),pcbnew.FLIP_DIRECTION_LEFT_RIGHT)
    if f.GetPosition()!=p or abs((f.GetOrientationDegrees()-a+180)%360-180)>.01: f.SetPosition(p); f.SetOrientationDegrees(a); n+=1
HV=set(re.findall(r'\[EcadInClass '+Q+' "HV"\]',T)); AFF=set(json.load(open('/tmp/a3tools/pw/aff.json'))) if strip=='aff' else set()
for t in list(b.GetTracks()):
    if strip=='all' or t.GetNetname() in HV|AFF: b.Delete(t)
planes=set(re.findall(r'\[EcadPour '+Q+' '+Q+r'\]',T))
for z in list(b.Zones()):
    if z.GetIsRuleArea(): continue
    ls=[b.GetLayerName(l) for l in z.GetLayerSet().CuStack()]
    if not any((z.GetNetname(),l) in planes for l in ls): b.Delete(z)
    else: z.SetAssignedPriority(0)
Z=0; import collections; GR=collections.defaultdict(list)
for m in re.finditer(r'\[EcadPourRect '+Q+' '+Q+' '+' '.join([num]*4)+r' (\d+)\]',T): GR[m[1],m[2],int(m[7])].append([mm(m[i]) for i in(3,4,5,6)])
for (net,lay,pr),rs in GR.items():
    u=pcbnew.SHAPE_POLY_SET()
    for x0,y0,x1,y1 in rs:
        q=pcbnew.SHAPE_POLY_SET(); q.NewOutline(); [q.Append(x,y) for x,y in((x0,y0),(x1,y0),(x1,y1),(x0,y1))]; u.BooleanAdd(q)
    u.Simplify()
    for k in range(u.OutlineCount()):   # one zone per connected outline, windows kept as holes
        z=pcbnew.ZONE(b); z.SetLayer(b.GetLayerID(lay)); z.SetNet(N[net]); z.SetAssignedPriority(pr); z.SetPadConnection(pcbnew.ZONE_CONNECTION_FULL); z.SetLocalClearance(mm(.2)); z.SetMinThickness(mm(.25)); z.SetIslandRemovalMode(pcbnew.ISLAND_REMOVAL_MODE_ALWAYS)
        o=z.Outline(); o.AddOutline(u.Outline(k)); [o.AddHole(u.Hole(k,j)) for j in range(u.HoleCount(k))]; b.Add(z); Z+=1
V=0
for m in re.finditer(r'\[EcadVia '+' '.join([num]*4)+' '+Q+r'\]',T):
    v=pcbnew.PCB_VIA(b); v.SetPosition(pcbnew.VECTOR2I(mm(m[1]),mm(m[2]))); v.SetViaType(pcbnew.VIATYPE_THROUGH); v.SetLayerPair(pcbnew.F_Cu,pcbnew.B_Cu); v.SetWidth(pcbnew.F_Cu,mm(m[3])); v.SetDrill(mm(m[4])); v.SetNet(N[m[5]]); b.Add(v); V+=1
for f in F.values(): f.BuildCourtyardCaches()
cy=lambda f:f.GetCourtyard(pcbnew.B_CrtYd if f.IsFlipped() else pcbnew.F_CrtYd); L=list(F.values())
for i,f in enumerate(L):
    for g in L[i+1:]:
        if f.IsFlipped()==g.IsFlipped() and f.GetBoundingBox(False).Intersects(g.GetBoundingBox(False)):
            a=pcbnew.SHAPE_POLY_SET(cy(f)); a.BooleanIntersection(cy(g))
            if a.Area()>2e10: print('OVERLAP',f.GetReference(),g.GetReference(),round(a.Area()/1e12,2))
pcbnew.ZONE_FILLER(b).Fill(b.Zones()); b.Save(dst); print('moved',n,'pours',Z,'vias',V)
