// Weight and centre of everything that nods, and what that asks of the nod motor and the clamp. Volumes from the exported files, bought parts guessed. Nothing weighed.
// node weight.mjs DIR   (DIR: shell-front, shell-rear, frame-left, frame-right, battery-front, battery-rear, arm-left, arm-right .stl)
import fs from 'fs'
const vol=f=>{const b=fs.readFileSync(f),n=b.readUInt32LE(80);let V=0,c=[0,0,0];for(let i=0;i<n;i++){const p=[0,1,2].map(v=>[0,1,2].map(k=>b.readFloatLE(96+50*i+12*v+4*k))),[A,B,C]=p,d=(A[0]*(B[1]*C[2]-B[2]*C[1])-A[1]*(B[0]*C[2]-B[2]*C[0])+A[2]*(B[0]*C[1]-B[1]*C[0]))/6;V+=d;for(let k=0;k<3;k++)c[k]+=d*(A[k]+B[k]+C[k])/4}return[V/1000,c.map(v=>v/V)]}
const D=process.argv[2],P=1.01,PETG=1.27,AL=2.7
const L=[['shell-front',PETG],['shell-rear',PETG],['frame-left',P],['frame-right',P],['battery-front',PETG],['battery-rear',PETG],['arm-left',AL],['arm-right',AL]].map(([n,r])=>{const[v,c]=vol(`${D}/${n}.stl`);return[n,v*r,c]})
// guesses: grams low, middle, high, and the place (from the places in ../frame/README.md)
const G=[['computer with cooler',160,180,220,[-19,-3,100]],['two cameras',6,7,10,[36,0,95]],['speaker',20,30,45,[41,0,63]],['battery, front half',50,55,62,[3,1,134]],['battery, rear half',50,55,62,[-48,0,119]],['protection board and leads',10,18,30,[-24,14,108]],['amplifier, two microphones',5,8,12,[10,12,85]],['USB to CAN adapter',10,18,30,[33,0,84]],['cables, plugs',35,60,100,[-5,15,85]],['screws, silicone, bearing',10,15,20,[-5,0,65]]]
for(const l of L)console.log(l[0].padEnd(26),l[1].toFixed(1).padStart(6)+' g  at',l[2].map(v=>v.toFixed(0)).join(', '))
for(const[i,n]of[[1,'low'],[2,'middle'],[3,'high']]){const A=[...L.map(l=>[l[1],l[2]]),...G.map(g=>[g[i],g[4]])],m=A.reduce((s,a)=>s+a[0],0),c=[0,1,2].map(k=>A.reduce((s,a)=>s+a[0]*a[1][k],0)/m),r=[c[0]+5,c[2]-50],g=9.81e-6*m
 // level, and the worst lean of the robot (20 degrees) together with the nod at its stop (20)
 const hold=a=>g*(r[0]*Math.cos(a*Math.PI/180)+r[1]*Math.sin(a*Math.PI/180)),back=a=>g*(-r[0]*Math.cos(a*Math.PI/180)+r[1]*Math.sin(a*Math.PI/180)),nod=Math.max(...[0,20,40].flatMap(a=>[Math.abs(hold(a)),Math.abs(back(a))]))
 const S=Math.sin(20*Math.PI/180),neck=.5*9.81e-3*45*S,chuk=g*74*S+Math.max(hold(40),back(40))+neck,mov=.3*(g*(74+r[1])+.5*9.81e-3*45)
 console.log(`${n}: ${m.toFixed(0)} g nods, centre ${r[0].toFixed(0)} in front of and ${r[1].toFixed(0)} above the nod axis (sideways ${c[1].toFixed(0)}); nod motor holds at most ${nod.toFixed(2)} Nm, level ${Math.abs(hold(0)).toFixed(2)}; at the chuk ${chuk.toFixed(2)} Nm still, ${(chuk+mov).toFixed(2)} moving, clamp ${(2.05/(chuk+mov)).toFixed(1)} times`)}
