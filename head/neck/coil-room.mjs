import fs from 'fs'
// Flat cable coil round the turn motor, under its plug, inside the outside as agreed. By hand, nothing measured on a part.
// Band: four thick wires on top of each other, four thin ones beside them. Inner end tied to the motor, outer end to the shell.
const PI=Math.PI,deg=180/PI,big=1.143,small=.864
const Z=[0,2.5,5.5,11,16],B=[37.5,36.6,34.9,31.2,28.8],foot=z=>{let i=0;while(z>Z[i+1])i++;return B[i]+(z-Z[i])/(Z[i+1]-Z[i])*(B[i+1]-B[i])} // straight between the points, a little less than the real curve
const say=(a,b)=>console.log(a.padEnd(66)+b)
// 1. the turn motor's own four plug wires, 26 gauge: out of the plug, all bent to one side at radius 2, above each other, back along the plug's flank, down the motor's side right beside the band's fixed end, under the motor
const back=.6,WALL=1.2,tip=28.3,row=back+7.6,Rb=2,pw=small,bump=23+pw+.05
say('plug wires, bent sideways at radius 2: air to the shell, top one',(foot(row+1)-WALL-(tip+Rb+pw/2)).toFixed(2))
const top=.5+4*big;say('coil from 0.5 up to',top.toFixed(2)+', plug starts at '+(back+5).toFixed(2))
// 2. winding. angle wound when tight on r a, or loose against the wall r b, for a band of length L
const t0=big+small
const tight=(L,a,t)=>{const k=t/(4*PI);return(-a+Math.sqrt(a*a+4*k*L))/(2*k)},loose=(L,b,t)=>{const k=t/(4*PI);return(b-Math.sqrt(b*b-4*k*L))/(2*k)}
const RI=23.2,RO=foot(top)-WALL // tape on the motor 0.2
const run=(e,margin)=>{let best=[-9];for(let L=300;L<800;L+=2)for(const c of[0]){const a=tight(L,RI,t0),b=loose(L,RO,t0),mid=(a+b)/2
  const T=Math.min(tight(L-e.L,RI+e.in,t0+e.t),tight(L+e.L,RI+e.in,t0+e.t)),l=loose(L+e.L,RO-e.wall,t0+e.t),l2=loose(L-e.L,RO-e.wall,t0+e.t)
  const s=Math.min(T-mid,mid-Math.max(l,l2))*deg-margin-e.stop;if(s>best[0])best=[s,L,mid,a,b]}return best}
const N={L:0,wall:0,in:0,t:0,stop:0},Wc={L:1.5,wall:.3,in:.1,t:.1,stop:1}
for(const[n,e,m]of[['drawn, no margin',N,0],['worst case, no margin',Wc,0],['worst case, 4 degrees left',Wc,4]]){const[s,L,mid,a,b]=run(e,m);say(n,`stop at ±${s.toFixed(0)}, band ${L} long, ${(mid/2/PI).toFixed(1)} turns, radius ${(L/a).toFixed(1)} to ${(L/b).toFixed(1)}`)}
for(const k of Object.keys(Wc)){const s=run({...N,[k]:Wc[k]},4)[0];say(`   what ${k} ${Wc[k]} costs`,(run(N,4)[0]-s).toFixed(1)+' degrees')}
// 3. air between the coil's second turn and the plug wires. The turn climbs in a straight line onto the band's fixed end (one band thick); the wires stand in the wedge before it
const air=r=>{const c=r+t0,l=Math.sqrt(c*c-r*r);return[1,2,3,4].map(i=>Math.sqrt(r*r+(l-i*pw)**2)-bump)}
const[S,L,mid,at]=run(Wc,4),STOP=Math.floor(S),rAt=(th,len)=>len/th-t0*th/(4*PI) // inside radius of an even coil wound th
const show=(n,r)=>say(n,air(r).map(v=>v.toFixed(2)).join('  '))
show('air over plug wires 1 to 4, coil pulled tight',RI);show('   at the stop, worst case (4 degrees left)',rAt(at-4/deg,L));show('   at the stop, as drawn',rAt(mid+STOP/deg,L))
// 4. picture: from above, at both stops and in the middle. The coil's run is a sketch, an even spiral that starts at its fixed end
const o=[],K=7.2,F=25/deg // band starts at 25 degrees from the plug's middle
const tx=(x,y,t,z=17,b=400,c='#222')=>o.push(`<text x="${x}" y="${y}" font-size="${z}" font-weight="${b}" fill="${c}">${t}</text>`)
;[[STOP,'Tight stop, +'+STOP],[0,'Middle'],[-STOP,'Loose stop, -'+STOP]].forEach(([d,name],n)=>{const cx=300+n*590,cy=370,P=(r,a)=>[cx+r*K*Math.sin(a),cy+r*K*Math.cos(a)],pt=q=>q.map(v=>v.toFixed(1)).join(','),ci=(r,f,st,w=1.5)=>o.push(`<circle cx="${cx}" cy="${cy}" r="${r*K}" fill="${f}" stroke="${st}" stroke-width="${w}"/>`)
 tx(cx-250,60,name,22,700);ci(foot(top),'#f1f1ee','#222');ci(foot(top)-WALL,'#fff','#222');ci(23,'#d5d8dc','#555')
 const th=mid+d/deg,ri=rAt(th,L),r=a=>{const u=Math.min(1,a/2.2);return(ri+t0*a/(2*PI)-(ri-RI)*(1-u*u*(3-2*u)))+t0/2} // centre line
 const pts=[];for(let i=0;i<=600;i++){const a=th*i/600;let q=r(a);const near=2*PI-a;if(near>0&&near<.42)q=Math.max(q,(RI+t0+t0/2)/1*Math.cos(0)-(near/.42)**1*(RI+t0*1.5-r(2*PI-.42))) ;pts.push(P(q,F+a))}
 o.push(`<polyline points="${pts.map(pt).join(' ')}" fill="none" stroke="#e58a2b" stroke-width="${t0*K}" stroke-linejoin="round"/><polyline points="${pts.map(pt).join(' ')}" fill="none" stroke="#fff" stroke-width="1"/>`)
 const e=pts.at(-1),s0=pts[0];o.push(`<circle cx="${s0[0]}" cy="${s0[1]}" r="6" fill="#222"/><circle cx="${e[0]}" cy="${e[1]}" r="6" fill="#c62828"/>`)
 o.push(`<rect x="${cx-6.95*K}" y="${cy+22.5*K}" width="${13.9*K}" height="${(tip-22.5)*K}" fill="none" stroke="#1565c0" stroke-width="2.5" stroke-dasharray="7 4"/>`)
 for(let i=1;i<=4;i++){const q=P(23+pw/2,F-(i-.5)*pw/23.5);o.push(`<circle cx="${q[0]}" cy="${q[1]}" r="${pw/2*K}" fill="#1565c0"/>`)}
 tx(cx-60,cy-10,'turn motor');tx(cx-60,cy+12,'(stands still)',15)})
const lg=(x,c,t)=>{o.push(`<circle cx="${x}" cy="712" r="7" fill="${c}"/>`);tx(x+16,718,t,16)};lg(50,'#e58a2b','cable band, 8 wires');lg(290,'#222','fixed end, on the motor');lg(560,'#c62828','moving end, on the shell');lg(840,'#1565c0',"the motor's own plug (dashed, 0.5 above the band) and its 4 wires")
fs.writeFileSync('coil.svg',`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1780 750" font-family="sans-serif"><rect width="1780" height="750" fill="#fafafa"/>${o.join('\n')}</svg>\n`)
