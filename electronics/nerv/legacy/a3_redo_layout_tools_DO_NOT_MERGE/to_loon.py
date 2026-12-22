# write placement, pours, vias, classes into nerv.loon
import re,json,sys
p='/tmp/rose_pwr/electronics/nerv/nerv.loon'; L=open(p).read()
FP=json.load(open('/tmp/a3tools/pw/fp2.json')); F0=json.load(open('/tmp/a3tools/pw/fp0.json'))
FP['R404']=(19.95,37.7,90.0,False)
n=0
for r,(x,y,a,fl) in FP.items():
    if r in F0 and r!='R404' and [round(v,3) for v in F0[r][:2]]==[round(x,3),round(y,3)] and abs(F0[r][2]-a)<.01: continue
    k='EcadPlaceBack' if fl else 'EcadPlace'; new='[%s "%s" %.2f %.2f %.1f]'%(k,r,x,y,(-a)%360)
    L,c=re.subn(r'\[EcadPlace(Back)? "%s" [^\]]*\]'%re.escape(r),new,L); assert c==1,(r,c); n+=1
L=L.replace('[EcadClass "HV" 0.20 0.20 0.45 0.20]',';; HV current runs in the pours below; this width is only for sense taps to controller pins.\n[EcadClass "HV" 0.20 0.20 0.45 0.20]')
R=[('VIN_RAW',40,[('F',42.5,20.95,51.0,29.2),('F',44.2,28.4,51.0,34.6)]),
('VIN_F',41,[('F',24.0,17.4,34.3,20.75),('F',24.4,20.0,34.3,27.6),('F',33.0,20.95,42.3,27.6)]),
('VIN',42,[('F',24.0,7.0,38.65,13.6),('F',24.0,13.0,34.5,17.0),('F',36.2,5.4,38.65,7.6)]),
('VIN_S',43,[('F',34.75,14.3,59.8,20.75),('F',38.85,12.4,59.8,15.0),('F',51.3,20.0,59.8,28.0)]),
('VBUS48',44,[('F',38.95,6.4,60.4,12.1),('F',60.0,9.9,64.2,12.7),('F',20.9,20.1,24.1,23.6),('B',20.4,28.6,24.4,33.6),('F',55.9,31.4,58.8,35.4),('B',58.2,48.9,62.3,52.4)]),
('P1_SH',45,[('F',14.3,26.1,20.2,31.05),('F',19.5,26.4,24.0,30.4)]),('P1_SRC',46,[('F',14.2,19.8,19.8,25.7)]),('P1_OUT',47,[('F',10.0,13.0,19.9,17.9),('F',13.6,13.0,19.9,19.5)]),
('P2_SH',48,[('F',20.3,35.1,26.0,40.6),('B',20.3,35.1,26.0,40.6)]),('P2_SRC',49,[('F',14.65,31.3,25.7,34.6)]),('P2_OUT',50,[('F',9.8,31.0,14.05,35.6),('F',13.0,31.3,14.45,36.6),('F',13.55,34.85,19.8,40.6)]),
('P3_SH',51,[('F',65.2,11.4,70.6,19.6)]),('P3_SRC',52,[('F',65.3,19.8,70.8,23.7)]),('P3_OUT',53,[('F',65.3,24.1,70.8,29.4),('F',70.0,24.1,75.1,28.2)]),
('P4_SH',54,[('F',54.8,36.5,64.7,42.0)]),('P4_SRC',55,[('F',60.6,32.0,70.8,36.2)]),('P4_OUT',56,[('F',65.3,36.5,71.35,42.0),('F',71.1,40.9,75.1,46.0)]),
('P5_SH',57,[('F',65.6,42.2,70.9,49.3),('B',65.2,46.5,70.9,50.4)]),('P5_SRC',58,[('F',60.8,42.2,65.3,47.6)]),('P5_OUT',59,[('F',55.0,42.2,60.4,48.6),('F',58.0,48.0,60.4,51.4)]),
('GND',39,[('F',60.8,47.85,63.3,51.4),('F',62.0,47.85,65.35,49.2)])]
def g(x0,y0,nx,ny,px,py): return [(x0+i*px,y0+j*py) for i in range(nx) for j in range(ny)]
V=[('VBUS48','Q2 source to In3',g(39.5,11.0,11,2,.75,.7),.5,.25),('VBUS48','Q3 source to In3',g(50.2,11.0,11,2,.75,.7),.5,.25),
('VBUS48','RS11 feed',g(21.2,20.45,5,1,.62,.6),.45,.2),('VBUS48','RS12 feed',g(21.0,30.0,6,1,.6,.6)+[(24.1,28.95)],.45,.2),
('VBUS48','RS14 feed',g(56.2,31.7,5,2,.55,.55),.45,.2),('VBUS48','RS15 feed',g(58.6,49.3,1,6,.5,.55)+g(59.6,52.0,5,1,.6,.5),.45,.2),
('P2_SH','RS12 (back) up to Q12 tab, filled and capped',g(23.45,37.0,4,4,.5,.5),.4,.2),('P5_SH','Q15 tab down to RS15 (back)',g(66.0,47.4,8,2,.6,.6),.45,.2),
('GND','J15 return to In1/B',g(62.75,48.15,4,2,.6,.55),.45,.2)]
o=[';; ---- power pours. [EcadPourRect net layer x0 y0 x1 y1 priority]. One priority per net; pours of',';; different nets must not overlap. Targets and checks: POWER_COPPER.md.']
for net,pr,rs in R: o+=['[EcadPourRect "%s" "%s.Cu" %.2f %.2f %.2f %.2f %d]'%(net,l,*q,pr) for l,*q in rs]
o+=[';; ---- power via arrays. [EcadVia x y diameter drill net]']
for net,c,ps,s,d in V: o+=[';; '+net+': '+c]+['[EcadVia %.3f %.3f %.2f %.2f "%s"]'%(x,y,s,d,net) for x,y in ps]
a='[EcadPour "+3V3" "In4.Cu"]\n'; assert a in L
L=re.sub(r';; ---- power pours\..*?(?=\n\[EcadPlace)','',L,flags=re.S)
i=L.index(a)+len(a); L=L[:i]+'\n'.join(o)+'\n'+L[i:].lstrip('\n'); open(p,'w').write(L); print('placements changed',n)
