// Where the slack of the wires between the two battery halves lies: 2.5 flat turns on top of the computer's USB block, left side.
// Head frame (x forward, y robot's left, z up). Writes battery-wire.svg and prints the length. A drawing, nothing tried with a real wire.
import fs from 'fs'
const THICK=4.6,BEND=5,LEAD=12 // whole bundle, bend in the middle of the bundle, flat lead of the rear half
const pts=[[-21,28,125],[-15,27.2,123],[1,27.2,123],[1,37.6,123],[-24.5,38.4,121.38],[-24.5,27.2,119.15],[1,27.2,118.55],[1,39.2,118.55],[-24.5,39.2,116.93],[-24.5,27.2,114.5],[1,27.2,114.1],[1,39.5,114.1],[-16,39.6,111.5],[-30.4,39.4,112.3],[-30.6,38.4,121.5]]
const sub=(a,b)=>a.map((v,k)=>v-b[k]),add=(a,b,s=1)=>a.map((v,k)=>v+b[k]*s),len=a=>Math.hypot(...a),unit=a=>a.map(v=>v/len(a)),dot=(a,b)=>a.reduce((s,v,k)=>s+v*b[k],0)
const line=[pts[0]]
for(let i=1;i+1<pts.length;i++){
  const u=unit(sub(pts[i-1],pts[i])),w=unit(sub(pts[i+1],pts[i])),h=Math.acos(dot(u,w))/2
  const room=j=>len(sub(pts[j],pts[i]))*(j===0||j===pts.length-1?1:.5)
  const t=Math.min(BEND/Math.tan(h),room(i-1),room(i+1)),r=t*Math.tan(h),c=add(pts[i],unit(add(u,w)),r/Math.sin(h)),a=sub(add(pts[i],u,t),c),e=sub(add(pts[i],w,t),c),th=Math.PI-2*h
  for(let j=0;j<=10;j++)line.push(add(c,add(a.map(v=>v*Math.sin((1-j/10)*th)/Math.sin(th)),e,Math.sin(j/10*th)/Math.sin(th))))
}
line.push(pts.at(-1))
const total=line.slice(1).reduce((s,p,i)=>s+len(sub(p,line[i])),0)
console.log(`turns ${total.toFixed(0)}, with the rear half's lead ${(total+LEAD).toFixed(0)} long`)

const S=9,X=x=>90+(x+42)*S,Yt=y=>70+(50-y)*S,Ys=z=>395+(130-z)*S,o=[]
const path=(Y,k)=>{const n=line.length,cut=[0,1/3,2/3,1].map(f=>Math.round(f*(n-1))),C=['#0d47a1','#1e88e5','#90caf9'];return[2,1,0].map(i=>`<polyline fill="none" stroke="${C[i]}" stroke-width="${THICK*S*.8}" stroke-linejoin="round" stroke-opacity=".85" points="${line.slice(cut[i],cut[i+1]+1).map(p=>`${X(p[0]).toFixed(1)},${Y(p[k]).toFixed(1)}`).join(' ')}"/>`).join('')}
const box=(x0,x1,a,b,Y,fill,t,tx,ty)=>o.push(`<rect x="${X(x0)}" y="${Y(b)}" width="${(x1-x0)*S}" height="${(b-a)*S}" fill="${fill}" stroke="#777"/><text x="${X(tx)}" y="${Y(ty)}">${t}</text>`)
const wall=(q,Y)=>o.push(`<polyline fill="none" stroke="#000" stroke-width="3" points="${q.map(p=>`${X(p[0])},${Y(p[1])}`).join(' ')}"/>`)
o.push(`<text x="90" y="36" font-size="19">Slack of the battery wires, ${(total+LEAD).toFixed(0)} long. Top: from above. Bottom: from the robot's left</text>`)
box(-40,26,22,38,Yt,'#e3efe5','USB block, under the wire',5,23)
box(-42,-6,16,24,Yt,'#eadcf3','protection board',-40,17.5)
o.push(path(Yt,1));wall([[-34,45.8],[-28,46.5],[-22,46.9],[-16,47],[-10,46.8],[-4,44.3],[2,43],[8,44.1],[14,45.8]],Yt)
o.push(`<text x="${X(8)}" y="${Yt(47)}">rear half's inside wall, at z 122</text>`)
o.push(`<text x="${X(8)}" y="${Yt(33)}">from the front half: dark, in the top turn</text><text x="${X(8)}" y="${Yt(30.8)}">to the rear half: pale, bottom turn</text>`)
o.push(`<polygon points="${[[-40,96],[-40,97],[-28,102],[0,109.5],[8,114.2],[13,118.2],[26,116.4],[26,96]].map(p=>`${X(p[0])},${Ys(p[1])}`).join(' ')}" fill="#e3efe5" stroke="#777"/><text x="${X(-12)}" y="${Ys(101)}">USB block of the computer, roughly</text>`)
o.push(path(Ys,2))
for(let x=-40;x<=30;x+=10)o.push(`<text x="${X(x)}" y="${Ys(94.5)}" text-anchor="middle" fill="#555">x ${x}</text>`)
for(const y of[20,30,40])o.push(`<text x="40" y="${Yt(y)+5}" fill="#555">y ${y}</text>`)
for(const z of[100,110,120])o.push(`<text x="36" y="${Ys(z)+5}" fill="#555">z ${z}</text>`)
fs.writeFileSync(new URL('battery-wire.svg',import.meta.url),`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 740" font-family="sans-serif" font-size="14"><rect width="900" height="740" fill="#fff"/>${o.join('\n')}</svg>\n`)
