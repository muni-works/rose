// Desk base, inside: first layout. Boxes and circles in mm, by hand, nothing measured. x to the right, y to the front, z 0 is the disc's top, -22 the bottom.
// Checks steel left between the pockets (0.5 grid), weight, balance point and tipping. Writes base.svg (seen from above, as if the disc were glass).
import fs from'fs'
const R=+(process.env.R||95),H=+(process.env.H||24),ET=5,EB=3,rad=Math.PI/180,ro=7.85e-6,g=9.81,RIN=+(process.env.RIN||R-EB-4),RW=4,RING=RIN,UP=1,PIN=+(process.env.PIN||1),EXTRA=+(process.env.EXTRA||.555) // tips over the ring's INNER edge, because rubber gives way (audit). Ring 4 wide and 1 under the disc, three pins press up with PIN N each. EXTRA: kg in the middle not counted elsewhere (gryp, by volume: neck 0.72 with both motors, lock parts in the disc 0.085, so 0.555 beyond the 0.25 in the sum)
const PR=RIN-8,FA=(process.env.FA||'45,165,285').split(',').map(Number)
const rot=(x,y,a)=>[x*Math.cos(a*rad)-y*Math.sin(a*rad),x*Math.sin(a*rad)+y*Math.cos(a*rad)]
const disc=(n,cx,cy,r,z0,z1,c)=>({n,z0,z1,c,cx,cy,r,in:(x,y)=>Math.hypot(x-cx,y-cy)<=r})
// box given for the straight back (y negative), then turned by a about the middle (+ = towards the right as seen from above)
const box=(n,x0,x1,y0,y1,a,z0,z1,c)=>({n,z0,z1,c,b:[x0,x1,y0,y1,a],in:(x,y)=>{const[u,v]=rot(x,y,-a);return u>=x0&&u<=x1&&v>=y0&&v<=y1}})
const BA=+(process.env.BA||180),BY=+(process.env.BY||41) // board: turned to the left by 22, inner edge 41 from the middle
const P=[
 disc('lock, upper',0,0,36.2,-11.5,0,'lock'),disc('lock, lower',0,0,30.7,-22,-11.5,'lock'),
 box('latch',-8,8,-45.5,-25,0,-22,0,'latch'),box('latch cap',-8,8,-45.5,-38,0,-5.5,0,'latch'),box('switches C1, C2, leaf springs',-12,-1,-62.5,-42,0,-12,-3.5,'latch'),box('bolt and coil',1,24,-48,-38.5,0,-13,-4,'latch'), // gryp, flat_lock.loon
 box('board 80 x 30 x 12',-42,42,-BY-32,-BY,BA,-20,-6,'board'),
 box('contact board tongue',-11,11,-BY-1,-28,BA,-20,-17,'board'),
 box('drain, latch',-14,-10,-R,-44,0,-22,-20,'drain'),box('drain, lock, left',-2,2,-R,-34,-75,-22,-20,'drain'),box('drain, lock, right',-2,2,-R,-34,75,-22,-20,'drain'),
 box('USB-C',-10,10,-R-1,-R+20,0,-16,-6,'usb'),box('wires to USB-C',1,9,-R+21,-60,0,-20,-10,'usb'),
 ...FA.map((a,i)=>disc('foot switch '+(i+1),PR*Math.cos(a*rad),PR*Math.sin(a*rad),7,-H,-H+13,'foot'))]
const own={'lock':1,'latch':1,'board':2,'usb':2,'button':2,'foot':4,'drain':1}
const S=.5,edge=(x,y,z)=>{const t=-z<ET?R-ET+Math.sqrt(ET*ET-(ET+z)**2):R,b=z+H<EB?R-EB+Math.sqrt(EB*EB-(EB-z-H)**2):R;return Math.hypot(x,y)<=Math.min(t,b)} // flat side, edges round: 5 at the top, 3 below
// steel left between pockets that do not belong together
const cells=P.map(p=>{const o=[];for(let x=-R;x<=R;x+=S)for(let y=-R;y<=R;y+=S)if(p.in(x,y))o.push([x,y]);const s=new Set(o.map(q=>q.join()));return o.filter(([x,y])=>[[S,0],[-S,0],[0,S],[0,-S]].some(([a,b])=>!s.has([x+a,y+b].join())))})
let bad=0;for(let i=0;i<P.length;i++)for(let j=i+1;j<P.length;j++){const a=P[i],b=P[j];if(own[a.c]===1&&own[b.c]===1||own[a.c]===2&&own[b.c]===2&&!(a.c!==b.c&&/USB-C$|^button/.test(a.n)&&/USB-C$|^button/.test(b.n)))continue
 if(/tongue/.test(a.n+b.n)&&/lock/.test(a.n+b.n))continue
 let m=1e9;for(const p of cells[i])for(const q of cells[j]){const d=Math.hypot(p[0]-q[0],p[1]-q[1]);if(d<m)m=d}const ov=cells[i].some(([x,y])=>b.in(x,y))||cells[j].some(([x,y])=>a.in(x,y));const dz=Math.max(b.z0-a.z1,a.z0-b.z1)
 if(m<6||ov){console.log(`${a.n} / ${b.n}: ${ov?'over each other':m.toFixed(1)+' steel beside'}${dz>=0?', '+dz+' in height':''}`);if(ov&&dz<2||!ov&&m<2&&dz<2)bad++}}
