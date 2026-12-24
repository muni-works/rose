// writes head-frame-left.loon / head-frame-right.loon: what carries the kit board in the head. One piece per side, from the nod arm's top to two board holes, with the landing pads. Places from kitposts.rs (approved 23 December).
// Head frame: +x face, +y the robot's left, +z crown. Every bar is an octagon 8 across, pushed out along its own way; corners get a ball-like block (cube turned is avoided: a short octagon standing up)
import fs from'fs'
const B=[-19.3914,-2.6901,96.8556,3.0807,.545,-.1067],[sa,ca,sb,cb,sc,cc]=[B[3],B[4],B[5]].flatMap(a=>[Math.sin(a),Math.cos(a)])
const M=[[ca*cb,ca*sb*sc-sa*cc,ca*sb*cc+sa*sc],[sa*cb,sa*sb*sc+ca*cc,sa*sb*cc-ca*sc],[-sb,cb*sc,cb*cc]]
export const put=p=>M.map((r,i)=>B[i]+r[0]*(p[0]-46)+r[1]*(p[1]-22.5)+r[2]*(p[2]-12))
const up=M.map(r=>r[2]),sub=(a,b)=>a.map((v,i)=>v-b[i]),len=a=>Math.hypot(...a),mul=(a,s)=>a.map(v=>v*s),add=(a,b)=>a.map((v,i)=>v+b[i]),nor=a=>mul(a,1/len(a)),cr=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
const f=a=>a.map(v=>{const s=v.toFixed(13);return +s==0?'0.0':s}).join(' ')
// round bar r from a to b, longer by o at each end; n sided (0: true circle by two arcs)
export const bar=(a,b,r,n=+(process.env.NS||8),o0=0,o1=0,ref=[0,1,0])=>{const d=nor(sub(b,a));if(Math.abs(d[0]*ref[0]+d[1]*ref[1]+d[2]*ref[2])>.95)ref=[1,0,0];const u=nor(cr(ref,d)),v=cr(d,u),s=add(a,mul(d,-o0)),L=len(sub(b,a))+o0+o1
 const p=[];for(let i=0;i<n;i++){const t=(i+.5)*2*Math.PI/n,q=r/Math.cos(Math.PI/n);p.push([q*Math.cos(t),q*Math.sin(t)])}
 return `[extrude ${f(mul(d,L))} [sketch ${f(s)}  ${f(u)}  ${f(v)}\n    #[${p.map((c,i)=>{const e=p[(i+1)%n];return `[line ${c[0].toFixed(13)} ${c[1].toFixed(13)} ${e[0].toFixed(13)} ${e[1].toFixed(13)}]`}).join(' ')}]]]`}
const P=(x,y,z=0)=>put([x,y,z]),WALL=2.5,AIR=.8,FACE=36.5,ARMSCREWS=[[-5,68.7],[-30,55.2]]
// posts: corners of each bar with the thickness of every piece. Front ones leave right under the board towards the back, away from the cameras (they start at x 31)
const sides={left:{posts:[{h:[0,0],v:[P(0,0,-3.2),[9,35.6,77.8],[-5,38,77.4]],r:[3.2,4],cam:1},{h:[86,0],v:[P(86,0,-5.5),[-30,38,62]],r:[3.8]}],
  pads:[{from:[-42,26,63],c:[-52,37,60]},{from:[24,22,104],c:[28,41,113]}]},
 right:{posts:[{h:[0,58],v:[P(0,58,-3.2),[15.4,-37.8,86.8],[-5,-38,77.4]],r:[3.2,4],cam:1},{h:[86,58],v:[P(86,58,-5.5),[-30,-38,62]],r:[3.8]}],
  pads:[{from:[-45,-35,58],c:[-52,-35,53]},{from:[21,-39,96],c:[20,-43,97]}]}}
