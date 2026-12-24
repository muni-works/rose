// tray.stl and pivot.stl in one file, all.stl, for tray_push.rs. node tray-all.mjs
import fs from 'fs'
const rd=f=>{const b=fs.readFileSync(f),o=[];for(let i=84;i<b.length;i+=50)o.push([0,1,2].map(q=>[0,1,2].map(k=>b.readFloatLE(i+12+12*q+4*k))));return o}
const vol=T=>T.reduce((s,[a,b,c])=>s+(a[0]*(b[1]*c[2]-b[2]*c[1])-a[1]*(b[0]*c[2]-b[2]*c[0])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6,0),fix=T=>vol(T)<0?T.map(t=>[t[0],t[2],t[1]]):T
const P=fix(rd('pivot.stl').map(t=>t.map(([x,y,z])=>[x,-24.06-z,74+y])))
const T=[...rd('tray.stl'),...P],b=Buffer.alloc(84+50*T.length);b.writeUInt32LE(T.length,80);T.forEach((t,i)=>t.flat().forEach((v,k)=>b.writeFloatLE(v,96+50*i+4*k)));fs.writeFileSync('all.stl',b)
