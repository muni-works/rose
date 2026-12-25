// Pull on the middle part's screws in the turn motor's disc, 100 N on the crown. By hand, nothing tested; the motor's thread material isn't known.
const M=100*(181-44.6)/1000,rim=15,n=6,rs=12;let worst=0
for(let t=0;t<60;t++){const d=[...Array(n)].map((_,i)=>rim+rs*Math.cos((t+60*i)*Math.PI/180)),S=d.reduce((a,b)=>a+b*b,0);worst=Math.max(worst,M*1000*Math.max(...d)/S)}
console.log(`tilting ${M.toFixed(1)} Nm at the disc, over its rim (r ${rim}): at most ${worst.toFixed(0)} N on one of six M4`)
// inside thread M4 x 0.7, smallest screw 3.838, widest nut core 3.663 on the pitch line; one turn lost at the start
const p=.7,per=Math.PI*3.838/p*(p/2+.57735*(3.838-3.663)),lever=.2*4/1000 // friction 0.2
for(const reach of[2.3,3.2]){const A=per*(reach-p);for(const T of[1,.6])for(const[mat,ty]of[['soft aluminium, yield 145',84],['6061-T6, yield 276',159]]){const hold=A*ty,pre=T/lever;console.log(`   screw reaches ${reach}: thread in ${mat} yields at ${hold.toFixed(0)} N; tightened to ${T} Nm it carries ${pre.toFixed(0)} N, with the pull at most ${(pre+worst*.3).toFixed(0)}: ${(hold/(pre+worst*.3)).toFixed(1)} times; clamp left ${(pre-worst*.7).toFixed(0)} N`)}}
// holding by friction (0.15, screws' circle) and by the three 4 mm pins alone, against the turn motor's 5.5 Nm peak
for(const T of[1,.6]){const c=T/lever-worst*.7;console.log(`   ${T} Nm: friction holds ${(6*(T/lever)*.15*rs/1000).toFixed(1)} Nm, clamp left on the worst screw ${c.toFixed(0)} N`)}
console.log(`   pins alone: ${(5.5/.0095/3).toFixed(0)} N each, ${(5.5/.0095/3/12).toFixed(0)} MPa on the plate's holes, ${(5.5/.0095/3/12.57).toFixed(0)} MPa across the pin`)
console.log('   plate left under the sunk heads: '+(50.3-3.1-44.6).toFixed(1)+' of 5.7')
