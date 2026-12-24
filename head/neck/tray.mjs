// Writes tray.loon: the neck's middle part, milled from 7075 plate. x forward, y the robot's left, z up from the foot's edge. Sits on the turn motor's disc at 44.6. The turn stop is a groove in its underside, the nod stops are part of the left upright (outline in stops.mjs).
// Two set-ups: held by its foot, everything above and both sides; then turned over, the underside. Smallest inside radius 2.5 between floor and uprights, 3 at the groove's ends.
import fs from 'fs';import{stop,FACE,out}from'./stops.mjs'
const R=Math.PI/180,f=v=>+v.toFixed(4),T=2,TL=3.5,TM=3,TR=4.5,ZM=53,ZR=78,YB=28.85,ZS=62.8,RI=2.5,TOP=48.6,DISC=44.6,B=45.1,AX=74,Y=22.1,RO=24.5,RW=26.5,RR=17,EAR=28.5,cy=Y-RI
const L=[],n=(k,s)=>L.push(`[let ${k} ${s}]`),pts=p=>p.map(q=>q.map(f).join(' ')).join('  ')
const xy=(z,h,p)=>`[extrude 0 0 ${f(h)} [sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${pts(p)}]]]]]`
const xz=(y,h,p)=>`[extrude 0 ${f(h)} 0 [sketch 0 ${f(y)} 0 1 0 0 0 0 1 #[[polygon #[${pts(p)}]]]]]`
const yz=(x,h,p)=>`[extrude ${f(h)} 0 0 [sketch ${f(x)} 0 0 0 1 0 0 0 1 #[[polygon #[${pts(p)}]]]]]`
const at=(x,y,z,s)=>`[translate ${f(x)} ${f(y)} ${f(z)} ${s}]`,yc=(x,y,z,r,h)=>at(x,y,z,`[rotate -90 0 0 [cylinder ${r} ${h}]]`),yk=(x,y,z,a,b,h)=>at(x,y,z,`[rotate -90 0 0 [cone ${a} ${b} ${h}]]`)
const arc=(r,a,b)=>{const m=Math.ceil(Math.abs(b-a)/3);return Array.from({length:m+1},(_,i)=>{const t=(a+(b-a)*i/m)*R;return[r*Math.sin(t),AX+r*Math.cos(t)]})}
const pt=(r,a)=>arc(r,a,a+1)[0],soft=Array.from({length:13},(_,i)=>{const t=i/12,a=79+20*t,r=EAR-(EAR-RW)*t*t*(3-2*t);return[r*Math.sin(a*R),AX+r*Math.cos(a*R)]}) // outline runs from the wide top into the ring without a kink
// floor: round pad on the disc, then 3.5 thick, inside the neck's outline. 2.5 radius up into both uprights
n('pad',`[translate 0 0 ${DISC} [cylinder 15.5 1.2]]`)
{const p=[],q=23.9,X=16.5,a0=Math.asin(X/q)/R;for(const[a,b]of[[-a0,a0],[180-a0,180+a0]])for(let k=0;k<=24;k++){const t=(a+(b-a)*k/24)*R;p.push([q*Math.sin(t),q*Math.cos(t)])}n('floor',xy(B,TOP-B,p.reverse()))}
// upright with its corner to the floor: one section, as long as the part, cut to its outline
const tail=[];for(let k=12;k>=0;k--){const a=k/12*90*R;tail.push([cy+RI*Math.sin(a),48.606+RI-RI*Math.cos(a)])}tail.push([12,48.606],[12,44])
// left upright is 3.0 thick round the lower screws, 4.5 between them and up past the motor's middle, 3.5 above. The stops stand on it
const sec=g=>[[Y+T,44],...(g>0?[[Y+T,ZM],[Y+TM,ZM+TM-T],[Y+TM,ZS],[Y+TR,ZS+2*(TR-TM)],[Y+TR,ZR],[Y+TL,ZR],[Y+TL,102]]:[[Y+T,102]]),[Y,102],...tail]
for(const g of[1,-1])n(g>0?'sl':'sr',yz(-32,64,g>0?sec(1):sec(-1).map(([y,z])=>[-y,z]).reverse()))
const half=[[16.6,54],[14.4,52],[11,50],[8.6,48.55],[6.5,47.1],[5,45.4]],foot=[...half,...half.slice().reverse().map(([x,z])=>[-x,z])],J=45
n('left',xz(8,20,[pt(20.4,59),pt(22,51.5),...arc(EAR,44.5,76),...soft,...arc(RW,102,180-J),...foot,...arc(RW,180+J,258),...soft.map(([x,z])=>[-x,z]).reverse(),...arc(EAR,284,315.5),pt(22,308.5),pt(20.4,301),...arc(RR,360-FACE-5,FACE+5)]))
const e=Math.acos((84-AX)/RO)/R;n('right',xz(-28,20,[...arc(RO,e,180-J),...foot,...arc(RO,180+J,360-e)]))
// nod stops, one piece with the left upright
for(const g of[1,-1]){const p=out.map(stop(g)).map(([x,z])=>[x,AX+z]);n(g>0?'stopf':'stopb',xz(Y+.3,YB-Y-.3,g>0?p:p.reverse()))}
const c=[]
// below the stops the left ring's outer edge goes in by small steps, so the neck's wall keeps its room
for(const[q,y,w,up]of[[25.6,Y+T+.02,15,-4],[24.6,Y+2.5,14,-4],[23.4,Y+TM+.02,12,-4],[22.2,Y+TL+.02,9,-4],[20.7,Y+4,9,-4],[20.7,Y+TR+.03,14,4.4]])for(const g of[1,-1]){ // over the last w degrees each step runs out of the edge at a shallow angle, no shelf for the stress to gather at
 const a0=90-Math.asin(up/q)/R,run=Array.from({length:17},(_,i)=>{const t=1-i/16,a=a0-w*t,r=q+(30.5-q)*t**1.6;return[r*Math.sin(a*R),AX+r*Math.cos(a*R)]})
 const p=[...run,...arc(q,a0,150).slice(1),...arc(34,150,a0-w)].map(([x,z])=>[g*x,z]);c.push(xz(y,5,g>0?p:p.reverse()))}
