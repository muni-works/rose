// Writes print-arm-left.loon and print-arm-right.loon: the neck's two arms, printed in PETG or ASA, lying on their side, each in one piece with the posts for the computer. Head frame: x forward, y the robot's left, z up. Nod axis x -5, z 50.
import fs from 'fs'
const R=Math.PI/180,AX=-5,AZ=50,f=v=>+v.toFixed(5),D=process.argv[2]??'.'
// posts: places of the computer's four holes, same numbers as ../frame/frame.mjs
const B=[-19.3914,-2.6901,96.8556,3.0807,.545,-.1067],[sa,ca,sb,cb,sc,cc]=[B[3],B[4],B[5]].flatMap(a=>[Math.sin(a),Math.cos(a)])
const M=[[ca*cb,ca*sb*sc-sa*cc,ca*sb*cc+sa*sc],[sa*cb,sa*sb*sc+ca*cc,sa*sb*cc-ca*sc],[-sb,cb*sc,cb*cc]]
const P=(x,y,z=0)=>M.map((r,i)=>B[i]+r[0]*(x-46)+r[1]*(y-22.5)+r[2]*(z-12)),up=M.map(r=>r[2])
const sub=(a,b)=>a.map((v,i)=>v-b[i]),mul=(a,s)=>a.map(v=>v*s),add=(a,b)=>a.map((v,i)=>v+b[i]),len=a=>Math.hypot(...a),nor=a=>mul(a,1/len(a)),cr=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
const F=a=>a.map(v=>+v.toFixed(12)).join(' ')
const bar=(a,b,r,n=16,o0=0,o1=0,tw=.5)=>{const d=nor(sub(b,a)),ref=Math.abs(d[1])>.95?[1,0,0]:[0,1,0],u=nor(cr(ref,d)),v=cr(d,u),s=add(a,mul(d,-o0)),L=len(sub(b,a))+o0+o1,p=[];for(let i=0;i<n;i++){const t=(i+tw)*2*Math.PI/n,q=r/Math.cos(Math.PI/n);p.push(`${f(q*Math.cos(t))} ${f(q*Math.sin(t))}`)}
 return`[extrude ${F(mul(d,L))} [sketch ${F(s)}  ${F(u)}  ${F(v)} #[[polygon #[${p.join('  ')}]]]]]`}
const area=p=>p.reduce((s,a,i)=>{const b=p[(i+1)%p.length];return s+a[0]*b[1]-b[0]*a[1]},0)
// flat layer from |y| = a to b, outline in x and z. g +1 left, -1 right
let step=0
const lay=(g,a,b,p)=>{const e=.007*(++step%9);a+=e;b-=e*.7;if(area(p)>0)p=p.slice().reverse();return`[extrude 0 ${f(b-a)} 0 [sketch 0 ${f(g>0?a:-b)} 0 1 0 0 0 0 1 #[[polygon #[${p.map(q=>f(q[0])+' '+f(q[1])).join('  ')}]]]]]`}
const at=(x,y,z,s)=>`[translate ${f(x)} ${f(y)} ${f(z)} ${s}]`,yc=(g,x,a,b,z,r)=>at(x,g>0?a:-b,z,`[rotate -90 0 0 [cylinder ${r} ${f(b-a)}]]`),zc=(x,y,z,r,h)=>at(x,y,z,`[cylinder ${r} ${h}]`),box=(x0,x1,z0,z1)=>[[x0,z0],[x1,z0],[x1,z1],[x0,z1]]
const circ=(r,lo=-99,m=96)=>{const p=[];if(lo>-r){const e=Math.acos(-lo/r);for(let i=0;i<=m;i++){const t=-Math.PI/2+e+(2*Math.PI-2*e)*i/m;p.push([AX+r*Math.cos(t),AZ+r*Math.sin(t)])}}else for(let i=0;i<m;i++){const t=(i+.37)*2*Math.PI/m;p.push([AX+r*Math.cos(t),AZ+r*Math.sin(t)])}return p}
const LOW=-7.2,SC=[12.5,36],SR=[-43,26.5] // shell screws from below, x and |y|: front half, rear half
const front=g=>{const[x,y]=SC,Y=g*y,hx=[];for(let i=0;i<6;i++)hx.push(`${f(2.8/Math.cos(30*R)*Math.cos((i*60+30)*R))} ${f(2.8/Math.cos(30*R)*Math.sin((i*60+30)*R))}`)
 return[zc(x,Y,49,1.7,12),`[extrude 0 0 9 [sketch ${x} ${Y} 56.27 0.9998476952 0.0174524064 0 -0.0174524064 0.9998476952 0 #[[polygon #[${hx.join('  ')}]]]]]`, // nut goes in from above
  at(x-4.7,g>0?y-4.7:-y-4.7,55.4,`[cube 12 9.4 1]`)]} // washer 9 across slides in from the front, under the nut
