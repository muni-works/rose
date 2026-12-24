// Printed arms on the nod motor, first sizes by hand as bars. Loads from whole_path.rs, 100 N on the crown with the nod motor at 5.5 Nm on its stop. Nothing tested, not drawn.
// PA12: 48 along the layers, 42 across (datasheet). Warm: 56.4 at 20 C, 47.0 at 40 C measured on printed bars (Polymers 2024, 16, 1366). 50 C is that line drawn on, past the last measured point.
const warm=t=>1-(56.4-47)/56.4*(t-20)/20,T=+(process.argv[2]??50),Z=42*warm(T),X=48*warm(T),W=(b,h)=>b*h*h/6,rows=[]
const p=(n,s)=>rows.push([n.padEnd(64),s.toFixed(1).padStart(6),(Z/s).toFixed(1).padStart(6),(X/s).toFixed(1).padStart(6)].join(' '))
p('old printed bar to the back, about 6 round, 152 N at 37',152*37/(Math.PI*216/32))
p('stop finger 10 x 14, 800 N at 8',6400/W(10,14));p('stop finger 10 x 16',6400/W(10,16))
p('stop face, folded tab 10 x 8',800/80)
p('rear bar 8 x 14, 152 N at 37',152*37/W(8,14));p('rear bar 9 x 16',152*37/W(9,16))
p('rear bar 9 x 16, sideways 70 N at 40',70*40/W(16,9))
p('front tab 12 x 8, 490 N at 4',490*4/W(12,8));p('front tab 12 x 9',490*4/W(12,9))
p('front screw, washer 9 across under the nut, 490 N',490/(Math.PI*(81-10.2)/4))
p('front screw, plain M3 nut in the plastic, 490 N',490/(5.5*5.5*.866-8))
p('hub, 16 Nm on four sleeves 6 across, 8 long, at r 12',16000/48/48)
p('steel pin 4.8 as peg, 20 deep, edge of its hole',6*152*22/(4.8*400)+152/96)
console.log(`at ${T} C: ${Z.toFixed(1)} across, ${X.toFixed(1)} along the layers\n${'spot'.padEnd(64)}   MPa across  along`);console.log(rows.join('\n'))
const I=9*16**3/12;console.log(`rear bar 9 x 16 gives ${(152*37**3/(3*1650*I)).toFixed(2)} at 100 N when cool (1650 MPa)`)
console.log(`holding still, 0.18 Nm: ${(6400/W(10,16)*.18/16).toFixed(2)} MPa in the finger's root section`)
