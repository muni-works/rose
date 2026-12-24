// The arm half on the chest, under the neck: the EL05 one without its raised pad and without the motor's three pin holes, and with pockets for insulated pin holders instead of bare pin holes.
// node chest.mjs arm-el05-lathe.loon arm-chest-lathe.loon pin-holder.loon
import fs from 'fs'
let s=fs.readFileSync(process.argv[2],'utf8');const r=(a,b)=>{if(s.split(a).length!==2)throw Error('not found once: '+a);s=s.replace(a,()=>b)}
const i=s.indexOf(';; raised pad:'),j=s.indexOf('[let spigotp ');if(i<0||j<i)throw Error('pad');s=s.slice(0,i)+s.slice(j)
r('  [union pad]\n','');r('  [difference pins]\n','');s=s.replace(/^\[let pins .*\n/m,'')
r(';; chuk, arm half for EL05, lathe version.',';; chuk, arm half for the chest (under the neck), lathe version. Written by chest.mjs from arm-el05-lathe.loon: no raised pad, no pin holes. Stands with its whole face on a flat plate, six M4 on a 24 circle. Four pockets for pin holders, seen from the motor side at 90, 150, 270 and 330. Nothing at 210.')
if(/\bpad\b(?!,)|pins/.test(s.split('\n').slice(1).join('\n')))throw Error('left over')
// ---- pockets. Pins at r 18.5 and 21.5 as before. All heights over the back face, the rest face is at 9.5
const f=v=>+v.toFixed(5),D=Math.PI/180,A=18.5,B=21.5,LEDGE=2.9,SEAT=3.365                 // SEAT: what the pin's flange stands on. Tip 0.85 over the rest face, gold 0 to 0.2 behind it
const slot=(a,b,q,n=16)=>[...Array.from({length:n+1},(_,k)=>[b,-90+180*k/n]),...Array.from({length:n+1},(_,k)=>[a,90+180*k/n])].map(([c,t])=>`${f(c+q*Math.cos(t*D))} ${f(q*Math.sin(t*D))}`).join('  ')
const sk=(p,z)=>`[sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${p}]]]]`,ex=(p,z0,z1)=>`[extrude 0 0 ${f(z1-z0)} ${sk(p,z0)}]`,box=(x0,x1,y0,y1,z0,z1)=>`[translate ${f(x0)} ${f(y0)} ${f(z0)} [cube ${f(x1-x0)} ${f(y1-y0)} ${f(z1-z0)}]]`
const at=[270,210,90,30]                                                                  // turned as the file is seen from above
const cuts={pocket:ex(slot(A,B,2),LEDGE,10.5),window:ex(slot(A,B,1.6),1,LEDGE+.5),drain:box(A-1.98,B+1.98,-.4,.4,1.05,LEDGE+.4), // two notches in the ledge let water down into the wire channel
 bevel:`[loft #[${sk(slot(A,B-1,1.97),9.07)} ${sk(slot(A,B-1,3.4),10.5)}]]`}               // metal set back 0.4 round the inner pin, it carries the motors' plus
s=s.replace(/^\[let (contact|wirehole) .*\n/gm,'')
for(const[k,q]of['wirehole 18.5','wirehole 21.5','contact 18.5','contact 21.5'].entries())r(`  [difference [${q}]]\n`,k?'':at.flatMap(a=>Object.keys(cuts).map(c=>`  [difference ${c}${a}]\n`)).join(''))
r('[let latch ',at.flatMap(a=>Object.entries(cuts).map(([c,v])=>`[let ${c}${a} [rotate 0 0 ${a}.0 ${v}]]`)).join('\n')+'\n[let latch ')
if(/contact|wirehole/.test(s.split('\n').filter(l=>!l.startsWith(';;')).join('\n')))throw Error('old holes left')
fs.writeFileSync(process.argv[3],s)
// ---- the holder, four the same. Dropped in from the claw side onto the ledge
const TOP=9.35,tool={}
for(const[n,c]of[['in',A],['out',B]]){const cyl=(q,z0,z1)=>ex(Array.from({length:32},(_,k)=>`${f(c+q/Math.cos(Math.PI/32)*Math.cos((k+.5)*11.25*D))} ${f(q/Math.cos(Math.PI/32)*Math.sin((k+.5)*11.25*D))}`).join('  '),z0,z1)
 tool['pin'+n]=cyl(1,SEAT,11);tool['wire'+n]=cyl(.65,0,SEAT+.4);tool['side'+n]=box(c-.62,c+.62,-3,3,.5,1.9);tool['wet'+n]=box(c-.93,c+.93,-.2,.2,SEAT-.3,SEAT+.3)}
const ribs=[[A+.7,1],[A+2.3,1],[A+.7,-1],[A+2.3,-1]].map(([x,y])=>`[extrude 0 0 5 ${sk([[x-.35*y,1.7*y],[x+.35*y,1.7*y],[x,2.03*y]].map(p=>p.map(f).join(' ')).join('  '),3.6)}]`)
fs.writeFileSync(process.argv[4],[';; chuk, holder for two spring pins, printed in a resin that is flame-rated at 0.8. Four the same. DRAWING, do not print. Written by chest.mjs. Drops into its pocket from the claw side, four ribs press.',
`[let top ${ex(slot(A,B,1.85),LEDGE,TOP)}]`,`[let foot ${ex(slot(A,B,1.45),1.4,LEDGE+.3)}]`,...ribs.map((v,k)=>`[let rib${k} ${v}]`),...Object.entries(tool).map(([k,v])=>`[let ${k} ${v}]`),
`[pipe top [union foot] ${ribs.map((_,k)=>`[union rib${k}]`).join(' ')} ${Object.keys(tool).map(k=>`[difference ${k}]`).join(' ')}]`].join('\n')+'\n')
