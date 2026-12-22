# zones: overlap of outlines of different nets on one layer, priority, filled area/pieces
import pcbnew,sys,itertools
b=pcbnew.LoadBoard(sys.argv[1]); Z=[]
for z in b.Zones():
    if z.GetIsRuleArea(): continue
    for l in z.GetLayerSet().CuStack(): Z.append((z,l,z.GetNetname(),z.GetAssignedPriority()))
eq=[];hi=[]
for (a,la,na,pa),(c,lc,nc,pc) in itertools.combinations(Z,2):
    if la!=lc or na==nc: continue
    p=pcbnew.SHAPE_POLY_SET(a.Outline()); p.BooleanIntersection(c.Outline()); A=p.Area()/1e12
    if A>.01: (eq if pa==pc else hi).append((round(A,1),na,nc,b.GetLayerName(la),pa,pc))
print(len(Z),'zones; EQUAL-priority overlaps',len(eq)); [print('  EQ',x) for x in sorted(eq,reverse=True)]
P={'GND','+3V3','VBUS48'}; h2=[x for x in hi if not (x[1] in P or x[2] in P)]
print('different-priority overlaps',len(hi),'of which not with a plane net',len(h2)); [print('  ',x) for x in sorted(h2,reverse=True)]
for z,l,n,p in Z:
    f=z.GetFilledPolysList(l); print('  %-8s %-6s prio %2d outline %7.1f filled %7.1f in %d'%(n,b.GetLayerName(l),p,z.Outline().Area()/1e12,f.Area()/1e12,f.OutlineCount()))
