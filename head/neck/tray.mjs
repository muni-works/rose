// Writes tray.loon: the neck's middle part folded from one 2.0 sheet. x forward, y the robot's left, z up from the foot's edge. Sits on the turn-stop plate (2.0) and shim (0.5) on the turn motor's disc at 44.6. The nod stop is two blocks on the left upright, both from stops.mjs.
import fs from 'fs';import{ear,FACE}from'./stops.mjs'
const R=Math.PI/180,f=v=>+v.toFixed(4),T=2,RI=2,TOP=49.1,B=TOP-T,AX=74,Y=22.1,W=10.4,RO=24.5,RR=17,EAR=29,cy=Y-RI
const L=[],n=(k,s)=>L.push(`[let ${k} ${s}]`),pts=p=>p.map(q=>q.map(f).join(' ')).join('  ')
const xy=(z,h,p)=>`[extrude 0 0 ${f(h)} [sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${pts(p)}]]]]]`
const xz=(y,h,p)=>`[extrude 0 ${f(h)} 0 [sketch 0 ${f(y)} 0 1 0 0 0 0 1 #[[polygon #[${pts(p)}]]]]]`
const yz=(x,h,p)=>`[extrude ${f(h)} 0 0 [sketch ${f(x)} 0 0 0 1 0 0 0 1 #[[polygon #[${pts(p)}]]]]]`
const at=(x,y,z,s)=>`[translate ${f(x)} ${f(y)} ${f(z)} ${s}]`,yc=(x,y,z,r,h)=>at(x,y,z,`[rotate -90 0 0 [cylinder ${r} ${h}]]`),yk=(x,y,z,a,b,h)=>at(x,y,z,`[rotate -90 0 0 [cone ${a} ${b} ${h}]]`)
const arc=(r,a,b)=>{const m=Math.ceil(Math.abs(b-a)/3);return Array.from({length:m+1},(_,i)=>{const t=(a+(b-a)*i/m)*R;return[r*Math.sin(t),AX+r*Math.cos(t)]})}
const pt=(r,a)=>arc(r,a,a+1)[0],EF=ear(1),EB=ear(-1) // each ear carries a block's second screw
// floor and the two folds are one cross-section, as wide as the fold; the floor's wider middle is added to it
const sec=[];for(let i=0;i<=12;i++){const a=i/12*90*R;sec.push([cy+(RI+T)*Math.sin(a),TOP+RI-(RI+T)*Math.cos(a)])}sec.push([Y+T,TOP+RI+1],[Y,TOP+RI+1]);for(let i=12;i>=0;i--){const a=i/12*90*R;sec.push([cy+RI*Math.sin(a),TOP+RI-RI*Math.cos(a)])}
n('strip',yz(-W,2*W,[...sec,...sec.map(([y,z])=>[-y,z]).reverse()]))
n('floor',xy(B,T,[[16.5,16],[W-.5,cy-.5],[-W+.5,cy-.5],[-16.5,16],[-16.5,-16],[-W+.5,-cy+.5],[W-.5,-cy+.5],[16.5,-16]]))
const half=[[16.4,54],[13.6,52],[W,TOP+RI+.4]],foot=[...half,...half.slice().reverse().map(([x,z])=>[-x,z])],J=Math.acos((AX-54)/RO)/R+4.5
n('left',xz(Y,T,[...arc(EAR,EF.a-7,EF.a+7),...arc(RO,EF.a+9,180-J),...foot,...arc(RO,180+J,360-EB.a-9),...arc(EAR,360-EB.a-7,360-EB.a+7),...arc(RR,360-FACE-2,FACE+2)]))
const e=Math.acos((84-AX)/RO)/R;n('right',xz(-Y-T,T,[...arc(RO,e,180-J),...foot,...arc(RO,180+J,360-e)]))
const c=[]
for(let i=0;i<6;i++){const x=12*Math.cos(i*60*R),y=12*Math.sin(i*60*R);c.push(at(x,y,B-1,'[cylinder 2.2 4]'),at(x,y,B+.1,'[cone 2.2 4.6 2.4]'))}  // M4 flat heads, 0.3 proud: 3.2 into the disc's 3.5
for(const a of[30,150,270])c.push(at(9.5*Math.cos(a*R),9.5*Math.sin(a*R),B-1,'[cylinder 2.03 4]'))
for(const a of[45,90,135,-45,-90,-135]){const x=20.75*Math.sin(a*R),z=AX-20.75*Math.cos(a*R);c.push(yc(x,Y-1,z,1.7,T+2),yk(x,Y+T-1.4,z,1.7,3.2,1.5))}
for(const a of[75.5,-14.5,-104.5]){const x=19.25*Math.sin(a*R),z=AX-19.25*Math.cos(a*R);c.push(yc(x,-Y-T-1,z,1.7,T+2),yk(x,-Y-T-.1,z,3.2,1.7,1.5))}
for(const e of[EF,EB])c.push(yc(e.x,Y-1,e.z,1.25,T+2)) // tapped M3 through the sheet, load is across it
c.push(yc(0,-Y-T-1,AX,2.2,T+2),yk(0,-Y-1.9,AX,2.2,4.2,2)) // M4 flat head from inside holds the turned pivot
fs.writeFileSync(process.argv[2]??'tray.loon',`;; Neck, middle part, folded. One sheet 2.0 thick, hot-rolled steel, yield 700 (inside fold radius 2.0; not a cold-rolled grade that needs 4). DRAWING, do not make, nothing tested. Written by tray.mjs.
${L.join('\n')}
[pipe [union right [union left [union floor strip]]]
${c.map(q=>'  [difference '+q+']').join('\n')}]
`)