// rear half's screw: pad beside the arm's rear end, over the shell's post. Nut from above, washer 7 across from behind
const PAD=[47.5,57.2],rear=g=>{const[x,y]=SR,Y=g*y,hx=[0,1,2,3,4,5].map(i=>`${f(2.8/Math.cos(30*R)*Math.cos((i*60+1)*R))} ${f(2.8/Math.cos(30*R)*Math.sin((i*60+1)*R))}`)
 const pad=(a,b,x1)=>lay(g,a,b,[[-45.8,PAD[0]],[x1,PAD[0]],[x1,PAD[1]],[-47.7,PAD[1]],[-47.7,49.4]])
 // behind it runs the air duct's slope, inside it the neck
 return[[pad(23.3,g>0?32.4:31.4,-38.4),pad(21.7,23.4,-40.3)],
 [bar([x,Y,46],[x,Y,56],1.7,20),`[extrude 0 0 9 [sketch ${x} ${Y} 54.17 1 0 0 0 1 0 #[[polygon #[${hx.join('  ')}]]]]]`,at(x-12,Y-3.7,53.3,'[cube 15.7 7.4 1]'),at(-52,g>0?18:-32.3,40.013,'[cube 14.5 14.3 7.487]')]]}
// thread for the computer's M2.5 screws: brass insert level with the post's top (hole 4.0 x 3.7, below it room for the screw's tip)
const INS=[2,3.7],TIP=[1.4,4.7]
// rests: place on the shell's inside, direction to it, start on the post or bar, radius. Pad 5 across, drawn GAP short of the shell, shims fill that to 0.1 to 0.2
const LOWER=.15 // post tops stand this far under the board, the brass inserts stand over them by 0.1 to 0.2, so the board tilts on brass only
const GAP=.7,rest=([p,d0,a,r],tw)=>{const d=nor(d0),e=add(p,mul(d,-GAP-r));return[bar(a,e,r,12,0,1,tw),bar(e,add(p,mul(d,-GAP)),2.5,12,1.5,0,.5)]}
const on=(a,b,t)=>add(a,mul(sub(b,a),t))
// radii and side counts: about the same on both arms, the odd numbers are the ones whose export closes. Changed one? Check for open edges again
const ODD={'1':{"post":3.738,"neck":4.231,"strut":6.03,"foot":6.101,"front":3.427,"rear":3.296,"ni":20,"nt":12,"tw":[0.282,0.211,0.425,0.437,0.719]},'-1':{"post":3.773,"neck":4.133,"strut":6.038,"foot":6.114,"front":3.435,"rear":3.384,"ni":20,"nt":14,"tw":[0.642,0.832,0.914,0.101,0.321]}}
const posts=(g,h0,v0,end0,h1,end1,fr,re)=>{const Z=ODD[g];const s=[],c=[];const a=P(...h0),b=P(...h1),a1=P(h0[0],h0[1],-3.2),b1=P(h1[0],h1[1],-5.5)
 const at0=add(a,mul(up,-LOWER)),bt0=add(b,mul(up,-LOWER));s.push(bar(at0,add(a,mul(up,-5)),Z.post,16),bar(a1,on(a1,v0,g>0?.5:.36),Z.neck,12,0,0,Z.tw[0]),bar(on(a1,v0,g>0?.41:.26),v0,Z.strut,12,0,2.6,Z.tw[1]),bar(v0,end0,Z.foot,12,0,3,Z.tw[2]),bar(bt0,add(b,mul(up,-7)),4,16),bar(b1,end1,3.8,16,0,4),...rest([fr[0],fr[1],on(a1,v0,.15),Z.front],Z.tw[3]),...rest([...re,Z.rear],Z.tw[4]))
 c.push(...[a,b].flatMap(q=>[bar(add(q,up),add(q,mul(up,-INS[1])),INS[0],Z.ni),bar(q,add(q,mul(up,-TIP[1])),TIP[0],Z.nt)]),bar(at0,add(a,mul(up,8)),9,24),bar(bt0,add(b,mul(up,8)),9,24),`[translate 30.34 ${g>0?10:-39} 90 [cube 12 29 35]]`);return[s,c]}
