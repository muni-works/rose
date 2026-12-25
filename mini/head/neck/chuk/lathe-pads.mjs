// gold pads of the arm tool's ring as plain blocks, from the contact map (shared/hand/README.md 1c). places without a wire are left in too, their pads exist. usage: pads.mjs out.stl
import fs from'fs';const D=Math.PI/180,T=[];const q=(a,b,c,d)=>T.push([a,b,c],[a,c,d])
const pad=(m,r,arc)=>{const a0=m-2,a1=m+arc,n=Math.ceil((a1-a0)/1.5),p=(R,k,z)=>{const t=(a0+(a1-a0)*k/n)*D;return[R*Math.cos(t),R*Math.sin(t),z]},i=r-.9,o=r+.9;for(let k=0;k<n;k++){q(p(i,k,-6),p(o,k,-6),p(o,k+1,-6),p(i,k+1,-6));q(p(i,k,-6.1),p(i,k+1,-6.1),p(o,k+1,-6.1),p(o,k,-6.1))}}
for(const m of[90,150,210,270,330]){pad(m,18.5,m===90?47:30);pad(m,21.5,m===90?4:m===330?15:30)}
const b=Buffer.alloc(84+50*T.length);b.writeUInt32LE(T.length,80);T.forEach((t,i)=>t.flat().forEach((v,k)=>b.writeFloatLE(v,84+50*i+12+4*k)));fs.writeFileSync(process.argv[2],b)
