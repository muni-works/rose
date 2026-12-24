// How far out do the tray (0.3 air) and, at every nod, the arms (0.5 air) reach? Per 3 degrees and 1 mm of height, for neck-shell.mjs. usage: node neck-shell-room.mjs tray.stl arm-left.stl arm-right.stl > need.json
import fs from'fs';const h=Math.hypot,R=Math.PI/180,M={}
const pts=(F,d)=>{const b=fs.readFileSync(F),P=new Map;for(let i=0;i<b.readUInt32LE(80);i++){const[a,q,c]=[0,1,2].map(j=>[0,1,2].map(k=>b.readFloatLE(96+50*i+12*j+4*k)));const L=Math.max(h(...a.map((v,k)=>v-q[k])),h(...c.map((v,k)=>v-q[k])),h(...a.map((v,k)=>v-c[k]))),n=Math.max(1,Math.min(200,Math.ceil(L/d)));for(let u=0;u<=n;u++)for(let v=0;v<=n-u;v++){const p=[0,1,2].map(k=>(a[k]*(n-u-v)+q[k]*u+c[k]*v)/n);P.set(p.map(v=>v.toFixed(1)).join(),p)}}return[...P.values()]}
const add=(x,y,z,g)=>{const r=h(x,y);if(z<43||z>80||r<18)return;const t=(Math.atan2(y,x)/R+360)%360,e=g/r/R;for(let a=Math.round((t-e)/3);a<=Math.round((t+e)/3);a++)for(let k=Math.round(z-g);k<=Math.round(z+g);k++){const q=(a+120)%120+','+k,v=r+g;if(!(M[q]>v))M[q]=+v.toFixed(2)}}
for(const p of pts(process.argv[2],.6))add(...p,.3)
const A=[3,4].flatMap(i=>pts(process.argv[i],.8)).filter(p=>p[2]<66);for(let a=-19;a<=20;a++){const c=Math.cos(a*R),q=Math.sin(a*R);for(const p of A){const x=p[0]+5,z=p[2]-50;add(x*c+z*q,p[1],-x*q+z*c+74,.5)}}
// above the arms' lowest spot the shell ends anyway: there the wall stays 1.2
console.log(JSON.stringify(M))
