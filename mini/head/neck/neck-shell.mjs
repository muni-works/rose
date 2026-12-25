// Writes neck-shell.loon: the printed cover of the neck. Frame: x forward, y left, z over the foot's edge, nod axis at z 74.
// Outside = the agreed neck, nothing changed. Everything else happens inside: inner = outside minus a wall of 1.2 to 2.7.
// usage: node neck-shell-room.mjs tray.stl print-arm-left.stl print-arm-right.stl > need.json, then node neck-shell.mjs outside.mjs need.json neck-shell-edge.json > neck-shell.loon
import fs from'fs';import{pathToFileURL}from'url';const{mk}=await import(pathToFileURL(process.argv[2]).href);const need=JSON.parse(fs.readFileSync(process.argv[3]))
const s=mk(41,41,2),R=Math.PI/180,N=120,f=v=>+v.toFixed(3),clamp=(v,a,b)=>Math.max(a,Math.min(b,v))
const nr=(z,t)=>{const r=s.R(z,t),e=.05,p=[r*Math.cos(t),r*Math.sin(t),z],g=[0,1,2].map(k=>{const a=[...p],b=[...p];a[k]+=e;b[k]-=e;return s.f(...a)-s.f(...b)}),l=Math.hypot(...g);return clamp((g[0]*Math.cos(t)+g[1]*Math.sin(t))/l,.5,1)}
const ring=(z,g)=>`#[${f(z)} #[${Array.from({length:N},(_,i)=>{const t=2*Math.PI*i/N,r=g(t,i*360/N);return`${f(r*Math.cos(t))} ${f(r*Math.sin(t))}`}).join(' ')}]]`
const out=z=>t=>s.R(clamp(z,0.001,200),t)
// inner: foot straight at 34 for the band, ledge to 31.3 over it, waist 23.8 (motor 23 + 0.8), above 44.8 as thick as tray and arms allow, 1.2 to 1.8
// thinnest value found round each spot, then averaged, so the wall changes gently and never takes more room than there is
const Wz=Array.from({length:36},(_,i)=>44+i),W0=Wz.map(z=>Array.from({length:120},(_,k)=>{const t=3*k*R,v=need[k+","+z];return v?clamp((s.R(z,t)-v)*nr(z,t),1.25,1.8):1.8})),nb=(M,i,k,d,g)=>{const o=[];for(let a=-d;a<=d;a++)for(let b=-d;b<=d;b++){const r=M[clamp(i+a,0,M.length-1)];o.push(r[(k+b+120)%120])}return g(o)}
const W1=W0.map((r,i)=>r.map((_,k)=>nb(W0,i,k,2,o=>Math.min(...o)))),W2=W1.map((r,i)=>r.map((_,k)=>nb(W1,i,k,2,o=>o.reduce((a,b)=>a+b)/o.length)))
const wallTop=(z,deg)=>{const i=clamp(z-44,0,35),a=Math.floor(i),b=Math.min(35,a+1),k=Math.round(deg/3)%120;return W2[a][k]*(1-i+a)+W2[b][k]*(i-a)}
const inn=z=>(t,deg)=>{const o=s.R(z,t),n=nr(z,t);return z<44.8?Math.max(23.8,o-(z<11.5?1.25:2.7)/n):Math.max(24.2,o-wallTop(z,deg)/n)}
const steps=(a,b,d)=>{const n=Math.round((b-a)/d);return Array.from({length:n+1},(_,i)=>a+(b-a)*i/n)}
const O=[...steps(0,12,1),...steps(13.5,30,1.5),...steps(33,43,2.5),...steps(44,77,1)]
const I=[...steps(6.8,11.4,.8),...steps(12.6,20,1.2),...steps(22,44,2.75),...steps(44.8,78,1)]
// where the shell ends: left and right each their own line over x, lowest spot the nodding arms allow
const E=JSON.parse(fs.readFileSync(process.argv[4])),edge=side=>{const X=steps(-42,42,1.5),raw=X.map(x=>{let m=74;for(const k in E){const t=+k*R,r=s.R(E[k],t),px=r*Math.cos(t),py=r*Math.sin(t);if(py*side>=-1&&Math.abs(px-x)<=1.8)m=Math.min(m,E[k])}return m}).map((_,i,A)=>Math.min(...A.slice(Math.max(0,i-1),i+2))).map((_,i,A)=>{const q=A.slice(Math.max(0,i-1),i+2);return q.reduce((a,b)=>a+b)/q.length});return[...X.map((x,i)=>[x,raw[i]]),[42,90],[-42,90]].reverse()}
const box=(a,b)=>`[translate ${a.map(f).join(' ')} [cube ${b.map((v,k)=>f(v-a[k])).join(' ')}]]`
// flat plate drawn in x, z and standing from y0 on, d long
const xz=(y0,d,P)=>`[extrude 0 ${f(d)} 0 [sketch 0 ${f(y0)} 0 1 0 0 0 0 1 #[[polygon #[${P.map(p=>p.map(f).join(' ')).join('  ')}]]]]]`
// four seats under the sloping lower edges of the tray's uprights, 0.15 below them; they carry a push from below and centre the shell
const G=.15,L=[[17.7,54.65],[18.738,55.262],[19.693,56.268],[20.594,57.323],[21.439,58.424],[22.225,59.567]],Q=[[17.6,57.02],[18.2,57.6],[19,58.5],[19.7,59.5],[20.4,60.5],[21.1,61.5]]
const seat=(P,m)=>{const T=P.map(([x,z])=>[m*x,z-G]),a=T[0],b=T.at(-1);const p=[...T,[m*36,b[1]],[m*36,a[1]-20],[a[0],a[1]-1.6]];return m>0?p:p.reverse()}
const lumps=[xz(22.6,14,seat(L,1)),xz(22.6,14,seat(L,-1)),xz(-36.6,14,seat(Q,1)),xz(-36.6,14,seat(Q,-1)),
 // front and back block beside the tray's floor, 0.4 lower than it so that the washer really pulls the seats on: M3 x 4, washer 9 across over the floor's edge, square nut 5.5 x 1.8 in the pocket
 box([16.8,-4.2,45.15],[36,4.2,48.2]),box([-36,-4.2,45.15],[-16.8,4.2,48.2])]
