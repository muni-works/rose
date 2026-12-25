// The two spring hooks at the top of the seam, their blocks and the room for them, as lines for shell-front.loon and shell-rear.loon: node hooks.mjs [angles]
// Drawn as an outline in x and n: n outward from the inner face of the rear half's slot wall (CHEEK in joint.loon), at 58 and 122 degrees about (y 0, z 92)
import fs from'fs';const AN=(process.argv[2]||'58,122').split(',').map(Number),v=fs.readFileSync(import.meta.dirname+'/joint.loon','utf8').match(/CHEEK #\[([^\]]*)\]/)[1].trim().split(/\s+/).map(Number)
const at=a=>{const i=a/3,j=Math.floor(i),t=i-j,k=(j+1)%120;return[v[2*j]*(1-t)+v[2*k]*t,v[2*j+1]*(1-t)+v[2*k+1]*t]},f=x=>(Math.abs(x)<5e-7?0:x).toFixed(5)
// slope of the holding face 40 degrees, pressed in by PRE when closed, face at x XF, arm thicker toward its root, nose up to n TOP
const TH=Math.tan(40*Math.PI/180),PRE=.4,XF=3,TOP=1.0,nose=n=>XF+PRE*TH-n*TH,x=nose(TOP)
const arm=[[22,-.6],[nose(-.6),-.6],[x,TOP],[x-.8,TOP],[x-3.8,-.95],[x-3.8,-1.9],[2.5,-2.7],[9,-3.3],[13,-3.9],[15.5,-4.7],[17.4,-6],[22,-6]]
const block=[[10.9,0],[XF,0],[XF-2*TH,2],[XF-2*TH,12],[10.9,12]],room=[[1,-14],[16.35,-14],[16.35,0],[1,0]]
const F=AN.map(a=>{const p=at(a),d=6/Math.hypot(p[0],p[1]-92)*180/Math.PI,q=at(a-d),r=at(a+d),l=Math.hypot(r[0]-q[0],r[1]-q[1]),t=[(r[0]-q[0])/l,(r[1]-q[1])/l],n=[t[1],-t[0]],m=Math.max(...[-6,-3,0,3,6].map(w=>{const s=at(a+w/6*d);return(s[0]-p[0])*n[0]+(s[1]-p[1])*n[1]}));return{c:[p[0]+n[0]*m,p[1]+n[1]*m],t,n}})
const line=(pts,w)=>F.map(q=>`[extrude 0.0 ${f(2*w*q.t[0])} ${f(2*w*q.t[1])} [sketch 0.0 ${f(q.c[0]-q.t[0]*w)} ${f(q.c[1]-q.t[1]*w)} 1.0 0.0 0.0 0.0 ${f(q.n[0])} ${f(q.n[1])} #[[polygon #[${pts.map(p=>p.map(f).join(' ')).join(' ')}]]]]]`).join('\n  ')
console.log(`[let hooks #[${line(arm,6)}]]\n[let hook-blocks [map [fn [b] [intersection [skin-of GROOVE] b]] #[${line(block,6.5)}]]]\n[let hook-room #[${line(room,7.2)}]]`)
