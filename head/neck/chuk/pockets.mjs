// Pockets for the insulated pin holders in all three arm halves, and the holder itself. PINS.md.
// Holder and both arm halves again: node pockets.mjs pin-holder.loon arm-rs00-lathe.loon arm-el05-lathe.loon. The chest half: chest.mjs, after this one
import fs from 'fs'
// ---- pockets. Pins at r 18.5 and 21.5 as before. All heights over the back face, the rest face is at 9.5
const f=v=>+v.toFixed(5),D=Math.PI/180,A=18.5,B=21.5,LEDGE=2.9,SEAT=3.365                 // SEAT: what the pin's flange stands on. Tip 0.85 over the rest face, gold 0 to 0.2 behind it
const slot=(a,b,q,n=16)=>[...Array.from({length:n+1},(_,k)=>[b,-90+180*k/n]),...Array.from({length:n+1},(_,k)=>[a,90+180*k/n])].map(([c,t])=>`${f(c+q*Math.cos(t*D))} ${f(q*Math.sin(t*D))}`).join('  ')
const sk=(p,z)=>`[sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${p}]]]]`,ex=(p,z0,z1)=>`[extrude 0 0 ${f(z1-z0)} ${sk(p,z0)}]`,box=(x0,x1,y0,y1,z0,z1)=>`[translate ${f(x0)} ${f(y0)} ${f(z0)} [cube ${f(x1-x0)} ${f(y1-y0)} ${f(z1-z0)}]]`
const cuts={pocket:ex(slot(A,B,2.1),LEDGE,10.5),window:ex(slot(A,B,1.7),1,LEDGE+.5),drain:box(A-2.08,B+2.08,-.4,.4,1.05,LEDGE+.4), // two notches in the ledge let water down into the wire channel
 bevel:`[loft #[${sk(slot(A,B-1,2.07),9.07)} ${sk(slot(A,B-1,3.5),10.5)}]]`}               // metal set back 0.4 round the inner pin, it carries the motors' plus
// Takes the drawing of an arm half, throws out bare holes or older pockets, puts in pockets at the angles given. Angles as the file is seen from above, seen from the motor side it is 360 less that
export const pockets=(s,at)=>{
 s=s.replace(/^\[let (contact|wirehole|(pocket|window|drain|bevel)\d+) .*\n/gm,'').replace(/^  \[difference (\[(contact|wirehole) \S+\]|(pocket|window|drain|bevel)\d+)\]\n/gm,'')
 if(/contact|wirehole|pocket\d|window\d/.test(s.split('\n').filter(l=>!l.startsWith(';;')).join('\n')))throw Error('old holes left')
 const r=(a,b)=>{if(s.split(a).length!==2)throw Error('not found once: '+a);s=s.replace(a,()=>b)}
 r('  [difference w1]\n',at.flatMap(a=>Object.keys(cuts).map(c=>`  [difference ${c}${a}]\n`)).join('')+'  [difference w1]\n')
 r('[let latch ',at.flatMap(a=>Object.entries(cuts).map(([c,v])=>`[let ${c}${a} [rotate 0 0 ${a}.0 ${v}]]`)).join('\n')+'\n[let latch ')
 return s}
if(process.argv[1].endsWith('pockets.mjs')){
 if(process.argv.length<3)throw Error('needs the holder to write, then the arm halves to change')
 for(const a of process.argv.slice(3)){const n='Three pockets for pin holders, seen from the motor side at 90, 150 and 210: PINS.md, pockets.mjs.';let t=fs.readFileSync(a,'utf8');if(!t.includes(n))t=t.replace('\n',()=>'\n;; '+n+'\n');fs.writeFileSync(a,pockets(t,[270,210,150]))}
// ---- the holder, four the same. Dropped in from the claw side onto the ledge
const TOP=9.35,tool={}
for(const[n,c]of[['in',A],['out',B]]){const cyl=(q,z0,z1)=>ex(Array.from({length:32},(_,k)=>`${f(c+q/Math.cos(Math.PI/32)*Math.cos((k+.5)*11.25*D))} ${f(q/Math.cos(Math.PI/32)*Math.sin((k+.5)*11.25*D))}`).join('  '),z0,z1)
 tool['pin'+n]=cyl(1,SEAT,11);tool['wire'+n]=cyl(.75,0,SEAT+.4);tool['side'+n]=box(c-.73,c+.73,-3,3,.5,1.9);tool['wet'+n]=box(c-.93,c+.93,-.2,.2,SEAT-.3,SEAT+.3)}
const ribs=[[A+.7,1],[A+2.3,1],[A+.7,-1],[A+2.3,-1]].map(([x,y])=>`[extrude 0 0 5 ${sk([[x-.45*y,1.75*y],[x+.45*y,1.75*y],[x+.2*y,2.14*y],[x-.2*y,2.14*y]].map(p=>p.map(f).join(' ')).join('  '),3.6)}]`)
fs.writeFileSync(process.argv[2],[';; chuk, holder for two spring pins, printed, ordinary filament, 0.4 nozzle, claw side down on the bed. All the same. DRAWING, do not print. Written by pockets.mjs. Drops into its pocket from the claw side, four ribs press.',
`[let top ${ex(slot(A,B,1.95),LEDGE,TOP)}]`,`[let foot ${ex(slot(A,B,1.6),1.4,LEDGE+.3)}]`,...ribs.map((v,k)=>`[let rib${k} ${v}]`),...Object.entries(tool).map(([k,v])=>`[let ${k} ${v}]`),
`[pipe top [union foot] ${ribs.map((_,k)=>`[union rib${k}]`).join(' ')} ${Object.keys(tool).map(k=>`[difference ${k}]`).join(' ')}]`].join('\n')+'\n')
}
