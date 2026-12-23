// First mini head (block instead of the cell): weight and balance point of the part that nods. g and mm in the head frame, nod axis x -5, z 50. Nothing weighed. Shell from the drawn outside (608 cm2, 3 mm wall, ASA), cooler from its drawn size, the rest are the guesses of mass3.rs at their new places. Low and high: factor on each weight.
const P=[['shell',185,-6,95,.9,1.1],['frame, not redrawn',76,-12,92,.6,1.6],['gryp: arms, bars, bearing, springs',80,-2.5,56,.8,1.3],['head board with the 48 V input, SSD, Wi-Fi card',78,-38,95,.7,1.5],['module',35,-47.7,93,.8,1.3],['cooler, 70 x 48.5',60,-60,93,.6,1.2],['fan, holder',30,1,84,.8,1.4],['wires',35,-10,75,.6,1.5],['speaker',30,44,69,.7,1.5],['cameras, microphones',40,30,108,.5,1.6],['USB-C board',8,-58,49,.5,1.5],['screws, foam, mesh',35,-12,68,.6,1.5],['shock indicator',8,28,116,.6,1.5],['tray',120,-5,110,.8,1.3],['gas way',80,-45,130,.7,1.5],['block',40,-5,110,1,1.1]]
const sum=(w,F=P)=>{let m=0,x=0,z=0;F.forEach((p,i)=>{const g=w(p,i);m+=g;x+=g*p[2];z+=g*p[3]});return[m,x/m+5,z/m-50]}
const hold=([m,x,z],n)=>m*9.81e-6*(x*Math.cos(n*Math.PI/180)+z*Math.sin(n*Math.PI/180)) // + = pulls down in front
const show=(t,r)=>console.log(t.padEnd(34),`${r[0].toFixed(0)} g, ${(-r[1]).toFixed(1)} behind, ${r[2].toFixed(1)} above; pull at 20 down ${hold(r,20).toFixed(2)}, level ${hold(r,0).toFixed(2)}, 19 back ${hold(r,-19).toFixed(2)} Nm; balanced at ${(Math.atan2(-r[1],r[2])*180/Math.PI).toFixed(0)} down`)
const E=sum(p=>p[1]);show('expected',E);show('all light',sum(p=>p[1]*p[4]));show('all heavy',sum(p=>p[1]*p[5]))
show('everything behind heavy, front light',sum(p=>p[1]*(p[2]<-5-8?p[5]:p[4])));show('everything in front heavy',sum(p=>p[1]*(p[2]<-5-8?p[4]:p[5])))
show('without tray and gas way',sum((p)=>/tray|gas/.test(p[0])?0:p[1]))
// chance: each weight anywhere in its range
let S=[0,0,0],Q=[0,0,0],N=20000,s=7;const rnd=()=>(s=(s*48271)%2147483647)/2147483647;for(let i=0;i<N;i++){const r=sum(p=>p[1]*(p[4]+(p[5]-p[4])*rnd()));r.forEach((v,k)=>{S[k]+=v;Q[k]+=v*v})}
console.log('spread, one sigma:',S.map((v,k)=>Math.sqrt(Q[k]/N-(v/N)**2).toFixed(1)).join(' / '),'g, mm, mm; middle',S.map(v=>(v/N).toFixed(1)).join(' / '))
