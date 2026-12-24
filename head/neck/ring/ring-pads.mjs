// the ring's gold faces as thin plain blocks, read from ring.mjs's own list so drawing and check can't drift apart. node pads.mjs ring.mjs out.stl
import fs from'fs';const src=fs.readFileSync(process.argv[2],'utf8').split('\n'),line=k=>src.find(l=>l.startsWith(k))
const D=Math.PI/180,f=v=>+v.toFixed(4),gold=new Function('D','f',`${line('const xy')}\n${line('const arc')}\n${line('const sector')}\n${line('const N=')}\n${line('const gold=')}\nreturn gold`)(D,f)
const T=[],Z0=-6.1,Z1=-6
for(const[,P]of gold){const p=P.map(([x,y])=>[x,-y]).filter((q,i,a)=>{const n=a[(i+1)%a.length];return Math.hypot(q[0]-n[0],q[1]-n[1])>1e-3})
 let area=0;p.forEach((q,i)=>{const n=p[(i+1)%p.length];area+=q[0]*n[1]-n[0]*q[1]});const v=area>0?p:p.reverse()
 const cr=(a,b,c)=>(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);const idx=v.map((_,i)=>i);while(idx.length>2){let done=false;for(let i=0;i<idx.length;i++){const[a,b,c]=[idx[(i+idx.length-1)%idx.length],idx[i],idx[(i+1)%idx.length]];if(cr(v[a],v[b],v[c])<=1e-9)continue;if(idx.some(k=>k!==a&&k!==b&&k!==c&&cr(v[a],v[b],v[k])>=0&&cr(v[b],v[c],v[k])>=0&&cr(v[c],v[a],v[k])>=0))continue
  T.push([[...v[a],Z1],[...v[b],Z1],[...v[c],Z1]],[[...v[a],Z0],[...v[c],Z0],[...v[b],Z0]]);idx.splice(i,1);done=true;break}if(!done)throw Error('ear')}
 v.forEach((q,i)=>{const n=v[(i+1)%v.length];T.push([[...q,Z0],[...n,Z0],[...n,Z1]],[[...q,Z0],[...n,Z1],[...q,Z1]])})}
const b=Buffer.alloc(84+50*T.length);b.writeUInt32LE(T.length,80);T.forEach((t,i)=>t.flat().forEach((v,k)=>b.writeFloatLE(v,84+50*i+12+4*k)));fs.writeFileSync(process.argv[3],b);console.log(gold.length,'faces',T.length,'triangles')
