// Writes print-arm-left.loon and print-arm-right.loon: the neck's two arms, printed in PA12, each in one piece with the posts for the computer. Head frame: x forward, y the robot's left, z up. Nod axis x -5, z 50.
import fs from 'fs'
const R=Math.PI/180,AX=-5,AZ=50,f=v=>+v.toFixed(5),D=process.argv[2]??'.'
// posts: places of the computer's four holes, same numbers as ../frame/frame.mjs
const B=[-19.3914,-2.6901,96.8556,3.0807,.545,-.1067],[sa,ca,sb,cb,sc,cc]=[B[3],B[4],B[5]].flatMap(a=>[Math.sin(a),Math.cos(a)])
const M=[[ca*cb,ca*sb*sc-sa*cc,ca*sb*cc+sa*sc],[sa*cb,sa*sb*sc+ca*cc,sa*sb*cc-ca*sc],[-sb,cb*sc,cb*cc]]
const P=(x,y,z=0)=>M.map((r,i)=>B[i]+r[0]*(x-46)+r[1]*(y-22.5)+r[2]*(z-12)),up=M.map(r=>r[2])
const sub=(a,b)=>a.map((v,i)=>v-b[i]),mul=(a,s)=>a.map(v=>v*s),add=(a,b)=>a.map((v,i)=>v+b[i]),len=a=>Math.hypot(...a),nor=a=>mul(a,1/len(a)),cr=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
const F=a=>a.map(v=>+v.toFixed(12)).join(' ')
const bar=(a,b,r,n=16,o0=0,o1=0)=>{const d=nor(sub(b,a)),ref=Math.abs(d[1])>.95?[1,0,0]:[0,1,0],u=nor(cr(ref,d)),v=cr(d,u),s=add(a,mul(d,-o0)),L=len(sub(b,a))+o0+o1,p=[];for(let i=0;i<n;i++){const t=(i+.5)*2*Math.PI/n,q=r/Math.cos(Math.PI/n);p.push(`${f(q*Math.cos(t))} ${f(q*Math.sin(t))}`)}
 return`[extrude ${F(mul(d,L))} [sketch ${F(s)}  ${F(u)}  ${F(v)} #[[polygon #[${p.join('  ')}]]]]]`}
const area=p=>p.reduce((s,a,i)=>{const b=p[(i+1)%p.length];return s+a[0]*b[1]-b[0]*a[1]},0)
// flat layer from |y| = a to b, outline in x and z. g +1 left, -1 right
let step=0
const lay=(g,a,b,p)=>{const e=.007*(++step%9);a+=e;b-=e*.7;if(area(p)>0)p=p.slice().reverse();return`[extrude 0 ${f(b-a)} 0 [sketch 0 ${f(g>0?a:-b)} 0 1 0 0 0 0 1 #[[polygon #[${p.map(q=>f(q[0])+' '+f(q[1])).join('  ')}]]]]]`}
const at=(x,y,z,s)=>`[translate ${f(x)} ${f(y)} ${f(z)} ${s}]`,yc=(g,x,a,b,z,r)=>at(x,g>0?a:-b,z,`[rotate -90 0 0 [cylinder ${r} ${f(b-a)}]]`),zc=(x,y,z,r,h)=>at(x,y,z,`[cylinder ${r} ${h}]`),box=(x0,x1,z0,z1)=>[[x0,z0],[x1,z0],[x1,z1],[x0,z1]]
const circ=(r,lo=-99,m=96)=>{const p=[];if(lo>-r){const e=Math.acos(-lo/r);for(let i=0;i<=m;i++){const t=-Math.PI/2+e+(2*Math.PI-2*e)*i/m;p.push([AX+r*Math.cos(t),AZ+r*Math.sin(t)])}}else for(let i=0;i<m;i++){const t=(i+.37)*2*Math.PI/m;p.push([AX+r*Math.cos(t),AZ+r*Math.sin(t)])}return p}
const LOW=-7.2,SC=[12.5,37] // shell screw from below, x and |y|
const front=g=>{const[x,y]=SC,Y=g*y,hx=[];for(let i=0;i<6;i++)hx.push(`${f(2.8/Math.cos(30*R)*Math.cos((i*60+30)*R))} ${f(2.8/Math.cos(30*R)*Math.sin((i*60+30)*R))}`)
 return[zc(x,Y,49,1.7,12),`[extrude 0 0 9 [sketch ${x} ${Y} 56.27 0.9998476952 0.0174524064 0 -0.0174524064 0.9998476952 0 #[[polygon #[${hx.join('  ')}]]]]]`, // nut goes in from above
  at(x-4.7,g>0?y-4.7:-y-4.7,55.4,`[cube 12 9.4 1]`)]} // washer 9 across slides in from the front, under the nut
const posts=(g,h0,v0,end0,h1,end1)=>{const s=[],c=[];const a=P(...h0),b=P(...h1),a1=P(h0[0],h0[1],-3.2),b1=P(h1[0],h1[1],-5.5)
 s.push(bar(a,add(a,mul(up,-5)),3.25,16),bar(a1,v0,3.2,16,0,2.2),bar(v0,end0,4,16,0,3),bar(b,add(b,mul(up,-7)),4,16),bar(b1,end1,3.8,16,0,4))
 c.push(bar(add(a,up),add(a,mul(up,-4.6)),1.25,16),bar(add(b,up),add(b,mul(up,-7.5)),1.25,16),bar(a,add(a,mul(up,8)),9,24),bar(b,add(b,mul(up,8)),9,24),`[translate 29.83 ${g>0?10:-50} 90 [cube 12 40 35]]`);return[s,c]}
