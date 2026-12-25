// Writes ring.loon and ring.pretty/RING.kicad_mod: the head's contact ring. node ring.mjs [folder]
// Angles are the contact map's (shared/hand/README.md 1c), looking at the gold side. x right, y up from the middle; the board file has y down.
import fs from'fs';const out=process.argv[2]??import.meta.dirname,D=Math.PI/180,C=25,f=v=>+v.toFixed(4)
const xy=(r,a)=>[f(r*Math.cos(a*D)),f(-r*Math.sin(a*D))]                       // about the middle, y down
const arc=(r,a,b,step=2)=>{const n=Math.max(1,Math.ceil(Math.abs(b-a)/step));return Array.from({length:n+1},(_,i)=>xy(r,a+(b-a)*i/n))}
const sector=(r0,r1,a,b)=>[...arc(r1,a,b),...arc(r0,b,a)]
// nets by pad number
const N={1:'GND',2:'MOT_P',3:'PC_P',4:'USB_DN',5:'USB_DP'},IN=[17.55,19.5],OUT=[20.5,22.45]
// At 150, motors' plus and ground lie side by side: 1.6 between them instead of 1.0, the pins still stay on gold with 0.4 of side play
// gold faces, from the map: angle -2 to angle + arc. Ground at 90 and the computer's plus go over both rows, ground 90 inside reaches 15 further and closes first
const gold=[[1,[...arc(OUT[1],88,122),...arc(OUT[0],122,122),...arc(IN[1],122,137),...arc(IN[0],137,88)]],[1,sector(20.8,OUT[1],148,182)],[2,sector(IN[0],19.2,148,182)],[3,sector(IN[0],OUT[1],268,302)],[4,sector(...IN,328,360)],[5,sector(...OUT,328,360)]]
// wires, soldered from below in the plate's slot: 22 gauge on the 1.5 and 1.7 lands, 26 on the 1.3 ones. Both plus lands stay 0.85 off the slot's metal
const land=[[2,19,158.5,1.5],[1,18.7,166,1.7],[3,19,173.5,1.5],[1,21.35,158.5,1.7],[5,21,166,1.3],[4,21,173.5,1.3]]
const poly=p=>`(gr_poly (pts ${p.map(q=>`(xy ${q[0]} ${q[1]})`).join(' ')}) (width 0) (fill yes))`
const pad=(n,p)=>{const m=p[Math.floor(p.length/4)],q=p[p.length-1-Math.floor(p.length/4)],o=[f((m[0]+q[0])/2),f((m[1]+q[1])/2)];return`  (pad "${n}" smd custom (at ${o[0]} ${o[1]}) (size 0.5 0.5) (layers "F.Cu" "F.Mask") (options (clearance outline) (anchor circle)) (primitives ${poly(p.map(v=>[f(v[0]-o[0]),f(v[1]-o[1])]))}))`}
fs.writeFileSync(`${out}/ring.pretty/RING.kicad_mod`,`(footprint "RING"
  (version 20241229) (generator "ring.mjs") (layer "F.Cu")
  (descr "Head's contact ring: gold faces on top, wire lands underneath. 1 ground, 2 motors plus, 3 computer plus, 4 USB D-, 5 USB D+")
  (attr smd exclude_from_pos_files)
  (property "Reference" "REF**" (at 0 0 0) (layer "F.Fab") (effects (font (size 1 1) (thickness 0.15))))
  (property "Value" "RING" (at 0 2 0) (layer "F.Fab") (effects (font (size 1 1) (thickness 0.15))))
  (fp_circle (center 0 0) (end 17.2 0) (stroke (width 0.05) (type solid)) (fill no) (layer "Edge.Cuts"))
${gold.map(([n,p])=>pad(n,p)).join('\n')}
${land.map(([n,r,a,d])=>`  (pad "${n}" smd circle (at ${xy(r,a).join(' ')}) (size ${d} ${d}) (layers "B.Cu" "B.Mask"))`).join('\n')}
)
`)
const L=[`;; Head's contact ring: what the pins in the lower half of the chuk touch. DRAWING, do not order. Written by ring.mjs, change it there.`,
';; Plan: mini/head/neck/contacts.mjs. Ground 90 both + 150 outside, motors\' plus 150 inside, computer\'s plus 270 both, USB 330 (inside D-, outside D+), 210 empty.',
';; Two layers, 1 oz, 0.6 thick, glued into the plate\'s 0.8 deep pocket so the gold stays 0 to 0.2 under the rest face, never above.',
';; Vias only where no pin slides: between the rows (r 20) and 143 to 148, 322 to 326 degrees.',
`[EcadSymbol "J1" "Connector_Generic:Conn_01x05" "RING" "skul:RING" 0.0 0.0 0.0]`,...Object.entries(N).map(([k,n])=>`[EcadConn "${n}" "J1.${k}"]`),
`[EcadBoard 0.0 0.0 ${2*C}.0 ${2*C}.0 0.0 0.6 2.0]`,...[...arc(22.8,32.7,363.3,1.5),...arc(19.1,3.3,32.7,1.5)].map(p=>`[EcadOutlinePt ${(p[0]+C).toFixed(3)} ${(p[1]+C).toFixed(3)}]`),
'[EcadRules 0.25 0.30 0.55 0.3 0.30 0.25]',`[EcadPlace "J1" ${C}.0 ${C}.0 0.0]`]
const tr=(p,w,l,n)=>{for(let i=1;i<p.length;i++)L.push(`[EcadTrace ${(p[i-1][0]+C).toFixed(3)} ${(p[i-1][1]+C).toFixed(3)} ${(p[i][0]+C).toFixed(3)} ${(p[i][1]+C).toFixed(3)} ${w.toFixed(2)} "${l}" "${n}"]`)}
const via=(r,a,n)=>{const p=xy(r,a);L.push(`[EcadVia ${(p[0]+C).toFixed(3)} ${(p[1]+C).toFixed(3)} 0.55 0.3 "${n}"]`)}
const step=(a,b,s,g)=>{for(let x=a;x<=b+1e-6;x+=s)g(x)}
L.push(';; motors\' plus: land -> 145, up, face at 150');tr(arc(18.5,145.5,158.5),1.9,'B.Cu',N[2]);tr(arc(18.35,145.5,149),1.6,'F.Cu',N[2]);for(const r of[17.95,18.5,19.05])for(const a of[144.5,147.3])via(r,a,N[2])
L.push(';; ground: both lands, both faces');for(const r of[21.35])tr(arc(r,143,158.5),2,'B.Cu',N[1]);tr(arc(21.65,143,149),1.6,'F.Cu',N[1]);for(const r of[20.95,21.5,22.05])for(const a of[143,146])via(r,a,N[1])
tr(arc(21.35,90,143),2,'B.Cu',N[1]);tr(arc(19.6,90,134),2,'B.Cu',N[1]);tr(arc(18.5,90,134),1.9,'B.Cu',N[1]);tr([xy(18.5,90),xy(21.35,90)],2,'B.Cu',N[1]);step(90,120,3,a=>via(20,a,N[1]));tr([xy(21.35,158.5),xy(20,162.25),xy(18.7,166)],1.1,'B.Cu',N[1])
L.push(';; computer\'s plus: land -> 270, over the 210 gap underneath');tr(arc(18.45,173.5,268),1.8,'B.Cu',N[3]);tr([...arc(18.45,268,270),xy(19,272)],1.8,'B.Cu',N[3]);tr(arc(19.4,270,300),1.8,'B.Cu',N[3]);step(270,300,3,a=>via(20,a,N[3]))
L.push(';; USB, side by side near the outer edge');tr([xy(21,166),xy(22.2,170),...arc(22.3,171,321),xy(21.5,325)],.25,'B.Cu',N[5]);via(21.5,325,N[5]);tr([xy(21.5,325),xy(21.5,329)],.25,'F.Cu',N[5])
tr([xy(21,173.5),...arc(21.7,178,312),xy(18.5,322),xy(18.5,325)],.25,'B.Cu',N[4]);via(18.5,325,N[4]);tr([xy(18.5,325),xy(18.5,329)],.25,'F.Cu',N[4])
fs.writeFileSync(`${out}/ring.loon`,L.join('\n')+'\n');console.log(L.length,'lines')
