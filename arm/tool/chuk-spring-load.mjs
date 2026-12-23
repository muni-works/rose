// Chuk spring: force and stress, by hand, nothing measured. A leaf arched up by H, resting on the claw's two end lands, pressed toward flat by the lug's flat back.
// The lug touches along a line across the whole leaf until the crown is flat (pressed 2/3 of H). From there the contact spreads and the stress at the crown stops rising: `cap`.
const E=193e3,LUG=2.55,CLAW=3.6,TOL={lug:.05,claw:.05,sheet:.03,arch:.05} // MPa, mm. Arch tolerance is an assumption like the others
const YIELD=1585,HOLD=13 // 17-7PH CH900 strip, least yield by the makers' sheets; lever of the three springs against tilt, mm
const run=(name,L,w,t,H)=>{const stack=TOL.lug+TOL.claw+TOL.sheet,c=CLAW-LUG-t,I=w*t**3/12,k=48*E*I/L**3
 console.log(`${name}: span ${L}, ${w} wide, ${t} thick, stands up ${H}`)
 for(const[n,s]of[['tightest',1],['nominal',0],['loosest',-1]]){const h=H+s*TOL.arch,d=Math.max(0,h-(c-s*stack)),P=k*d,cap=E*t/2*8*h/L**2,S=Math.min(P*L/4*6/(w*t*t),cap)
  console.log(`   ${n.padEnd(8)} pressed ${d.toFixed(2)}: ${P.toFixed(0).padStart(3)} N each, ${(3*P).toFixed(0).padStart(3)} N for three, holds ${(3*P*HOLD/1e3).toFixed(1)} Nm of tilt; ${S.toFixed(0).padStart(4)} MPa, reserve ${(YIELD/S).toFixed(2)}; pressed fully flat ${cap.toFixed(0)}`)}}
run('as assumed so far',14.9,3.2,.75,.6);run('CHOSEN, over the whole claw',17,3.2,.75,.55);run('same, higher',17,3.2,.75,.6);run('thinner sheet',17,3.2,.6,.7)
// Repeated locking: 0 to S and back, Goodman against tensile 1655 and 567 MPa at 10 million (maker's table); below that a straight line on log paper from 0.9 of tensile at 1,000
for(const[n,S]of[['tightest',1202],['nominal',751]]){const a=S/2,q=a/(1-a/1655);console.log(`${n}: ${S} MPa each lock counts like ±${q.toFixed(0)}: ${q<567?'no end in sight (under 567)':'about '+(Math.round(10**(3+4*Math.log(1490/q)/Math.log(1490/567))/1e4)*1e4).toLocaleString('en')+' locks'}`)}
