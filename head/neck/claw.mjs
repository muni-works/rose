// chuk v3's claws under the head's loads, by hand: tool plate pried off, one claw of three takes it. Claw 1.4 thick, 40 degrees wide at r 26, sticks in about 4.
const w=40*Math.PI/180*26,t=1.4,L=4,arm=26*1.5
for(const[n,M]of[['head held still, leaning, 0.94 kg at 100 mm',.94*9.81*.1],['pushed with 50 N at the crown, 180 mm up',9],['pushed or lifted with 100 N at the crown',18],['hard fall, gryp\'s figure',65]]){const F=M/arm*1e3;console.log(`${n}: ${M.toFixed(1)} Nm, claw ${F.toFixed(0)} N, bending ${(6*F*L/2/(w*t*t)).toFixed(0)} to ${(6*F*L/(w*t*t)).toFixed(0)} MPa (6061-T6 gives way at about 276)`)}
console.log(`clamp of 300 N opens at about ${(300*13/1e3).toFixed(1)} Nm`)