for(let i=0;i<6;i++){const x=12*Math.cos(i*60*R),y=12*Math.sin(i*60*R);c.push(at(x,y,DISC-1,'[cylinder 2.2 6]'),at(x,y,47,'[cone 2.2 4.6 2.4]'))}  // M4 x 8 flat heads, tops at 49.4: 3.2 into the disc's 3.5
for(const a of[30,150,270])c.push(at(9.5*Math.cos(a*R),9.5*Math.sin(a*R),DISC-1,'[cylinder 2.03 6]'))
for(const a of[45,90,-45,-90]){const x=20.75*Math.sin(a*R),z=AX-20.75*Math.cos(a*R);const h=Math.abs(a)===90?TR:TM;c.push(yc(x,Y-1,z,1.6,TR+2),yk(x,Y+h-1.5,z,1.6,3.2,1.6));if(h===TR){const g=Math.sign(x),q=[[14,AX-3.3],[20.75,AX-3.3],[20.75,AX+3.3],[14,AX+3.3]].map(([u,v])=>[g*u,v]);c.push(yc(x,Y+h+.02,z,3.3,8),xz(Y+h+.04,8,g>0?q:q.reverse()));const k=[[13,66],[24,66],[24,71.2],[20.6,71.2],[20.6,73],[13,73]].map(([u,v])=>[g*u,v]);c.push(xz(Y+TR+.06,8,g>0?k:k.reverse()))}} // at 90 the head sits at the bottom of a hole through the stop
for(const a of[75.5,-14.5,-104.5]){const x=19.25*Math.sin(a*R),z=AX-19.25*Math.cos(a*R);c.push(yc(x,-Y-T-1,z,1.7,T+2),yk(x,-Y-T-.1,z,3.2,1.7,1.5))}
c.push(yc(0,-Y-T-1,AX,2.2,T+2),yk(0,-Y-1.9,AX,2.2,4.2,2)) // M4 flat head from inside holds the turned pivot
// turn stop: a low M3 head (5.5 across, 2.0 high) on the turn motor's fixed front runs in this groove. Its ends are a 6 cutter's own radius, so they fit round the head. Between them it is 0.6 wider toward the middle: 0.8 of air there
{const A=20.75,e=70-(3-2.75)/A/R,C=s=>[-A*Math.cos(e*R),s*A*Math.sin(e*R)],p=[],P=(r,a)=>[-r*Math.cos(a*R),r*Math.sin(a*R)]
 const i=e-3;for(let a=-i;a<=i+.01;a+=i/18)p.push(P(A-3.6,a));const end=s=>{const o=[],[x,y]=C(s);for(let k=1;k<=9;k++){const t=k*10*R,u=[Math.cos(e*R),-s*Math.sin(e*R)],v=[Math.sin(e*R),s*Math.cos(e*R)];o.push([x+3*(u[0]*Math.cos(t)+v[0]*Math.sin(t)),y+3*(u[1]*Math.cos(t)+v[1]*Math.sin(t))])}o.push([x+3*Math.sin(e*R)-8*Math.cos(e*R),y+s*(3*Math.cos(e*R)+8*Math.sin(e*R))]);return o}
 p.push(...end(1),[-32,33],[-32,-33],...end(-1).reverse());c.push(xy(B-1,3,p.reduce((s,a,i)=>{const b=p[(i+1)%p.length];return s+a[0]*b[1]-b[0]*a[1]},0)<0?p.slice().reverse():p))}
fs.writeFileSync(process.argv[2]??'tray.loon',`;; Neck, middle part. Milled from 7075-T651 plate. DRAWING, do not make, nothing tested. Written by tray.mjs.
${L.join('\n')}
[pipe [union [intersection right sr] [union [union stopf stopb] [union [intersection left sl] [union pad floor]]]]
${[...c.filter(q=>q.includes('[cone')),...c.filter(q=>!q.includes('[cone'))].map(q=>'  [difference '+q+']').join('\n')}]
`)