const holes=[1,-1].flatMap(m=>[`[translate ${m*19.3} 0 44 [cylinder 1.6 6]]`,box([m>0?16:-22.15,-2.85,44],[m>0?22.15:-16,2.85,47])])
// six open wire slots at the back, floor 1.2 under the outside of the waist; the ledge is open over them for the band's end
const slots=[[-40,1.26],[-26,1.26],[-12,1.26],[12,1.26],[26,1.85],[40,1.85]].map(([a,w])=>`[rotate 0 0 ${180+a} ${box([21,-w/2,8],[25.3,w/2,45.5])}]`)
const gapEnd=[...Array(13)].map((_,i)=>{const a=(180-50+100*i/12)*R;return[32.3*Math.cos(a),32.3*Math.sin(a)]})
console.log(`;; Neck, printed cover (PETG or ASA, 0.4 nozzle, one piece). DRAWING, do not make. Written by neck-shell.mjs. Outside as agreed.
[let sk [fn [r] [sketch 0 0 [nth r 0] 1 0 0 0 1 0 #[[polygon [nth r 1]]]]]]
[let outside [loft [map sk #[${O.map(z=>'\n '+ring(z,out(z))).join('')}]]]]
[let inside [loft [map sk #[${I.map(z=>'\n '+ring(z,inn(z))).join('')}]]]]
[let foot [union [translate 0 0 -1 [cylinder-n 34 5.6 120]] [translate 0 0 4.6 [cone 34 33.4 1]]]]
[let ledge [union [translate 0 0 5.5 [cylinder-n 31.3 1.4 120]] [translate 0 0 5.5 [cone 31.8 31.3 0.5]]]]
[let gap-end [extrude 0 0 1.8 [sketch 0 0 5.2 1 0 0 0 1 0 #[[polygon #[${[[-20,0],...gapEnd.reverse()].reverse().map(p=>p.map(f).join(' ')).join('  ')}]]]]]]
[let sum [fn [xs] [fold [nth xs 0] [fn [b c] [union b c]] xs]]]
[let cut [fn [xs body] [fold body [fn [b c] [difference c b]] xs]]]
[let room [cut #[${lumps.map(l=>'\n '+l).join('')}] inside]]
[let shell [cut #[room foot ledge gap-end${[...slots,...holes].map(l=>'\n '+l).join('')}
 ${xz(-.01,45,edge(1))}
 ${xz(-45,45,edge(-1))}] outside]]
[root shell "print"]`)
