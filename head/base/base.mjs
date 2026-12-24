// Desk base: writes base.loon (steel disc), base-cap.loon (printed cap over the latch), base-button.loon (the chuk's button, longer). node base.mjs
// Usage here: node base.mjs ../neck/chuk/latch-button.loon
// x points to the back, where USB-C and latch are. z 0 is the disc's top, -24 its underside. The chest's arm half stands in the pocket, turned by 20 so that its button points to the back.
import fs from 'fs'
const D=Math.PI/180,f=v=>+v.toFixed(5),R=95,H=24,SINK=14.5                     // 15.5 high arm half stands 1.0 out, so the neck's turning foot has 1.0 of air over the disc
const circ=(x,y,r,n)=>Array.from({length:n},(_,i)=>{const t=2*Math.PI*(i+.5)/n;return`${f(x+r*Math.cos(t))} ${f(y+r*Math.sin(t))}`}).join('  ')
const pol=(p,z,h)=>`[extrude 0 0 ${f(h)} [sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${p}]]]]]`,cyl=(x,y,r,z0,z1,n=48)=>pol(circ(x,y,r/Math.cos(Math.PI/n),n),z0,z1-z0)
const box=(x0,x1,y0,y1,z0,z1)=>`[translate ${f(x0)} ${f(y0)} ${f(z0)} [cube ${f(x1-x0)} ${f(y1-y0)} ${f(z1-z0)}]]`
const side=(p,y0,y1)=>`[extrude 0 ${f(y1-y0)} 0 [sketch 0 ${f(y0)} 0  0 0 1  1 0 0 #[[polygon #[${p.map(([x,z])=>`${f(z)} ${f(x)}`).join('  ')}]]]]]` // outline in x, z
const arc=(cx,cz,r,a,b,n)=>Array.from({length:n+1},(_,i)=>{const t=(a+(b-a)*i/n)*D;return[cx+r*Math.cos(t),cz+r*Math.sin(t)]})
// ---- disc, straight side, edges round: 5 above, 3 below
const N=180,ngon=(r,n)=>circ(0,0,r/Math.cos(Math.PI/n),n)
const cuts={
 pocket:pol(ngon(31.3,120),-SINK,SINK+1),
 // ring for the wires under the arm half, r 17 to 24, 3 deep
 ring:`[extrude 0 0 4 [sketch 0 0 -17.5 1 0 0 0 1 0 #[[polygon #[${ngon(24,120)}] #[#[${ngon(17,120).split('  ').reverse().join('  ')}]]]]]]`,
 latch:box(29,45.5,-8.1,8.1,-13.5,1),
 usb:box(57,97,-9.5,9.5,-19,-9),
 wires:`[extrude 76 0 0 [sketch 20 -3 -17.5  0 1 0  0 0 1 #[[polygon #[${circ(0,0,3.5/Math.cos(Math.PI/32),32)}]]]]]`,
 ...Object.fromEntries([0,1,2,3,4,5].map(i=>[`m4${i}`,cyl(12*Math.cos((20+60*i)*D),12*Math.sin((20+60*i)*D),1.65,-25,-SINK+1,24)])),
 capscrew:cyl(42,5.9,1.4,-25,-13,24),caphead:cyl(42,5.9,2.6,-25,-18.5,32),
 ...Object.fromEntries([120,240].flatMap((a,i)=>[[`drain${i}`,cyl(20.5*Math.cos(a*D),20.5*Math.sin(a*D),2.5,-25,-17,32)],[`way${i}`,`[rotate 0 0 ${a} ${box(18,93.2,-3,3,-25,-22)}]`]]))}
const rim=[...arc(R-3,-H+3,3,-90,0,6),...arc(R-5,-5,5,0,90,10)],disc=`[loft #[${rim.map(([r,z])=>`[sketch 0 0 ${f(z)} 1 0 0 0 1 0 #[[polygon #[${circ(0,0,r,N)}]]]]`).join(' ')}]]`
fs.writeFileSync('base.loon',[';; Desk base, steel, 190 across, 24 high. DRAWING, do not make before the exported file has been measured. Written by base.mjs.',';; Pocket for the chest\'s arm half, latch and USB-C at the back, two drains whose ways end outside the non-slip ring.',`[let disc ${disc}]`,...Object.entries(cuts).map(([k,v])=>`[let ${k} ${v}]`),'[pipe disc',...Object.keys(cuts).map((k,i,a)=>`  [difference ${k}]${i===a.length-1?']':''}`)].join('\n')+'\n')
// ---- cap: pressed down, its slope, 30 degrees off upright, pushes the button in, 2.5 down for 1.44 in. Held by one M2.5 from below, which also stops it flush
const Q=Math.tan(30*D),s=z=>33.5+(-7.268-z)*Q                                      // the button's end lies on x = s(z)
fs.writeFileSync('base-cap.loon',[';; Desk base, cap over the latch, printed PA12. DRAWING, do not print. Written by base.mjs. Seen from above only 7 x 15.6 beside the neck\'s foot. Slope 30 degrees off upright against the button\'s end.',
`[let cap ${side([[38.3,0],[45.2,0],[45.2,-10.2],[s(-10.2)+.1,-10.2],[s(-6.5)+.1,-6.5],[s(-6.5)+.1,-3],[38.3,-3]],-7.8,7.8)}]`,`[let screw ${cyl(42,5.9,1,-12,-4,24)}]`,'[pipe cap [difference screw]]'].join('\n')+'\n')
// ---- button: the chuk's, only longer, end cut 30 degrees off upright. x 0 is the blade's tip, at r 23 when locked
const src=fs.readFileSync(process.argv[2],'utf8').split('\n'),L=src.filter(l=>!l.startsWith(';;'));const i=L.findIndex(l=>l.startsWith('[let round '));if(i<0||!L[i].includes('[cylinder 2.0 7.7]'))throw Error('button')
L[i]='[let round [rotate 0 90 0 [cylinder 2.0 14.5]]]';const E=33.5-23                       // end's top edge from the tip
L.splice(i+1,0,`[let endcut ${side([[E,2],[E-Q,3],[20,3],[20,-3],[E+5*Q,-3]],-3,3)}]`);const q=L.join('\n').replace('[difference groove]]','[difference groove]\n  [difference endcut]]')
fs.writeFileSync('base-button.loon',';; Desk base\'s release button, 17-4PH: the chuk\'s button (latch-button.loon), longer, end cut 30 degrees off upright for the cap. DRAWING, do not make. Written by base.mjs.\n'+q)