console.log(bad?bad+' TOO TIGHT':'no pocket closer than 2')
let q=0;for(const[x,y]of cells[P.findIndex(p=>/^board/.test(p.n))])q=Math.max(q,Math.hypot(x,y));console.log('board pocket reaches out to',q.toFixed(1),'(standing ring starts at',RIN,')')
// weight
let V=0,cx=0,cy=0,cut={};for(let x=-R;x<=R;x+=1)for(let y=-R;y<=R;y+=1)for(let z=-H+.5;z<0;z+=1){if(!edge(x,y,z))continue;const p=P.find(p=>z>p.z0&&z<p.z1&&p.in(x,y));if(p){cut[p.c]=(cut[p.c]||0)+1;continue}V++;cx+=x;cy+=y}
const mb=V*ro,bx=cx/V,by=cy/V;console.log('taken out, cm3:',Object.entries(cut).map(([k,v])=>k+' '+(v/1000).toFixed(0)).join(', '),'| steel',mb.toFixed(2),'kg, balance point',bx.toFixed(1),by.toFixed(1),'| parts inside not counted')
// tipping: level push at the head's highest point in any direction, head turned up to 95 each way, tips over the standing ring
const TOP=[[-19,101.4],[-10,102.8],[0,103.8],[10,105.6],[20,106.3]]
for(const[n,m,b,u]of[['light',.703,-7.6,44.3],['expected',.942,-8.1,43.9],['heavy',1.268,-7.9,43.9],['back heavy',.881,-14.6,46.4],['front heavy',1.090,-2.4,42.1],['safety 1.5 kg',1.5,-8.1,43.9]]){let w=[1e9],s=((mb+.25+EXTRA+m)*g-3*PIN)*.5
 for(const[a,top]of TOP)for(let t=-95;t<=95;t+=5)for(let f=0;f<360;f+=5){const o=b*Math.cos(a*rad)+u*Math.sin(a*rad),dx=Math.cos(f*rad),dy=Math.sin(f*rad),[hx,hy]=rot(0,o,t),pins=PIN*FA.reduce((q,a)=>q+RING-PR*Math.cos((a-f)*rad),0),F=(g*(mb*(RING-bx*dx-by*dy)+(.25+EXTRA)*RING+m*(RING-hx*dx-hy*dy))-pins)/(74+H+UP+top);if(F<w[0])w=[F,a,t,f]}
 console.log(`${n.padEnd(12)} tips at ${w[0].toFixed(1)} N (nod ${w[1]}, turned ${w[2]}, pushed towards ${w[3]}), slides at ${s.toFixed(0)} with friction 0.5`)}
// how far the base lifts before a foot switch notices: 1 mm at the farthest foot, worst direction
let l=0;for(let f=0;f<360;f++){const d=Math.max(...FA.map(a=>RING+PR*-Math.cos((a-f)*rad)));l=Math.max(l,Math.atan(1/d)/rad)}console.log('foot switches notice 1 mm at',l.toFixed(2),'degrees of lean at the latest')
// picture
const col={lock:'#8fa3b8',latch:'#e8913a',board:'#5aa06c',usb:'#5b7fc4',button:'#b0559c',foot:'#6b6b6b',drain:'#35b5c9'};const k=4,O=440
let s=`<svg xmlns="http://www.w3.org/2000/svg" width="1240" height="900" font-family="sans-serif" font-size="17"><rect width="1240" height="900" fill="#fff"/><circle cx="${O}" cy="${O}" r="${R*k}" fill="#e6e6e3" stroke="#999"/><circle cx="${O}" cy="${O}" r="${(RIN+RW/2)*k}" fill="none" stroke="#333" stroke-width="${4*k}" opacity=".25"/>`
for(const p of P){const st=`fill="${col[p.c]}" fill-opacity=".75" stroke="#222"`;if(p.b){const[a,b,c,d,t]=p.b;s+=`<polygon ${st} points="${[[a,c],[b,c],[b,d],[a,d]].map(([x,y])=>rot(x,y,t)).map(([x,y])=>`${(O+x*k).toFixed(1)},${(O-y*k).toFixed(1)}`).join(' ')}"/>`}else s+=`<circle ${st} cx="${O+p.cx*k}" cy="${O-p.cy*k}" r="${p.r*k}"/>`}
s+=`<text x="${O}" y="24" text-anchor="middle">front</text><text x="${O}" y="878" text-anchor="middle">back</text>`;[['lock','lock (gryp)'],['latch','latch, bolt, coil (gryp)'],['board','board and contact board'],['usb','USB-C'],['foot','foot switches'],['drain','drains']].forEach(([c,t],i)=>s+=`<rect x="900" y="${60+i*34}" width="20" height="20" fill="${col[c]}"/><text x="930" y="${76+i*34}">${t}</text>`)
s+=`<rect x="900" y="264" width="20" height="20" fill="#333" opacity=".25"/><text x="930" y="280">rubber ring it stands on</text><text x="900" y="330">Seen from above, as if</text><text x="900" y="352">the disc were glass.</text><text x="900" y="386">First layout, on paper.</text></svg>`;fs.writeFileSync(process.env.OUT||'base.svg',s)
