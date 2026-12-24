// Writes tray.loon: the neck's middle part, milled from 7075 plate. x forward, y the robot's left, z up from the foot's edge. Sits on the turn motor's disc at 44.6. The turn stop is a groove in its underside, the nod stop is two blocks on the left upright (stops.mjs).
// Two set-ups: held by its foot, everything above and both sides; then turned over, the underside. Smallest inside radius 2.5 between floor and uprights, 3 at the groove's ends.
import fs from 'fs';import{ear,FACE}from'./stops.mjs'
const R=Math.PI/180,f=v=>+v.toFixed(4),T=2,RI=2.5,TOP=48.6,DISC=44.6,B=45.1,AX=74,Y=22.1,RO=24.5,RR=17,EAR=28.5,cy=Y-RI
const L=[],n=(k,s)=>L.push(`[let ${k} ${s}]`),pts=p=>p.map(q=>q.map(f).join(' ')).join('  ')
const xy=(z,h,p)=>`[extrude 0 0 ${f(h)} [sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${pts(p)}]]]]]`
const xz=(y,h,p)=>`[extrude 0 ${f(h)} 0 [sketch 0 ${f(y)} 0 1 0 0 0 0 1 #[[polygon #[${pts(p)}]]]]]`
const yz=(x,h,p)=>`[extrude ${f(h)} 0 0 [sketch ${f(x)} 0 0 0 1 0 0 0 1 #[[polygon #[${pts(p)}]]]]]`
const at=(x,y,z,s)=>`[translate ${f(x)} ${f(y)} ${f(z)} ${s}]`,yc=(x,y,z,r,h)=>at(x,y,z,`[rotate -90 0 0 [cylinder ${r} ${h}]]`),yk=(x,y,z,a,b,h)=>at(x,y,z,`[rotate -90 0 0 [cone ${a} ${b} ${h}]]`)
const arc=(r,a,b)=>{const m=Math.ceil(Math.abs(b-a)/3);return Array.from({length:m+1},(_,i)=>{const t=(a+(b-a)*i/m)*R;return[r*Math.sin(t),AX+r*Math.cos(t)]})}
const pt=(r,a)=>arc(r,a,a+1)[0],EF=ear(1),EB=ear(-1) // each ear carries a block's second screw and is as wide as the block down to the motor's screw
// floor: round pad on the disc, then 3.5 thick, inside the neck's outline. 2.5 radius up into both uprights
n('pad',`[translate 0 0 ${DISC} [cylinder 15.5 1.2]]`)
{const p=[],q=23.9,X=16.5,a0=Math.asin(X/q)/R;for(const[a,b]of[[-a0,a0],[180-a0,180+a0]])for(let k=0;k<=24;k++){const t=(a+(b-a)*k/24)*R;p.push([q*Math.sin(t),q*Math.cos(t)])}n('floor',xy(B,TOP-B,p.reverse()))}
// upright with its corner to the floor: one section, as long as the part, cut to its outline
const sec=[[Y+T,44],[Y+T,102],[Y,102]];for(let k=12;k>=0;k--){const a=k/12*90*R;sec.push([cy+RI*Math.sin(a),48.606+RI-RI*Math.cos(a)])}sec.push([12,48.606],[12,44])
for(const g of[1,-1])n(g>0?'sl':'sr',yz(-32,64,g>0?sec:sec.map(([y,z])=>[-y,z]).reverse()))
const half=[[16.6,54],[14.4,52],[11,50],[8.6,48.55],[6.5,47.1],[5,45.4]],foot=[...half,...half.slice().reverse().map(([x,z])=>[-x,z])],J=45
n('left',xz(8,20,[pt(20.4,59),pt(22,51.5),...arc(EAR,44.5,92),...arc(RO,106,180-J),...foot,...arc(RO,180+J,254),...arc(EAR,268,315.5),pt(22,308.5),pt(20.4,301),...arc(RR,360-FACE-5,FACE+5)]))
const e=Math.acos((84-AX)/RO)/R;n('right',xz(-28,20,[...arc(RO,e,180-J),...foot,...arc(RO,180+J,360-e)]))
const c=[]
for(let i=0;i<6;i++){const x=12*Math.cos(i*60*R),y=12*Math.sin(i*60*R);c.push(at(x,y,DISC-1,'[cylinder 2.2 6]'),at(x,y,46.7,'[cone 1.9 4.6 2.7]'))}  // M4 x 8 flat heads, tops at 49.4: 3.2 into the disc's 3.5
for(const a of[30,150,270])c.push(at(9.5*Math.cos(a*R),9.5*Math.sin(a*R),DISC-1,'[cylinder 2.03 6]'))
for(const a of[45,90,-45,-90]){const x=20.75*Math.sin(a*R),z=AX-20.75*Math.cos(a*R);c.push(yc(x,Y-1,z,1.7,T+2));if(Math.abs(a)!==90)c.push(yk(x,Y+T-1.4,z,1.7,3.2,1.5))} // at 90 the head sits in the stop block, so no sink here
for(const a of[75.5,-14.5,-104.5]){const x=19.25*Math.sin(a*R),z=AX-19.25*Math.cos(a*R);c.push(yc(x,-Y-T-1,z,1.7,T+2),yk(x,-Y-T-.1,z,3.2,1.7,1.5))}
for(const e of[EF,EB])c.push(yc(e.x,Y-1,e.z,1.25,T+2)) // tapped M3 through the sheet, load is across it
c.push(yc(0,-Y-T-1,AX,2.2,T+2),yk(0,-Y-1.9,AX,2.2,4.2,2)) // M4 flat head from inside holds the turned pivot
// turn stop: a low M3 head (5.5 across, 2.0 high) on the turn motor's fixed front runs in this groove. Its ends are a 6 cutter's own radius, so they fit round the head. Between them it is 0.6 wider toward the middle: 0.8 of air there
{const A=20.75,e=70-(3-2.75)/A/R,C=s=>[-A*Math.cos(e*R),s*A*Math.sin(e*R)],p=[],P=(r,a)=>[-r*Math.cos(a*R),r*Math.sin(a*R)]
 const i=e-3;for(let a=-i;a<=i+.01;a+=i/18)p.push(P(A-3.6,a));const end=s=>{const o=[],[x,y]=C(s);for(let k=1;k<=9;k++){const t=k*10*R,u=[Math.cos(e*R),-s*Math.sin(e*R)],v=[Math.sin(e*R),s*Math.cos(e*R)];o.push([x+3*(u[0]*Math.cos(t)+v[0]*Math.sin(t)),y+3*(u[1]*Math.cos(t)+v[1]*Math.sin(t))])}o.push([x+3*Math.sin(e*R)-8*Math.cos(e*R),y+s*(3*Math.cos(e*R)+8*Math.sin(e*R))]);return o}
 p.push(...end(1),[-32,33],[-32,-33],...end(-1).reverse());c.push(xy(B-1,3,p.reduce((s,a,i)=>{const b=p[(i+1)%p.length];return s+a[0]*b[1]-b[0]*a[1]},0)<0?p.slice().reverse():p))}
fs.writeFileSync(process.argv[2]??'tray.loon',`;; Neck, middle part. Milled from 7075-T651 plate. DRAWING, do not make, nothing tested. Written by tray.mjs.
${L.join('\n')}
[pipe [union [intersection right sr] [union [intersection left sl] [union pad floor]]]
${c.map(q=>'  [difference '+q+']').join('\n')}]
`)
