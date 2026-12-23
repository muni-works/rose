// Side frame's joints and the bow's pins, by hand. DO NOT MAKE. node joints.mjs
const MS=+(process.argv[2]??17) // N.m per strap at z 206, from side_frame.mjs
const f=(x,d=0)=>x.toFixed(d)
// 1. strap's lower end on the rail, z 160 to 206, two M5 at z 166 and 200. Limp arms on their stops, in the support. Rib ends at z 158 there
const FA=10,ax=105e3/120/2
for(const[n,M]of[['three straps',MS],['front right post, screws 24 apart',MS]]){const h=n[0]==='t'?34:24,pull=M*1e3/h*1.5,shear=Math.hypot(FA*1e3/h,ax/2);console.log(`${n}: each M5 pulled ${f(pull)} N (levering 1.5, a guess), across ${f(shear)} N. Tightened M5 8.8: about 6,500 N, so ${f((6500-pull)*.15)} N of grip at 0.15`)
 for(const t of n[0]==='t'?[3.2,4,5]:[5.4]){const l=8,s=pull*l/(18*t*t/6);console.log(`  aluminium ${t} mm, screw ${l} mm from the rib: ${f(s)} MPa, factor ${f(276/s,1)}, with a peak of 2.2 ${f(276/s/2.2,1)}`)}}
// 2. front plate's arm to the left rail, 2 mm thick, 56 high, 20 long, 2 kN sideways assumed at one end of its height
console.log(`front plate's arm: ${f(2000*28/(2*56*56/6))} MPa in its plane, ${f(2000/(2*56))} MPa shear`)
// 3. bow: pin at y 95, z 335. Ear is part of the neck plate, 10 mm, 6061
for(const w of[40,60])console.log(`ear ${w} wide at the plate's edge, 1,650 N up at y 95: ${f(1650*38/(w*100/6))} MPa, yields at factor ${f(276/(1650*38/(w*100/6)),1)}, breaks at ${f(310/(1650*38/(w*100/6)),1)}`)
const W=Math.PI/32*(25**4-20**4)/25;console.log(`bow, steel tube 25 x 2.5, 340 wide, 1,650 N in the middle of its top, feet free: ${f(1650*340/4/W)} MPa, about ${f(177*7.85e-6*950,1)} kg`)
