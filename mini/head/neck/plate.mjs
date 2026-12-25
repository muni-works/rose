// Writes plate.loon: the neck's chuk plate, made from the arm tool's measured one (same claws, latch hole, ramp, contact ring pocket).
// node plate.mjs ../../../shared/hand/gryp-chuk-plate.loon plate.loon
import fs from 'fs'
const src=fs.readFileSync(process.argv[2],'utf8').split('\n'),get=n=>{const l=src.filter(x=>x.startsWith(`[let ${n} `));if(l.length!==1)throw Error(n);return l[0]}
// Lugs 2.35 thick: the arm half has 3.6 between face and claw, less the 0.75 spring, 0.2 in front and 0.3 of room behind.
const REST=-6,SEAT=-12.6,R=19.25,A=[50,140,230,320]          // seat: 6.6 behind the rest face, so 0.6 over the arm half's claws
const f=v=>+v.toFixed(5),ring=(x,y,r,n)=>Array.from({length:n},(_,i)=>{const t=2*Math.PI*(i+.5)/n;return`${f(x+r*Math.cos(t))} ${f(y+r*Math.sin(t))}`}).join('  ')
const cyl=(x,y,r,z,h,n=48)=>`[extrude 0 0 ${f(h)} [sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${ring(x,y,r,n)}]]]]]`
const body=get('body').replace('[extrude 0 0 7 [sketch 0 0 -13 ',`[extrude 0 0 ${f(REST-SEAT)} [sketch 0 0 ${SEAT} `);if(!body.includes(`0 0 ${SEAT} `))throw Error('body')
const L=[`;; Neck's chuk plate, 7075. The rest face (on the arm half) is up at z ${REST}, the RS05's back sits on z ${SEAT}. DRAWING, do not make before the exported file has been measured.`,
';; Written by plate.mjs from the arm tool plate. Four M3 x 12 flat heads into the motor\'s back (r 19.25), covered by the contact ring. Wires go down the slot and out along the groove.',
body,...['spigot','pocket','latch','ramp'].map(get),...['lug0','lug1','lug2'].map(n=>{const l=get(n);if(!l.includes('-8.55'))throw Error(n);return l})]
const cut=['pocket','latch','ramp']
A.forEach((a,i)=>{const x=R*Math.cos(a*Math.PI/180),y=R*Math.sin(a*Math.PI/180)
 L.push(`[let shaft${i} ${cyl(x,y,1.7,SEAT-1,8)}]`,`[let bore${i} ${cyl(x,y,3.1,-6.9,1.9)}]`,`[let sink${i} [translate ${f(x)} ${f(y)} -8.55 [cone 1.7 3.35 1.66]]]`);cut.push(`shaft${i}`,`bore${i}`,`sink${i}`)})
// slot under the ring's six wire lands, r 17.4 to 22.6, 153 to 179 degrees, corners 1.5 for a 3 mm cutter. The groove leads out sideways, 10 wide, 2.4 deep
const D=Math.PI/180,arc=(cx,cy,r,a,b,n)=>Array.from({length:n+1},(_,i)=>{const t=(a+(b-a)*i/n)*D;return`${f(cx+r*Math.cos(t))} ${f(cy+r*Math.sin(t))}`})
const slot=(r0,r1,a,b,c)=>{const P=[],o=Math.asin(c/(r1-c))/D,i=Math.asin(c/(r0+c))/D,at=(r,t)=>[r*Math.cos(t*D),r*Math.sin(t*D)]
 P.push(...arc(...at(r1-c,a+o),c,a-90,a+o,8),...arc(0,0,r1,a+o,b-o,16).slice(1,-1),...arc(...at(r1-c,b-o),c,b-o,b+90,8),...arc(...at(r0+c,b-i),c,b+90,b-i+180,8),...arc(0,0,r0,b-i,a+i,16).slice(1,-1),...arc(...at(r0+c,a+i),c,a+i+180,a+270,8));return P.join('  ')}
L.push(`[let slot [extrude 0 0 ${f(-6.2-SEAT+1)} [sketch 0 0 ${SEAT-1} 1 0 0 0 1 0 #[[polygon #[${slot(17.4,22.6,153,179,1.5)}]]]]]]`,`[let groove [translate -26 1 ${SEAT-1} [cube 7 10 3.4]]]`);cut.push('slot','groove')
L.push('[pipe body',...cut.map(c=>`  [difference ${c}]`),'  [union spigot] [union lug0] [union lug1] [union lug2]]')
fs.writeFileSync(process.argv[3],L.join('\n')+'\n')