const PIN=(g,z=51)=>`[extrude 31.13 0 0 [sketch -56.9 ${33.02*g} ${z} 0 1 0 0 0 1 #[[polygon #[${Array.from({length:24},(_,i)=>`${f(2.42*Math.cos((i+.5)*15*R))} ${f(2.42*Math.sin((i+.5)*15*R))}`).join('  ')}]]]]]`
const parts={}
{ // left: hub on the motor's disc, stop finger between the two blocks, body outside them
 const g=1,s=[],c=[],G=29.4,O=39.4,bars=[[-5,42.8],[-5,59.8],[-34,59.8],[-45.03,58],[-45.03,48],[-38,46]]
 s.push(lay(1,22.1,G+.5,circ(16.4,LOW)))
 {const p=[];for(let a=-36;a<=36;a+=4)p.push([AX+19.4*Math.sin(a*R),AZ+19.4*Math.cos(a*R)]);p.push([5,69],[5,79],[-15,79],[-15,69]);const q=p.slice(0,19),i0=q.findIndex(v=>v[0]>-15),i1=q.length-1-q.slice().reverse().findIndex(v=>v[0]<5) // root as wide as the blocks let it be, then the 20 wide finger
  s.push(lay(1,24.4,G+.5,[...q.slice(0,i0),[-15,Math.sqrt(19.4**2-100)+50],[-15,79],[5,79],[5,Math.sqrt(19.4**2-100)+50],...q.slice(i1+1),[-1,58],[-9,58]]))}
 s.push(lay(1,G,O,circ(17,LOW).map(([x,z])=>z<50.68?[Math.min(x,6.6),z]:[x,z])),lay(1,G,O,[[-19,60],[9,60],[9,74],[5,79],[-15,79],[-19,74]]),lay(1,G,O,bars),lay(1,G,40.6,box(4,16.5,50.7,59.2)))
 const[ps,pc]=posts(1,[0,0],[9,35.6,77.8],[-5,35.4,75.4],[86,0],[-41,34,54]);s.push(...ps)
 for(const a of[-15,45,105,165]){const x=AX+12*Math.cos(a*R),z=AZ+12*Math.sin(a*R);c.push(yc(1,x,21,27.1,z,3.03),yc(1,x,27,44,z,3.83))} // steel sleeve 6 across, 5 long, under each M4's head: it stands on the disc and carries the head
 for(const a of[15,135])c.push(yc(1,AX+9.5*Math.cos(a*R),21,25.5,AZ+9.5*Math.sin(a*R),2.03))
 c.push(...front(1),PIN(1),...pc);parts.left=[s,c]}
{ // right: hub on the turned pin, then 0.5 of gap, then the catch ring round the pin's thin end
 const s=[],c=[],arc=circ(14,LOW)
 s.push(lay(-1,24.6,31.4,arc),lay(-1,24.6,31.4,box(-11,1,55,72)))
 // catch ring: 11.5 below the pin, 12 toward the front screw, joined on at the top and at the back
 const ring=[];for(let a=-180;a<=0;a+=6)ring.push([AX+11.5*Math.cos(a*R),AZ+11.5*Math.sin(a*R)]);ring.push([6.5,56],[6.5,72],[-16.5,72])
 s.push(lay(-1,31.9,36.9,ring),lay(-1,24.6,36.9,box(-14,4,65.2,72)))
 s.push(lay(-1,28.7,36.9,[[-20.4,44],[-20.4,59],[-34,58.6],[-45.03,58],[-45.03,48],[-38,46]]),lay(-1,28,31.4,[[-22,45],[-22,58],[-10,60],[-10,45]]),lay(-1,31.9,36.9,[[-22,45],[-22,58.9],[-12,62],[-12,45]]))
 s.push(lay(-1,24.6,31.4,box(3,8,51,59.2)),lay(-1,28,40.6,box(6.6,16.5,50.7,59.2)),lay(-1,31.9,36.9,box(3,8,53,59.2)))
 const[ps,pc]=posts(-1,[0,58],[15.4,-37.8,86.8],[-5,-33.8,71],[86,58],[-41,-33.5,53]);s.push(...ps)
 c.push(yc(-1,AX,24,31.65,AZ,7.05),yc(-1,AX,31,38,AZ,4.4),...front(-1),PIN(-1),...pc);parts.right=[s,c]}
for(const n of['left','right']){const[s,c]=parts[n];fs.writeFileSync(`${D}/print-arm-${n}.loon`,`;; Neck's ${n} arm (the robot's own ${n}) with two posts for the computer. PA12, printed in one piece. DRAWING, do not make, nothing tested. Written by print-arms.mjs.
[pipe ${s[0]}
${s.slice(1).map(q=>'  [union '+q+']').join('\n')}
${c.map(q=>'  [difference '+q+']').join('\n')}]
`)}
fs.writeFileSync(D+'/pivot.loon',`;; Neck, the right arm's pin. Steel, turned. DRAWING, do not make. 12 across for the arm, 7.8 across at the end for the catch ring, M4 from the motor's side. Written by print-arms.mjs.
[difference [translate 0 0 -1 [cylinder 1.65 9]] [union [cylinder 6 7.55] [translate 0 0 7 [cylinder 3.9 6]]]]
`)
