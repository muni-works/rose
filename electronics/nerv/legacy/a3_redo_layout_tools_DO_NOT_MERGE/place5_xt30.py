# rewrite port 5 / J15 / J16 / seat placement, vias and pours in nerv.loon (idempotent)
import re,sys
p='/tmp/rose_pwr/electronics/nerv/nerv.loon'; T=open(p).read()
B,F='EcadPlaceBack','EcadPlace'
P={'J15':(F,59.9,44.27,270),'J16':(B,65.0,52.8,180),
'Q25':(B,55.8,46.6,0),'Q15':(B,55.8,50.3,0),'RS15':(B,54.4,54.05,0),'U15':(B,44.0,52.5,0),
'R700':(B,48.6,51.0,0),'R701':(B,48.6,52.1,0),'R704':(B,51.6,50.5,0),'R705':(B,51.6,51.45,0),
'C702':(B,46.3,48.7,0),'C704':(B,55.0,43.85,0),'C703':(B,57.0,41.1,180),'C700':(B,42.5,47.6,0),
'R702':(B,41.2,45.2,0),'C701':(B,43.4,45.2,0),'R703':(B,45.6,45.2,0),
'L4':(B,61.35,47.73,90),'D25':(B,66.15,47.65,0),'U33':(B,74.6,51.9,270),
'D40':(F,74.3,50.0,0),'R80':(F,73.4,52.3,0),'R81':(F,75.4,52.3,0),'R82':(F,73.4,53.3,0),'R83':(F,75.4,53.3,0)
}
AUTO='Q35 R91 R92 D42 D43 C94 C95 C96 D41 R95 R96 R97 R98 R99 R100 R101 R102 R706 R707 R708'.split()
import json,os
if os.path.exists('auto.json'): P.update({k:tuple(v) for k,v in json.load(open('auto.json')).items()})
for r,(c,x,y,a) in P.items():
    l=f'[{c} "{r}" {x:.2f} {y:.2f} {float(a)}]'; T,n=re.subn(r'\[EcadPlace(?:Back)? "'+r+r'" [^\]]*\]',l,T)
    if not n: T=re.sub(r'(\[EcadPlace "R86" [^\]]*\])',r'\1\n'+l,T,count=1)
# old P5 copper out: P5_* rects/vias, VBUS48 + GND arrays that served the old spot
T=re.sub(r'\n\[EcadPourRect "P5_[^\]]*\]','',T); T=re.sub(r'\n\[EcadVia [^\]]*"P5_[^\]]*\]','',T)
def kill(m):
    x,y=float(m[1]),float(m[2]); return '' if (58<x<65 and 47.9<y<52.6 and m[3] in('GND','VBUS48')) or (47.5<x<50.5 and 53<y<56) else m[0]
T=re.sub(r'\n\[EcadVia ([\d.]+) ([\d.]+) [^\]]*"(\w+)"\]',kill,T)
for s in ('[EcadPourRect "VBUS48" "B.Cu" 58.20 48.90 62.30 52.40 44]','[EcadPourRect "GND" "F.Cu" 60.80 47.85 63.30 51.40 39]','[EcadPourRect "GND" "F.Cu" 62.00 47.85 65.35 49.20 39]'): T=T.replace('\n'+s,'')
R=[('P5_SH','B.Cu',55.4,49.0,57.9,55.4,57),('P5_SRC','B.Cu',53.4,45.9,55.2,51.5,58),('P5_OUT','B.Cu',55.4,45.3,61.4,47.5,59),('P5_OUT','B.Cu',57.4,39.7,61.4,47.5,59),('VBUS48','B.Cu',45.9,53.55,52.6,55.6,44)]
T=re.sub(r'\n\[EcadPourRect "VBUS48" "B.Cu" 45.90[^\]]*\]','',T)
V=[(x,y,'VBUS48') for x in(48.4,48.95,49.5) for y in(54.0,54.6,55.2)]
rs=''.join('\n[EcadPourRect "%s" "%s" %.2f %.2f %.2f %.2f %d]'%r for r in R); vs=''.join('\n[EcadVia %.3f %.3f 0.45 0.20 "%s"]'%v for v in V)
i=[m.end() for m in re.finditer(r'\[EcadPourRect [^\]]*\]',T)][-1]; T=T[:i]+rs+T[i:]
i=[m.end() for m in re.finditer(r'\[EcadVia [^\]]*\]',T)][-1]; T=T[:i]+vs+T[i:]
open(p,'w').write(T)
