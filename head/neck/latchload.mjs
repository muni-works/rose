// Can the chuk's latch pin carry the motor's torque? By hand, nothing measured. node latchload.mjs
// Tool turns 45 degrees in to lock and runs against the pockets' ends; back out only the latch pin stops it, r 21.5. Friction of the claw springs not counted.
// Pin d thick, stands out e into the tool's plate, g still in the arm half's hole. Load in the middle of e. Highest pressure at the hole's edge, straight-line pressure: F/(d g) (4 + 6 (e/2)/g); collapse: pressure even on both sides
const R=.0215,JOLT=2,M=1.5 // jolt 2: load put on suddenly, a guess
const collapse=(p,d,g,e)=>{let lo=0,hi=p*d*g;for(let i=0;i<60;i++){const F=(lo+hi)/2,b=(g-F/(p*d))/2,a=g-b;(b*(g-b/2)-a*a/2)*p*d>F*e/2?lo=F:hi=F}return lo}
const pins=[['3 thick, 3.5 long, 1.0 out',3,2.5,1],['same, only the wall over the button bore counts (1.6)',3,1.6,1],['5 thick, 3.6 long, 1.6 out',5,2.0,1.6],['PROPOSED 5 thick, 7 long, 2 out, arm half 3.5 taller',5,5,2]]
const al={'6061-T6':386,'7075-T6':600} // pressure where the hole's edge starts to give, MPa, handbook order of size
for(const[n,T]of[['RS00',14],['EL05',6],['RS05, neck, limits failed',5.5],['RS05, neck, limits hold',.35]]){const F=T/R;console.log(`${n}, ${T} Nm: ${F.toFixed(0)} N on the pin, ${(F*JOLT*M).toFixed(0)} with jolt and margin`)
 for(const[l,d,g,e]of pins){const A=Math.PI*d*d/4,q=F/(d*g)*(4+3*e/g),pl=F/(d*e);console.log(`  ${l}: shear ${(F/A).toFixed(0)} / ${(F*JOLT*M/A).toFixed(0)}, plate's hole ${pl.toFixed(0)} / ${(pl*JOLT*M).toFixed(0)}, arm half's hole ${q.toFixed(0)} / ${(q*JOLT*M).toFixed(0)} MPa | hole torn over at ${Object.entries(al).map(([k,p])=>k+' '+(collapse(p,d,g,e)*R).toFixed(1)+' Nm').join(', ')}`)}}