const PIN=(g,z=51)=>`[extrude 31.13 0 0 [sketch -56.9 ${33.02*g} ${z} 0 1 0 0 0 1 #[[polygon #[${Array.from({length:24},(_,i)=>`${f(2.42*Math.cos((i+.5)*15*R))} ${f(2.42*Math.sin((i+.5)*15*R))}`).join('  ')}]]]]]`
const parts={}
{ // left: hub on the motor's disc, stop finger between the two blocks, body outside them
 const g=1,s=[],c=[],G=29.4,O=39.4
 s.push(lay(1,22.1,25,circ(16.4,LOW)))
 // hub and finger as one outline: root as wide as the blocks let it be, then the 20 wide finger
 {const e=Math.acos(-LOW/16.4)/R,p=[],w=Math.sqrt(19.4**2-100),pt=(r,a)=>[AX+r*Math.sin(a*R),AZ+r*Math.cos(a*R)];for(let a=180-e;a>36;a-=4)p.push(pt(16.4,a));for(let a=36;a>31.1;a-=2)p.push(pt(19.4,a));p.push([5,AZ+w],[5,79],[-15,79],[-15,AZ+w]);for(let a=-32;a>=-36;a-=2)p.push(pt(19.4,a));for(let a=-37;a>-180+e;a-=4)p.push(pt(16.4,a));p.push(pt(16.4,-180+e))
  s.push(lay(1,24.4,G+.5,p))
  // the same further in, 0.6 off the motor's fixed front: holds the plastic round the two upper screws together
  const q=[],h=Math.sqrt(19.2**2-9.8**2);for(let a=31;a>31;a-=1)q.push(pt(19.2,a));q.push([AX+9.8,AZ+h],[AX+9.8,78.7],[AX-9.8,78.7],[AX-9.8,AZ+h]);for(let a=-31;a>=-31;a-=1)q.push(pt(19.2,a));q.push(pt(12,-26),pt(12,26));s.push(lay(1,22.7,26,q))}
 // body outside the blocks, one outline: hub, block behind the finger, bar to the rear
 {const p=[[-20.3,42.8],[4.9,42.8],[6.1,44.1],[6.1,50.68]];for(let a=87.7;a>55.6;a-=4)p.push([AX+17*Math.sin(a*R),AZ+17*Math.cos(a*R)]);p.push([9,60],[9,74],[5,79],[-15,79],[-19,74],[-19,60],[-19.3,59.8],[-34,59.8],[-45.03,58],[-45.03,48],[-38,46],[-20.8,44.33])
  s.push(lay(1,G,O,p),lay(1,G+.05,40.6,box(4,16.5,50.72,59.2)))}
 const[ps,pc]=posts(1,[0,0],[9,36,77.4],[-5,34.3,72.2],[86,0],[-41,34,54],[[27.07,43.34,109.04],[.1,.99,.03]],[[-47.03,39.84,54.77],[-.42,.89,.15],[-42,34.73,52.73]]);
 for(const a of[-15,45,105,165]){const x=AX+12*Math.cos(a*R),z=AZ+12*Math.sin(a*R);c.push(yc(1,x,21,27.1,z,3.03),yc(1,x,27,44,z,3.83))} // steel sleeve 6 across, 5 long, under each M4's head: it stands on the disc and carries the head
 for(const a of[15,135])c.push(yc(1,AX+9.5*Math.cos(a*R),21,25.5,AZ+9.5*Math.sin(a*R),2.03))
 const[rs,rc]=rear(1);s.push(...rs);parts.left=[s,c,ps,[...pc,...front(1),...rc]]}
{ // right: hub on the turned pin, then 0.5 of gap, then the catch ring round the pin's thin end
 step=4
 const s=[],c=[]
 // hub, one outline: round the pin, a corner to the front block, a column up to the front post
 {const p=[],pt=a=>[AX+14*Math.cos(a*R),AZ+14*Math.sin(a*R)],e=Math.asin(LOW/14)/R;for(let a=e;a<25;a+=4)p.push(pt(a));p.push([7.9,56.2],[7.9,59.4],[5.4,59.4]);for(let a=46;a<63;a+=4)p.push(pt(a));p.push([1.2,71.8],[-11.2,71.8]);for(let a=117;a<180-e;a+=4)p.push(pt(a));p.push(pt(180-e))
  s.push(lay(-1,24.6,31.4,p))}
 s.push(lay(-1,28.1,31.4,[[-22.5,45.3],[-22.5,58.2],[-9,60.6],[-9,45.3]]))
 // catch ring, one outline: 11.5 below the pin, 12 toward the front screw, joined on at the top, at the back and to the front block
 {const p=[];for(let a=-140;a<=0;a+=6)p.push([AX+11.5*Math.cos(a*R),AZ+11.5*Math.sin(a*R)]);p.push([6.5,53],[8,53.2],[8,59.6],[6.5,59.8],[6.5,72.2],[-16.5,72.2],[-16.5,60.6],[-22.3,58.7],[-22.3,45.1],[-14.6,44.6])
  s.push(lay(-1,31.9,36.9,p))}
 s.push(lay(-1,25,39,box(-14,4,65.3,71.5))) // bridges the gap at the top and holds the post's end
 s.push(lay(-1,28.7,36.9,[[-20.4,44.1],[-20.4,58.9],[-34,58.6],[-45.03,58],[-45.03,50.6],[-42.4,48.3],[-38,46.6]]))
 s.push(lay(-1,28.4,40.6,box(6.6,16.5,50.7,59.2)))
 const[ps,pc]=posts(-1,[0,58],[16,-33,81],[-5,-33.8,72.4],[86,58],[-41,-32.8,53],[[29.53,-46.52,102.75],[.2,-.98,.05]],[[-46.68,-38.08,51.87],[-.17,-.8,-.57],[-42,-33.76,53.91]]);
 c.push(yc(-1,AX,24,31.65,AZ,7.05),yc(-1,AX,31,38,AZ,4.4),...front(-1));const[rs,rc]=rear(-1);s.push(...rs);parts.right=[s,c,ps,[...pc,...rc]]}
