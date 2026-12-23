// chuk v3 under the head's loads, by hand, nothing measured. node claw.mjs. One claw of three takes the pull. Claw 40 degrees wide at r 26, load 2 to 4 from its root (r 28.4); wall outside it r 28.4 to R.
const w=40*Math.PI/180*26,arm=26*1.5,H=.19 // crown about 190 over the chuk
const row=(t,R,F=100)=>{const P=F*H/arm*1e3,W=40*Math.PI/180*(28.4+R)/2,wall=R-28.4,claw=6*P*3/(w*t*t),side=P/(W*wall)+6*P*(3+wall/2)/(W*wall*wall);return`claw ${t} thick, outside ${2*R}: pull ${P.toFixed(0)} N, claw ${claw.toFixed(0)} MPa, wall beside it ${side.toFixed(0)} MPa, reserve ${(276/Math.max(claw,side)).toFixed(1)}`}
console.log('one piece, aluminium 6061-T6 (gives way at about 276), 100 N at the crown');for(const[t,R]of[[1.4,30],[2.4,30],[2.4,31],[2.4,31.5],[2.4,32]])console.log(' ',row(t,R))
// split version: claw ring held by three M2.5 at 57.5, 177.5, 297.5; from a claw's middle to the next screw 37.5 degrees at r 29.2
for(const t of[1.4,2.4]){const P=100*H/arm*1e3,L=37.5*Math.PI/180*29.2;console.log(`split claw ring as drawn, ${t} thick, strip 1.6 wide: ${(6*P*L/2/(1.6*t*t)).toFixed(0)} MPa, so it breaks`)}
console.log(`clamp of 300 N opens at about ${(300*13/1e3).toFixed(1)} Nm, that is ${(3.9/H).toFixed(0)} N at the crown; head leaning alone 0.9 Nm`)
