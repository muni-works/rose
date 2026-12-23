// writes arm-rs00.loon and arm-el05.loon. Outlines from angles and radii, so numbers and drawing cannot drift apart. ORDER=1.. tries another order of cuts
import fs from 'fs'
const D=Math.PI/180,pt=(r,a)=>[r*Math.cos(a*D),r*Math.sin(a*D)].map(v=>v.toFixed(6)).join(' ')
// runs: [radius, from, to] going round once
const outline=(z,h,runs)=>{const L=[];runs.forEach(([r,a,b],i)=>{const n=runs[(i+1)%runs.length];const m=Math.ceil((b-a)/45);for(let k=0;k<m;k++)L.push(`[arc ${pt(r,a+(b-a)*k/m)} ${pt(r,a+(b-a)*(k+1)/m)} 0.0 0.0 true]`);if(n[0]!=r)L.push(`[line ${pt(r,b)} ${pt(n[0],b)}]`)});return `[extrude 0.0 0.0 ${h.toFixed(2)} [sketch 0.0 0.0 ${z.toFixed(2)}  1.0 0.0 0.0  0.0 1.0 0.0\n  #[${L.join('\n    ')}]]]`}
const R=28.4,B=24.6
const low=[[B,41,68],[R,68,161],[B,161,188],[R,188,401]]
const mid=[[B,0,4],[R,4,36],[B,36,68],[R,68,120],[B,120,124],[R,124,156],[B,156,188],[R,188,240],[B,240,244],[R,244,276],[B,276,280],[R,280,360]]
const top=[[B,0,68],[R,68,120],[B,120,188],[R,188,240],[B,240,280],[R,280,360]]
// wire ring with its way out at 180, as one outline: out along +-4.5
const e=4.5,ro=23.2,ri=16.8,ao=Math.asin(e/ro)/D
const ring=`[extrude 0.0 0.0 3.2 [sketch 0.0 0.0 -1.0  1.0 0.0 0.0  0.0 1.0 0.0
  #[[arc ${pt(ro,32)} ${pt(ro,180-ao)} 0.0 0.0 true]
    [line ${pt(ro,180-ao)} -33.0 4.5] [line -33.0 4.5 -33.0 -4.5] [line -33.0 -4.5 ${pt(ro,180+ao)}]
    [arc ${pt(ro,180+ao)} ${pt(ro,350)} 0.0 0.0 true] [line ${pt(ro,350)} ${pt(ri,350)}]
    [arc ${pt(ri,350)} ${pt(ri,191)} 0.0 0.0 false] [arc ${pt(ri,191)} ${pt(ri,32)} 0.0 0.0 false] [line ${pt(ri,32)} ${pt(ro,32)}]]]]`
const a1=Math.asin(6/31)/D,a2=Math.asin(3.5/31)/D
const seg=(r,a,b)=>{const o=[],m=Math.ceil((b-a)/45);for(let k=0;k<m;k++)o.push(`[arc ${pt(r,a+(b-a)*k/m)} ${pt(r,a+(b-a)*(k+1)/m)} 0.0 0.0 true]`);return o}
const bodyO=`[extrude 0.0 0.0 12.0 [sketch 0.0 0.0 0.0  1.0 0.0 0.0  0.0 1.0 0.0\n  #[${[...seg(31,20+a2,180-a1),`[line ${pt(31,180-a1)} ${pt(31,180+a1)}]`,...seg(31,180+a1,380-a2),`[line ${pt(31,380-a2)} ${pt(31,20+a2)}]`].join("\n    ")}]]]`
const O=+(process.env.ORDER||0)
for(const el of[0,1]){const[r,t,c,zc]=el?[12,2.25,3.6,3.1]:[13.5,1.7,3,3.4]
fs.writeFileSync(el?'arm-el05.loon':'arm-rs00.loon',`;; chuk, arm half for ${el?'EL05 (six M4 on 24, three 4 mm pins)':'RS00 (six M3 on 27)'}: one piece, milled aluminium. Written by gen.mjs, change it there.
;; DRAWING, do not make before the exported file has been measured. Motor side z 0, tool rests on z 6, claws end at z 12, outside 62.
;; Goes in only one way: only the gap from claw C to claw A (280 to 360) lets the wide lug in.
;; Not drawn: threads, springs, pins, sleeves, corner radii of the cutter.
;; Latch pin's hole (3.1 across, from z 1): drilled and reamed to the bottom, corner clean. The exported file leaves about 0.2 in that corner (x 19.3, y 8.4, z 1.0 to 1.2).
;; Latch pin: 3 across, lower end with a chamfer of at least 0.3, never below z 1.3. Spring under it at most 2.6 across.
;; The latch does not work yet with the old pin and button, see ../README.md. Do not make before that is settled.
;; round 62 with two small flats: 12 wide at 180 for the wires (0.6 deep), 7 wide at 20 for the button (0.2 deep)
[let body ${bodyO}]
[let six [fn [rr z0 q h] [circular-pattern 0 0 0 0 0 1 6 360 [translate rr 0 z0 [cylinder q h]]]]]
;; room for plate and lugs: under the claws to 9.6, 0.6 more air under each spring to 10.2, open gaps above
[let low ${outline(6,3.6,low)}]
[let mid ${outline(O==1?8:6,O==1?2.2:4.2,mid)}]
[let top ${outline(O==1?9:6,O==1?4:7,top)}]
[let wires ${ring}]
[let spigot [translate 0 0 4.5 [cylinder 8.02 2.5]]]
[let thru [six ${r.toFixed(1)} -1.0 ${t} 8.0]]
[let heads [six ${r.toFixed(1)} ${zc} ${c.toFixed(1)} 4.0]]
${el?'[let pins [circular-pattern 0 0 0 0 0 1 3 360 [rotate 0 0 30.0 [translate 12.0 0 -1.0 [cylinder 2.01 4.2]]]]]\n':''}[let contact [fn [q] [circular-pattern 0 0 0 0 0 1 5 300 [rotate 0 0 90.0 [translate q 0 1.0 [cylinder 1.0 6.0]]]]]]
[let latch [rotate 0 0 20.0 [translate 21.5 0 1.0 [cylinder 1.55 6.0]]]]
[let button [rotate 0 0 20.0 [translate 21.0 0 3.0 [rotate 0 90 0 [cylinder 2.05 11.5]]]]]
${O==5?`[let button2 [rotate 0 0 20.0 [translate 20.5 -2.05 0.95 [cube 12.0 4.1 4.1]]]]`:``}
[pipe body
  ${O==4||O==5?`[difference wires] [difference ${O==5?`button2`:`button`}]`:`[difference button]`}
  [difference spigot] [difference thru]${el?' [difference pins]':''}
  [difference latch] [difference [contact 18.5]] [difference [contact 21.5]] [difference heads]
  ${O==2?'[difference top] [difference mid] [difference low] [difference wires]':O==3?'[difference wires] [difference low] [difference mid] [difference top]':(O>=4?'':'[difference wires] ')+'[difference top] [difference mid] [difference low]'}]
`)}