for(const n of['left','right']){const[s,c,ps,pc]=parts[n],pipe=(a,b)=>`[pipe ${a[0]}
${[...a.slice(1).map(q=>'  [union '+q+']'),...b.map(q=>'  [difference '+q+']')].join('\n')}]`;fs.writeFileSync(`${D}/print-arm-${n}.loon`,`;; Neck's ${n} arm (the robot's own ${n}) with two posts for the computer. PETG or ASA, 0.4 nozzle, printed in one piece, lying on its side. DRAWING, do not make, nothing tested. Written by print-arms.mjs.
;; Posts and body are built apart and joined once: joined one by one, the export bent the posts.
[let posts ${pipe(ps,[])}]
[let body ${pipe(s,c)}]
;; A hole that meets both body and post is cut after joining, or one would plug the other's.
${pipe(['[union posts body]'],[...pc,PIN(n=='left'?1:-1)])}
`)}
fs.writeFileSync(D+'/pivot.loon',`;; Neck, the right arm's pin. Steel, turned. DRAWING, do not make. 12 across for the arm, 7.8 across at the end for the catch ring, M4 from the motor's side. Written by print-arms.mjs.
[difference [translate 0 0 -1 [cylinder 1.65 9]] [union [cylinder 6 7.55] [translate 0 0 7 [cylinder 3.9 6]]]]
`)
