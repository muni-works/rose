// Writes arm-left.loon and arm-right.loon: the neck's two arms, aluminium. They carry the head's shell directly (front screw, back peg) and the board's printed posts.
// Head frame of reference: x forward, y the robot's left, z up. Nod axis x -5, z 50. Drawn with u = x + 5 and w = z - 50.
import fs from 'fs'
const f=v=>+v.toFixed(4),R=Math.PI/180,AX=-5,AZ=50
const at=(u,y,w,s)=>`[translate ${f(u+AX)} ${f(y)} ${f(w+AZ)} ${s}]`,cyl=(r,h)=>`[cylinder ${f(r)} ${f(h)}]`
const yc=(u,y,w,r,h)=>at(u,y,w,`[rotate -90 0 0 ${cyl(r,h)}]`),ycone=(u,y,w,a,b,h)=>at(u,y,w,`[rotate -90 0 0 [cone ${a} ${b} ${h}]]`),xc=(u,y,w,r,h)=>at(u,y,w,`[rotate 0 90 0 ${cyl(r,h)}]`),zc=(u,y,w,r,h)=>at(u,y,w,cyl(r,h))
const yp=(y,h,p)=>`[extrude 0 ${f(h)} 0 [sketch 0 ${f(y)} 0 1 0 0 0 0 1 #[[polygon #[${p.map(q=>f(q[0]+AX)+' '+f(q[1]+AZ)).join('  ')}]]]]]`
const arc=(r,a,b,s=4)=>{const n=Math.ceil(Math.abs(b-a)/s);return Array.from({length:n+1},(_,i)=>{const t=(a+(b-a)*i/n)*R;return[r*Math.sin(t),r*Math.cos(t)]})}
// g: +1 left, -1 right; a layer from |y| = a to b
const lay=(g,a,b,p)=>yp(g>0?a:-b,b-a,p),hole=(g,u,a,b,w,r)=>yc(u,g>0?a:-b,w,r,b-a)
const BORE=7.05,FACE=22.1,HUB=27.1,CUT=-7.2,ARM=4.8
// left: the rear bar runs round the access hole of the M4 at the back, 5 or more on every side. On the right there is no hole
// outside the neck: middle block, bar to the front screw, bar to the back peg. Corners cut at an angle where the bars meet the block
const outer=[[21.7,.7],[21.7,9.5],[17,9.5],[14,13.5],[14,16],[11,18],[6,18],[4.3,22.4],[-4.3,22.4],[-6,18],[-11,18],[-14,15],[-14,9.5],[-18,8.6],[-31,8.6],[-34,4.6],[-38.5,4.6],[-38.5,-2.2],[-18,-3.6],[-14,-4],[10,-4],[10.6,.7]]
const outerL=outer.slice(0,outer.findIndex(p=>p[0]==-11)+1).concat([[-14,16.5],[-20,14.5],[-31,9.6],[-35,4.6],[-40.5,4.6],[-40.5,-2.2],[-31,-3],[-19,-6],[-5,-6],[-2,-4.1],[10,-3.9],[10.6,.7]])
const make=g=>{const add=[],cut=[]
 if(g>0){const e=Math.acos(CUT/17)/R
  add.push(lay(1,FACE,HUB,[...arc(17,-e,e)]))
  add.push(lay(1,FACE+.6,HUB,[[-ARM,12],[-ARM,27.4],[ARM,27.4],[ARM,12]])) // the finger that meets the nod stops
  add.push(lay(1,HUB-.5,32.5,[[14,-4],[14,13],[8.6,20.6],[-8.9,20.6],[-14,13.4],[-14,-4]]))
  for(const a of[-15,45,105,165]){const u=12*Math.cos(a*R),w=12*Math.sin(a*R);cut.push(hole(1,u,FACE-1,HUB,w,2.2),ycone(u,HUB-2.4,w,2.2,4.7,2.5),hole(1,u,HUB-.01,40,w,3.83))} // turned by 15 degrees, so the front one passes below the shell screw's thread
  for(const a of[15,135])cut.push(hole(1,9.5*Math.cos(a*R),FACE-1,FACE+3.4,9.5*Math.sin(a*R),2.03))}
 else{add.push(lay(-1,25.4,32.5,[...arc(9.5,84,276,6),[-10.2,12.7],[-7.2,15.7],[7.2,15.7],[10.2,12.7]]))
  cut.push(hole(-1,0,24,33,0,BORE))}
 const o=lay(g,32,36.5,g>0?outerL:outer),posts=[zc(17.5,36.6*g,.73,4.2,8.77),xc(-51.9,33*g,1,2.4,15)]
 for(const[u,w]of[[0,18.7],[-25,5.2]])cut.push(hole(g,u,31.5,38,w,1.25)) // M3 threads for the printed posts' feet
 cut.push(zc(17.5,37*g,-1,1.25,8.2)) // M3 thread, from below
 return`[pipe ${o}\n${[...add,...posts].map(s=>'  [union '+s+']').join('\n')}\n${cut.map(s=>'  [difference '+s+']').join('\n')}]`}

for(const[g,n]of[[1,'left'],[-1,'right']])fs.writeFileSync((process.argv[2]??'')+`arm-${n}.loon`,`;; Neck's ${n} arm (the robot's own ${n}). Aluminium 6061-T6 or 6082-T6, milled. DRAWING, do not make, nothing tested. Written by arms.mjs.\n${make(g)}\n`)
