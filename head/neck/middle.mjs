// REPLACED by tray.mjs, kept for reference only. Writes middle.loon: the neck's middle part. Sits on the turn motor's disc, holds the nod motor between two uprights. x forward, y the robot's left, z up from the foot's edge.
// Turn stop: a screw head on the turn motor's fixed front runs in the groove underneath. Nod stop: the arm on the motor's disc meets the two ends of the left upright.
import fs from 'fs'
const f=v=>+v.toFixed(4),R=Math.PI/180
export const DISC=44.6,PAD=.8,TOP=50.3,AX=74,Y=22.1,T=3,RO=24.5,STOP=+(process.argv[3]??70),FWD=20,BACK=19,ARM=4.8
const at=(x,y,z,s)=>`[translate ${f(x)} ${f(y)} ${f(z)} ${s}]`,cyl=(r,h)=>`[cylinder ${f(r)} ${f(h)}]`,yc=(x,y,z,r,h)=>at(x,y,z,`[rotate -90 0 0 ${cyl(r,h)}]`),ycone=(x,y,z,a,b,h)=>at(x,y,z,`[rotate -90 0 0 [cone ${a} ${b} ${h}]]`)
const box=(x,y,z,a,b,c)=>at(x,y,z,`[cube ${f(a)} ${f(b)} ${f(c)}]`)
const poly=(z,h,p)=>`[extrude 0 0 ${f(h)} [sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${p.map(q=>q.map(f).join(' ')).join('  ')}]]]]]`
const ypoly=(y,h,p)=>`[extrude 0 ${f(h)} 0 [sketch 0 ${f(y)} 0 1 0 0 0 0 1 #[[polygon #[${p.map(q=>q.map(f).join(' ')).join('  ')}]]]]]`
const B=DISC+PAD,out=[];const L=(n,s)=>out.push(`[let ${n} ${s}]`)
L('plate',`[union ${at(0,0,DISC,cyl(16,PAD+1))} ${at(0,0,B,cyl(24.4,TOP-B))}]`)
// lower ends of the uprights: widen upward as the shell does, 0.3 of air to a 1.6 wall. Two layers, the inner one is wider
const low=(p)=>[...p.map(([z,x])=>[x,z]),...p.slice().reverse().map(([z,x])=>[-x,z])]
// outlines, x and z round the nod axis. arc(r,from,to): angle from straight up, clockwise seen from the left, x = r sin a
const arc=(r,a,b)=>{const n=Math.ceil(Math.abs(b-a)/3);return Array.from({length:n+1},(_,i)=>{const t=(a+(b-a)*i/n)*R;return[r*Math.sin(t),AX+r*Math.cos(t)]})}
const half=[[14,54],[10.9,52],[6.3,50],[3.9,49.2]],foot=[...half,...half.slice().reverse().map(([x,z])=>[-x,z])],J=Math.acos((AX-54)/RO)/R // where the ring meets the foot
const end=(r,b)=>b+Math.asin(ARM/r)/R // angle of the stop face at radius r
// feet: solid under the round nod motor, wider than the uprights' own ends. Inside corner is a 2.0 radius that follows the motor: turned round the nod axis
// One body per side, a row of cross-sections. The 2.0 radius up the uprights is 5-sided, it follows the motor and stays 0.6 clear of its edge
const FW=12,RM=25,FR=1.7,x0=Math.sqrt(RM*RM-(AX-TOP)**2),curve=(a,b,n)=>Array.from({length:n+1},(_,i)=>{const x=a+(b-a)*i/n;return[x,AX-Math.sqrt(RM*RM-x*x)]})
const sec=ra=>{const p=[[11,48.3],[FW+FR,49.2]];for(let i=0;i<=5;i++){const u=i/5*90*R;p.push([FW+FR-FR*Math.sin(u),TOP+FR-FR*Math.cos(u)])}const m=p.map(([x,z])=>[-x,z]).reverse(),c=[];for(let i=0;i<=16;i++){const x=FW-2*FW*i/16;c.push([x,AX-Math.sqrt(ra*ra-x*x)])}return[...p,...c,...m]}
const rows=[[16,RM]];for(let i=0;i<=5;i++){const u=i/5*90*R;rows.push([Y-2+2*Math.sin(u),RM-2+2*Math.cos(u)])}rows.push([Y+.5,RM-2])
const sk=(y,p)=>`[sketch 0 ${f(y)} 0 1 0 0 0 0 1 #[${p.map((a,i)=>[a,p[(i+1)%p.length]]).map(([a,b])=>`[line ${f(a[0])} ${f(a[1])} ${f(b[0])} ${f(b[1])}]`).join(' ')}]]`
for(const[g,n]of[[1,'ft0'],[-1,'ft1']])L(n,`[loft #[${(g>0?rows:rows.slice().reverse()).map(([y,ra])=>sk(g*y,sec(ra))).join('\n  ')}]]`)
// trough across the plate, so the radius fits under the motor's edge in the middle too
const tr=[...curve(-x0-.6,x0+.6,14),[x0+.6,TOP+1],[-x0-.6,TOP+1]]
const troughs=[ypoly(16,Y-16+3,tr),ypoly(-Y-3,Y-16+3,tr)]
const wide=[[12.2,49.2],[16,52],[17,56.5]],wd=[...wide,...wide.slice().reverse().map(([x,z])=>[-x,z])]
const EAR=28,pt=(r,a)=>arc(r,a,a+1)[0] // the two ends stand up as ears, so the stop's faces are 10 long
L('left',`[union ${ypoly(Y+.01,1.5,wd)} ${ypoly(Y,T,[pt(EAR,end(EAR,FWD)),pt(EAR,end(EAR,FWD)+9),...arc(RO,56,180-J).slice(0,-1),...foot,...arc(RO,180+J,304).slice(1),pt(EAR,360-end(EAR,BACK)-9),pt(EAR,360-end(EAR,BACK)),...arc(17.6,360-end(17.6,BACK),end(17.6,FWD))])}]`)
const E=Math.acos((84-AX)/RO)/R
L('right',`[union ${ypoly(-Y-1.51,1.5,wd)} ${ypoly(-Y-T,T,[...arc(RO,E,180-J).slice(0,-1),...foot,...arc(RO,180+J,360-E).slice(1)])}]`)
L('pivot',yc(0,-Y-T-6.2,AX,6,6.7)) // the right arm turns on it, plain bearing in between
const cl=[]
for(const a of[45,90,135,-45,-90,-135]){const x=20.75*Math.sin(a*R),z=AX-20.75*Math.cos(a*R);cl.push(yc(x,Y-1,z,1.7,T+2),ycone(x,Y+T-1.7,z,1.7,3.1,1.75))}
const cr=[],cp=[];for(const a of[75.5,-14.5,-104.5]){const x=19.25*Math.sin(a*R),z=AX-19.25*Math.cos(a*R);cr.push(yc(x,-Y-T-1,z,1.7,T+2),ycone(x,-Y-T-.05,z,3.1,1.7,1.75))}
// turn motor's disc: six M4 x 8 flat heads on 24, sunk by 0.9 so they reach 3.2 into the disc's 3.5; three pins on 19
for(let i=0;i<6;i++){const x=12*Math.cos(i*60*R),y=12*Math.sin(i*60*R);cp.push(at(x,y,DISC-1,cyl(2.2,9)),at(x,y,TOP-3.1,'[cone 2.2 5.4 3.2]'))}
for(const a of[30,150,270])cp.push(at(9.5*Math.cos(a*R),9.5*Math.sin(a*R),DISC-1,cyl(2.03,4.4)))
// groove for the turn stop's screw head (5.5 across, 3 high) at the back; its two ends are the stops. Wires pass behind the plate
const h=2.75/20.75/R+STOP,g=[];for(let i=0;i<=24;i++){const a=(180-h+2*h*i/24)*R;g.push([30*Math.cos(a),30*Math.sin(a)])}for(let i=24;i>=0;i--){const a=(180-h+2*h*i/24)*R;g.push([17.4*Math.cos(a),17.4*Math.sin(a)])}
cp.push(poly(B-1,3.5,g));const w=[];for(let i=0;i<=16;i++){const a=(180-54+108*i/16)*R;w.push([30*Math.cos(a),30*Math.sin(a)])}for(let i=16;i>=0;i--){const a=(180-54+108*i/16)*R;w.push([23.6*Math.cos(a),23.6*Math.sin(a)])}cp.push(poly(B-1,8,w))
fs.writeFileSync(process.argv[2]??'middle.loon',`;; Neck, middle part. Aluminium 6061-T6 or 6082-T6, milled. DRAWING, do not make, nothing tested. Written by middle.mjs.
;; z 0 is the foot's edge. Turn motor's disc at ${DISC}, nod axis at ${AX}. Turn stops at ${STOP} each way, nod ${FWD} down and ${BACK} back.
${out.join('\n')}
${[['l','left',cl],['r','right',cr],['p0','plate',[...cp,...troughs]]].map(([n,b,c])=>`[let ${n} [pipe ${b}
${c.map(q=>'  [difference '+q+']').join('\n')}]]`).join('\n')}
[let p [union ft1 [union ft0 p0]]]
[union [union r pivot] [union p l]]
`)