// distance to the outside and the way out, from the head's field (1 mm grid)
const b=fs.readFileSync(process.env.FIELD||'field.bin'),X0=JSON.parse(process.env.X0),NG=JSON.parse(process.env.NG),fa=p=>{const q=p.map((v,k)=>v-X0[k]),u=q.map(Math.floor),t=q.map((v,k)=>v-u[k]);let s=0;for(let c=0;c<8;c++){const o=[c&1,c>>1&1,c>>2];s+=o.reduce((w,e,k)=>w*(e?t[k]:1-t[k]),1)*b.readFloatLE(4*(((u[0]+o[0])*NG[1]+u[1]+o[1])*NG[2]+u[2]+o[2]))}return s}
const out=p=>nor([0,1,2].map(k=>{const a=[...p],c=[...p];a[k]+=1.5;c[k]-=1.5;return fa(c)-fa(a)}))
const OV=+(process.env.OV||1.2),PR=+(process.env.PR||3.4),only=(process.env.PADS||'0,1').split(',').map(Number)
for(const[side,{posts,pads}]of Object.entries(sides)){const parts=[],holes=[]
 posts.forEach((q,i)=>{const t=P(...q.h);parts.push(bar(t,add(t,mul(up,q.cam?-5:-7)),q.cam?3.25:4,12));q.v.slice(1).forEach((p,k)=>parts.push(bar(q.v[k],p,q.r[k]-.013*(3*i+k),undefined,0,k<2?OV:0)))
  holes.push(bar(add(t,up),add(t,mul(up,q.cam?-4.6:-7.5)),1.25,12));if(q.cam)holes.push(`[translate 30.34 ${side=='left'?10:-50} 90 [cube 12 40 35]]`)
  holes.push(bar(t,add(t,mul(up,8)),9,12))})
 pads.filter((_,i)=>only.includes(i)).forEach((p,i)=>{const n=out(p.c),d=fa(p.c),e=add(p.c,mul(n,d-WALL-AIR));console.log(side,'pad',p.c,'end',f(e.map(v=>+v.toFixed(2))).replace(/0{6,}/g,''),'arm',len(sub(p.c,p.from)).toFixed(1));parts.push(bar(p.from,p.c,3.7-.017*i,undefined,0,OV),bar(add(p.c,mul(n,-1.5)),e,PR-.017*i))})
 // feet: short upright bars, cut flat where they lie on the outside of the neck's aluminium arm (|y| 36.5), one M3 each from the side, and a tie between them. The arm's own screws can be reached past them. The arm holds the shell, not this part
 {const g=side=='left'?1:-1,Y=37.98*g,sc=(r,y0,y1,q)=>bar([q[0],g*y0,q[1]],[q[0],g*y1,q[1]],r,24)
  posts.forEach((q,i)=>{const t=q.v.at(-1);parts.push(bar([t[0],Y,t[2]],[ARMSCREWS[i][0],Y,ARMSCREWS[i][1]],3.74-.017*i,undefined,1.52,3.55))})
  parts.push(bar([-5.5,Y+0.09*g,70.7],[-30.5,Y+0.03*g,60.28],2.64,8))
  holes.push(`[translate -45 ${g>0?26.5:-FACE} 44 [cube 55 10 28.9]]`)
  for(const q of ARMSCREWS)holes.push(sc(1.7,FACE-1,FACE+9,q),sc(3.2,FACE+3,FACE+9,q))}
 fs.writeFileSync(`head-frame-${side}.loon`,`;; Holds the kit board in the head, ${side} side (the robot's own). written by frame.mjs, change it there.
;; DRAWING, do not make: strength not calculated, print layers and screws not tried.
;; Two posts under the board's holes with 2.5 pilot holes for M3, landing pads ${AIR} off a ${WALL} wall.
[pipe ${parts[0]}
${parts.slice(1).map(p=>'  [union '+p+']').join('\n')}
${holes.map(p=>'  [difference '+p+']').join('\n')}]
`)}
