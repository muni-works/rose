// Chuk spring: force and stress, by hand, nothing measured. A leaf arched up by H, resting on the claw's two end lands, pressed toward flat by the lug's flat back.
// The lug touches along a line across the whole leaf until the crown is flat (pressed 2/3 of H). From there the contact spreads and the stress at the crown stops rising: `cap`.
// Two heights. The leaf stays on the arm half while tools change, so it is picked from the arm half and the sheet alone; the lug keeps its whole tolerance.
const E=193e3,L=17,W=3.2,T=.75,LUG=2.55,CLAW=3.6 // MPa, mm
const TOL={claw:.05,sheet:.03,lug:.05,arch:.03,gauge:.02},LIMIT=1202,YIELD=1585,RIM=23 // arch and gauge are assumptions; leaves outside +-0.03 are sorted out; RIM: the tool tips over the rest face's rim, mm
const k=48*E*(W*T**3/12)/L**3,line=d=>k*d*L/4*6/(W*T*T),cap=h=>E*T/2*8*h/L**2
const mid=CLAW-LUG-T,span=TOL.claw+TOL.sheet,off=TOL.lug+TOL.gauge
const pick=(lowH,highH)=>{const from=highH+TOL.arch-LIMIT/line(1)+off // high leaf from this room on
 const r=[[lowH,mid-span,from],[highH,from,mid+span]].map(([H,a,b])=>({H,a,b,least:H-TOL.arch-(b+off),most:H+TOL.arch-(a-off)}))
 const F=Math.min(...r.map(q=>k*q.least));return{from,r,F,M:3*F*RIM/1e3}}
for(const[a,b]of[[.55,.65],[.57,.67],[.57,.63]]){const p=pick(a,b);console.log(`leaves ${a} and ${b}, high one from a room of ${p.from.toFixed(2)}`)
 for(const q of p.r)console.log(`   ${q.H}: room ${q.a.toFixed(2)} to ${q.b.toFixed(2)}, pressed ${q.least.toFixed(2)} to ${q.most.toFixed(2)}, ${(k*q.least).toFixed(0)} to ${(k*q.most).toFixed(0)} N, at most ${Math.min(line(q.most),cap(q.H+TOL.arch)).toFixed(0)} MPa`)
 console.log(`   least for three: ${(3*p.F).toFixed(0)} N, tips at ${p.M.toFixed(2)} Nm`)}
// Needed at the chuk. Moving = 0.3 g sideways on top, an assumption
const g=9.81,a=.3*g,grip=(m,l,own,ownM,ownL)=>[own+m*g*l,(ownM*ownL+m*l)*a]
const need=[['head, robot leaning 20, nod at its stop',.9,.94*a*.12+.5*a*.045],['gryp mini, 0.16 kg',...grip(.16,.104,.17,.444,.04)],['gryp, 0.39 kg (pro)',...grip(.39,.116,.27,.601,.046)],['gryp, 0.69 kg',...grip(.69,.116,.27,.601,.046)],['gryp, 2.39 kg (max, full)',...grip(2.39,.116,.27,.601,.046)]]
const M=pick(.57,.63).M;for(const[n,s,m]of need)console.log(`${n}: still ${s.toFixed(2)}, moving ${(s+m).toFixed(2)} Nm, held ${(M/(s+m)).toFixed(1)} times`)
// Repeated locking: 0 to S and back, Goodman against tensile 1655 and 567 MPa at 10 million (maker's table); below that a straight line on log paper from 0.9 of tensile at 1,000
for(const S of[1202,751]){const h=S/2,q=h/(1-h/1655);console.log(`${S} MPa each lock counts like ±${q.toFixed(0)}: ${q<567?'no end in sight (under 567)':'about '+(Math.round(10**(3+4*Math.log(1490/q)/Math.log(1490/567))/1e4)*1e4).toLocaleString('en')+' locks'}`)}
