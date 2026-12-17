"""Envelope packing search: does the battery + nerv + CM5 + neck servo + speaker fit in the egg? Boxes vs an ellipsoid with a 3 mm wall. Set NERV before running."""
NERV = (110, 46, 8)
BRAIN = (100, 79, 22)   # nogn mini: 100x79 carrier + RK1 + heatsink
BATT = (84, 88, 37)   # hart mini print-ready case, claude/battery-line @ 2e00cae
import itertools, numpy as np
RX,RY,RZ,OX=110,82,89,-8; WALL=3
def corners(ext,at): return [np.array(at)+np.array(s)*np.array(ext)/2 for s in itertools.product((-1,1),repeat=3)]
def inside(ext,at): return all(((c[0]-OX)/(RX-WALL))**2+(c[1]/(RY-WALL))**2+(c[2]/(RZ-WALL))**2<=1 for c in corners(ext,at))
def ov(a,b): return all(abs(a[1][i]-b[1][i])<(a[0][i]+b[0][i])/2 for i in range(3))
def check(L):
    ok=True
    for n,b in L.items():
        if n.startswith("hip"): continue
        if not inside(*b): print("  pokes out:",n); ok=False
    for (n1,b1),(n2,b2) in itertools.combinations(L.items(),2):
        if ov(b1,b2): print("  clash:",n1,"x",n2); ok=False
    return ok
hips={"hip yaw L":((32,32,22),(-4,34,-36)),"hip yaw R":((32,32,22),(-4,-34,-36))}
layouts={
 "A battery vertical back, boards across front-low":{**hips,
   "battery":((72,29,78),(-48,0,2)),"neck servo":((40,20,51),(50,0,16)),
   "carrier":((52,70,5),(4,0,-12)),"cm5":((40,55,12),(4,0,-3.5)),"speaker":((28,28,8),(-48,0,50))},
 "B battery flat on top of hips, boards vertical behind neck":{**hips,
   "battery":((78,72,29),(-20,0,-8)),"neck servo":((40,20,51),(50,0,16)),
   "carrier":((5,70,52),(20,0,26)),"cm5":((12,55,40),(9,0,26)),"speaker":((28,28,8),(-50,0,30))},
}
for k,L in layouts.items():
    print(k); print("  OK" if check(L) else "")

import random
random.seed(1)
def perms(e): return set(itertools.permutations(e))
best=None
for scale in (1.0,):
    RX,RY,RZ=110*scale,82*scale,89*scale
    found=None
    for _ in range(60000):
        L={**hips}
        L["neck servo"]=((40,20,51),(random.uniform(30,60),0,random.uniform(0,25)))
        L["battery"]=(random.choice(list(perms(BATT))),(random.uniform(-60,20),0,random.uniform(-30,40)))
        ce=random.choice(list(perms(NERV))); cm=random.choice(list(perms(BRAIN)))
        cp=(random.uniform(-60,40),0,random.uniform(-25,50)); 
        L["carrier"]=(ce,cp)
        # cm5 stacked on carrier along carrier's thin axis
        ax=ce.index(min(ce)); off=[0,0,0]; off[ax]=(min(ce)+ {0:cm[0],1:cm[1],2:cm[2]}[ax])/2
        L["cm5"]=(cm,tuple(np.array(cp)+off))
        L["speaker"]=((28,28,8),(random.uniform(-70,40),0,random.uniform(-20,55)))
        import io,contextlib
        with contextlib.redirect_stdout(io.StringIO()): ok=check(L)
        if ok: found=L; break
    print("scale",scale,"fits" if found else "no fit found")
    if found:
        for k,v in found.items(): print("  ",k,v[0],tuple(round(x) for x in v[1]))
        break

# chosen layout (model.py INTERNALS), checked directly against the x1.2 egg
RX,RY,RZ=110,82,89
CHOSEN={**hips,"neck servo":((40,20,51),(58,0,19)),"battery":((88,84,37),(-11,0,24)),
 "carrier":((110,46,8),(-28,0,-21)),"cm5":((100,79,22),(-28,0,-6)),"speaker":((28,28,8),(-48,0,51))}
print("chosen layout:", "OK" if check(CHOSEN) else "FAILS")
